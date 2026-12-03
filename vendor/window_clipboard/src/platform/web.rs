//! Browser clipboard (wasm32).
//!
//! Browsers only allow reading the clipboard asynchronously, but Iced reads it synchronously while it
//! handles a paste key. So this backend keeps a text buffer:
//! - write: fills the buffer and also calls `navigator.clipboard.writeText`.
//! - read: returns the buffer.
//! - a capture-phase `keydown` listener on the window catches Ctrl/Cmd+V first, stops it, reads
//!   `navigator.clipboard.readText` into the buffer, then dispatches a copy of the key event on the
//!   original target (flagged, so the copy is not caught again). Iced then finds the text in the buffer.
//! Only generated wasm-bindgen code and Rust are used (no JavaScript files). The Clipboard type of
//! web-sys needs an unstable compiler flag, so `navigator.clipboard` is called through `js_sys::Reflect`.

use crate::ClipboardProvider;

use raw_window_handle::HasDisplayHandle;
use std::cell::{Cell, RefCell};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};

thread_local! {
    static BUFFER: RefCell<String> = RefCell::new(String::new());
    static REPLAY: Cell<bool> = Cell::new(false);
    static INSTALLED: Cell<bool> = Cell::new(false);
    static DENIED: Cell<bool> = Cell::new(false);
}

/// True once if the last paste could not read the clipboard (permission refused, no clipboard API, or
/// no answer within 1.5 s). The flag is cleared by reading it. The app shows a message for it.
pub fn take_paste_denied() -> bool {
    DENIED.with(|d| d.replace(false))
}

/// Reads the clipboard text, or None if the browser refuses or does not answer in time.
async fn read_text_with_timeout() -> Option<String> {
    let read = call("readText", None)?;
    let win = web_sys::window()?;
    let timeout = js_sys::Promise::new(&mut |resolve, _reject| {
        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, 1500);
    });
    let race = js_sys::Promise::race(&js_sys::Array::of2(&read, &timeout));
    wasm_bindgen_futures::JsFuture::from(race)
        .await
        .ok()
        .and_then(|v| v.as_string())
}

struct Web;

pub fn connect<W: HasDisplayHandle>(
    _window: &W,
) -> Result<Box<dyn ClipboardProvider>, Box<dyn std::error::Error>> {
    install_paste_listener();
    Ok(Box::new(Web))
}

fn clipboard_obj() -> Option<JsValue> {
    let nav = web_sys::window()?.navigator();
    let c = js_sys::Reflect::get(&nav, &JsValue::from_str("clipboard")).ok()?;
    if c.is_undefined() || c.is_null() {
        None
    } else {
        Some(c)
    }
}

/// Calls `navigator.clipboard.<method>(args)` and returns the promise, if it exists.
fn call(method: &str, arg: Option<&str>) -> Option<js_sys::Promise> {
    let c = clipboard_obj()?;
    let f = js_sys::Reflect::get(&c, &JsValue::from_str(method)).ok()?;
    let f: js_sys::Function = f.dyn_into().ok()?;
    let r = match arg {
        Some(a) => f.call1(&c, &JsValue::from_str(a)),
        None => f.call0(&c),
    }
    .ok()?;
    r.dyn_into::<js_sys::Promise>().ok()
}

fn install_paste_listener() {
    if INSTALLED.with(|i| i.replace(true)) {
        return;
    }
    let Some(win) = web_sys::window() else { return };
    let cb = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |ev: web_sys::KeyboardEvent| {
        if REPLAY.with(|r| r.get()) {
            return;
        }
        let key = ev.key();
        if !((ev.ctrl_key() || ev.meta_key()) && (key == "v" || key == "V")) {
            return;
        }
        // Stop the original event: the browser would never send a paste event because winit
        // prevents the default of every key.
        ev.stop_immediate_propagation();
        ev.prevent_default();
        let target = ev.target();
        let init = web_sys::KeyboardEventInit::new();
        init.set_key(&key);
        init.set_code(&ev.code());
        init.set_ctrl_key(ev.ctrl_key());
        init.set_meta_key(ev.meta_key());
        init.set_shift_key(ev.shift_key());
        init.set_alt_key(ev.alt_key());
        init.set_bubbles(true);
        init.set_cancelable(true);
        init.set_composed(true);
        wasm_bindgen_futures::spawn_local(async move {
            match read_text_with_timeout().await {
                Some(t) => BUFFER.with(|b| *b.borrow_mut() = t),
                None => DENIED.with(|d| d.set(true)),
            }
            // Replay the key press. Winit reads the modifier keys from each event, and it reports the
            // key before a modifier change, so the Control (or Meta) key goes first: the real key-up
            // events may already have cleared it while the clipboard was being read.
            if let Some(t) = target {
                REPLAY.with(|r| r.set(true));
                let send = |kind: &str, key: &str, code: &str, ctrl: bool, meta: bool| {
                    let i = web_sys::KeyboardEventInit::new();
                    i.set_key(key);
                    i.set_code(code);
                    i.set_ctrl_key(ctrl);
                    i.set_meta_key(meta);
                    i.set_bubbles(true);
                    i.set_cancelable(true);
                    i.set_composed(true);
                    if let Ok(e) = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict(kind, &i) {
                        let _ = t.dispatch_event(&e);
                    }
                };
                let (ctrl, meta) = (init.get_ctrl_key().unwrap_or(false), init.get_meta_key().unwrap_or(false));
                let (mk, mc) = if meta { ("Meta", "MetaLeft") } else { ("Control", "ControlLeft") };
                send("keydown", mk, mc, ctrl, meta);
                if let Ok(copy) = web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init) {
                    let _ = t.dispatch_event(&copy);
                }
                send("keyup", &key, &init.get_code().unwrap_or_default(), ctrl, meta);
                send("keyup", mk, mc, false, false);
                REPLAY.with(|r| r.set(false));
            }
        });
    });
    let opts = web_sys::AddEventListenerOptions::new();
    opts.set_capture(true);
    opts.set_passive(false);
    let _ = win.add_event_listener_with_callback_and_add_event_listener_options(
        "keydown",
        cb.as_ref().unchecked_ref(),
        &opts,
    );
    cb.forget();
}

impl ClipboardProvider for Web {
    fn read(&self) -> Result<String, Box<dyn std::error::Error>> {
        Ok(BUFFER.with(|b| b.borrow().clone()))
    }

    fn write(&mut self, contents: String) -> Result<(), Box<dyn std::error::Error>> {
        BUFFER.with(|b| *b.borrow_mut() = contents.clone());
        if let Some(p) = call("writeText", Some(&contents)) {
            // errors (permission) are ignored: the buffer still serves paste inside the app
            wasm_bindgen_futures::spawn_local(async move {
                let _ = wasm_bindgen_futures::JsFuture::from(p).await;
            });
        }
        Ok(())
    }
}
