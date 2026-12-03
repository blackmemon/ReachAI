//! The few things that differ between the browser and a native check build.
#[cfg(target_arch = "wasm32")]
pub fn origin() -> String {
    web_sys::window()
        .and_then(|w| w.location().origin().ok())
        .unwrap_or_default()
}
#[cfg(not(target_arch = "wasm32"))]
pub fn origin() -> String {
    std::env::var("REACHAI_URL").unwrap_or_else(|_| "http://127.0.0.1:8080".into())
}

#[cfg(target_arch = "wasm32")]
pub fn save_file(name: &str, data: &[u8]) -> Result<String, String> {
    use wasm_bindgen::JsCast;
    let arr = js_sys::Uint8Array::from(data);
    let parts = js_sys::Array::new();
    parts.push(&arr);
    let blob = web_sys::Blob::new_with_u8_array_sequence(&parts)
        .map_err(|_| "Could not prepare the file.".to_string())?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)
        .map_err(|_| "Could not prepare the file.".to_string())?;
    let doc = web_sys::window()
        .and_then(|w| w.document())
        .ok_or("No document.")?;
    let a: web_sys::HtmlAnchorElement = doc
        .create_element("a")
        .map_err(|_| "Could not download.")?
        .dyn_into()
        .map_err(|_| "Could not download.")?;
    a.set_href(&url);
    a.set_download(name);
    a.click();
    let _ = web_sys::Url::revoke_object_url(&url);
    Ok(name.to_string())
}
#[cfg(not(target_arch = "wasm32"))]
pub fn save_file(name: &str, data: &[u8]) -> Result<String, String> {
    std::fs::write(name, data).map_err(|e| format!("Could not save the file: {e}"))?;
    Ok(name.to_string())
}

#[cfg(target_arch = "wasm32")]
pub async fn pick_file() -> Option<(String, Vec<u8>)> {
    use wasm_bindgen::JsCast;
    let doc = web_sys::window()?.document()?;
    let input: web_sys::HtmlInputElement = doc.create_element("input").ok()?.dyn_into().ok()?;
    input.set_type("file");
    input.set_accept(".csv,.xlsx");
    let i2 = input.clone();
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        let cb = wasm_bindgen::closure::Closure::once_into_js(move |_e: web_sys::Event| {
            let _ = resolve.call0(&wasm_bindgen::JsValue::NULL);
        });
        i2.set_onchange(Some(cb.unchecked_ref()));
    });
    input.click();
    wasm_bindgen_futures::JsFuture::from(promise).await.ok()?;
    let file = input.files()?.get(0)?;
    let buf = wasm_bindgen_futures::JsFuture::from(file.array_buffer())
        .await
        .ok()?;
    Some((file.name(), js_sys::Uint8Array::new(&buf).to_vec()))
}
#[cfg(not(target_arch = "wasm32"))]
pub async fn pick_file() -> Option<(String, Vec<u8>)> {
    None
}

#[cfg(target_arch = "wasm32")]
pub fn open_url(url: &str) -> Result<(), String> {
    web_sys::window()
        .ok_or("No window.")?
        .location()
        .assign(url)
        .map_err(|_| "Could not open the provider page.".to_string())
}
#[cfg(not(target_arch = "wasm32"))]
pub fn open_url(url: &str) -> Result<(), String> {
    Err(format!(
        "Open this address in a browser to allow access: {url}"
    ))
}

#[cfg(target_arch = "wasm32")]
pub fn get_pref(k: &str) -> Option<String> {
    web_sys::window()?.local_storage().ok()??.get_item(k).ok()?
}
#[cfg(target_arch = "wasm32")]
pub fn set_pref(k: &str, v: &str) {
    if let Some(Ok(Some(s))) = web_sys::window().map(|w| w.local_storage()) {
        let _ = s.set_item(k, v);
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub fn get_pref(_: &str) -> Option<String> {
    None
}
#[cfg(not(target_arch = "wasm32"))]
pub fn set_pref(_: &str, _: &str) {}

/// Go to another address of this site (used between the public and the signed-in bundle).
#[cfg(target_arch = "wasm32")]
pub fn navigate(path: &str) {
    if let Some(w) = web_sys::window() {
        let _ = w.location().assign(path);
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub fn navigate(_: &str) {}

#[cfg(target_arch = "wasm32")]
pub fn path() -> String {
    web_sys::window()
        .and_then(|w| w.location().pathname().ok())
        .unwrap_or_default()
}
#[cfg(not(target_arch = "wasm32"))]
pub fn path() -> String {
    "/".into()
}

/// Today's date in the user's time zone: (year, month 1-12, day 1-31).
#[cfg(target_arch = "wasm32")]
pub fn today() -> (i32, u32, u32) {
    let d = js_sys::Date::new_0();
    (d.get_full_year() as i32, d.get_month() + 1, d.get_date())
}
#[cfg(not(target_arch = "wasm32"))]
pub fn today() -> (i32, u32, u32) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    civil_from_days(secs.div_euclid(86400))
}

/// Days since 1970-01-01 to (year, month, day).
pub fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y } as i32, m, d)
}

/// (year, month, day) to days since 1970-01-01. Day 0 is a Thursday.
pub fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y as i64 - 1 } else { y as i64 };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = if m > 2 { m as i64 - 3 } else { m as i64 + 9 };
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
