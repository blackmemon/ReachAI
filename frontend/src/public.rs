//! Public bundle: home, sign in, create company, accept invite, Privacy Notice, Terms, Cookie Notice.
use crate::ui;
use crate::{api::Api, platform, theme};
use iced::widget::{column, container, row, scrollable, text, Space};
use ui::input as text_input;

fn button<'a>(c: impl Into<Element<'a, Msg>>) -> iced::widget::Button<'a, Msg> {
    iced::widget::button(c)
        .padding([8, 16])
        .style(ui::kind_style(ui::K::Pri))
}
use iced::{Element, Length, Task};
use serde_json::{json, Value};

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Home,
    Privacy,
    Terms,
    Cookies,
}

struct State {
    api: Api,
    page: Page,
    tab: u8,
    dark: bool,
    email: String,
    password: String,
    company: String,
    name: String,
    code: String,
    error: String,
    busy: bool,
    cookie_ok: bool,
    show_pw: bool,
}

#[derive(Debug, Clone)]
enum Msg {
    Tab(u8),
    Email(String),
    Password(String),
    Company(String),
    Name(String),
    Code(String),
    Submit,
    Done(Result<Value, String>),
    Checked(Result<Value, String>),
    Show(u8),
    Theme,
    CookieOk,
    TabKey(bool),
    PasteKey,
    ShowPw,
}

pub fn run() -> iced::Result {
    #[cfg(target_arch = "wasm32")]
    console_error_panic_hook::set_once();
    (iced::application(boot, update, view)
        .title("ReachAI")
        .theme(|s: &State| theme::theme(s.dark))
        .subscription(subscription))
    .font(theme::REGULAR)
    .font(theme::MEDIUM)
    .font(theme::SEMIBOLD)
    .font(theme::MONO)
    .default_font(theme::GEIST)
    .run()
}

fn subscription(_s: &State) -> iced::Subscription<Msg> {
    // listen_with sees the key even when a focused text input captured it (an input captures Escape)
    iced::event::listen_with(|ev, _status, _window| match ev {
        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
            key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Tab),
            modifiers,
            ..
        }) => Some(Msg::TabKey(modifiers.shift())),
        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
            key: iced::keyboard::Key::Character(c),
            modifiers,
            ..
        }) if modifiers.command() && c.as_str().eq_ignore_ascii_case("v") => Some(Msg::PasteKey),
        _ => None,
    })
}

fn boot() -> (State, Task<Msg>) {
    let page = match platform::path().as_str() {
        "/privacy" => Page::Privacy,
        "/terms" => Page::Terms,
        "/cookies" => Page::Cookies,
        _ => Page::Home,
    };
    let api = Api::new();
    let st = State {
        api: api.clone(),
        page,
        tab: 0,
        dark: theme::saved_dark(),
        email: String::new(),
        password: String::new(),
        company: String::new(),
        name: String::new(),
        code: String::new(),
        error: String::new(),
        busy: false,
        cookie_ok: platform::get_pref("cookies").is_some(),
        show_pw: false,
    };
    // Already signed in? Go straight to the app.
    (
        st,
        Task::perform(api.call("GET", "/api/me".into(), None), Msg::Checked),
    )
}

fn update(s: &mut State, m: Msg) -> Task<Msg> {
    match m {
        Msg::ShowPw => s.show_pw = !s.show_pw,
        Msg::PasteKey =>
        {
            #[cfg(target_arch = "wasm32")]
            if window_clipboard::take_paste_denied() {
                s.error = "Paste is blocked. Allow clipboard access for this site in the browser (lock icon next to the address), then try again.".into();
            }
        }
        Msg::Tab(t) => {
            s.show_pw = false;
            s.tab = t;
            s.error.clear();
        }
        Msg::Email(v) => s.email = v,
        Msg::Password(v) => s.password = v,
        Msg::Company(v) => s.company = v,
        Msg::Name(v) => s.name = v,
        Msg::Code(v) => s.code = v,
        Msg::Submit => {
            s.busy = true;
            s.error.clear();
            let (path, body) = match s.tab {
                0 => (
                    "/api/auth/login",
                    json!({"email": s.email, "password": s.password}),
                ),
                1 => (
                    "/api/auth/signup",
                    json!({"company": s.company, "name": s.name, "email": s.email, "password": s.password}),
                ),
                _ => (
                    "/api/auth/accept-invite",
                    json!({"email": s.email, "code": s.code, "password": s.password}),
                ),
            };
            return Task::perform(
                s.api.clone().call("POST", path.into(), Some(body)),
                Msg::Done,
            );
        }
        Msg::Done(Ok(_)) | Msg::Checked(Ok(_)) => platform::navigate("/app/"),
        Msg::Done(Err(e)) => {
            s.busy = false;
            s.error = e;
        }
        Msg::Checked(Err(_)) => {}
        Msg::Show(p) => {
            s.page = match p {
                1 => Page::Privacy,
                2 => Page::Terms,
                3 => Page::Cookies,
                _ => Page::Home,
            };
        }
        Msg::Theme => {
            s.dark = !s.dark;
            theme::save_dark(s.dark);
        }
        Msg::TabKey(back) => {
            return if back {
                iced::widget::operation::focus_previous()
            } else {
                iced::widget::operation::focus_next()
            };
        }
        Msg::CookieOk => {
            s.cookie_ok = true;
            platform::set_pref("cookies", "ok");
        }
    }
    Task::none()
}

fn muted(s: &State) -> iced::Color {
    theme::muted(s.dark)
}

fn view(s: &State) -> Element<'_, Msg> {
    let top = row![
        text("ReachAI").size(20).font(iced::Font {
            weight: iced::font::Weight::Semibold,
            ..theme::GEIST
        }),
        Space::new().width(Length::Fill),
        button(text(if s.dark { "Light theme" } else { "Dark theme" }).size(13))
            .style(ui::kind_style(ui::K::Out))
            .on_press(Msg::Theme)
    ]
    .padding(16)
    .align_y(iced::Alignment::Center);
    let body: Element<_> = match s.page {
        Page::Home => home(s),
        Page::Privacy => legal(s, "Privacy Notice", PRIVACY),
        Page::Terms => legal(s, "Terms of Use", TERMS),
        Page::Cookies => legal(s, "Cookie Notice", COOKIES),
    };
    let foot = row![
        link("Home", 0),
        link("Privacy Notice", 1),
        link("Terms", 2),
        link("Cookie Notice", 3)
    ]
    .spacing(8)
    .padding(16);
    let mut c = column![top, scrollable(body).height(Length::Fill)];
    if !s.cookie_ok {
        c = c.push(container(row![text("ReachAI uses one cookie to keep you signed in and one saved setting for your theme. It does not use tracking or advertising cookies.").size(13).width(Length::Fill),
            button(text("OK")).on_press(Msg::CookieOk), button(text("Read the Cookie Notice").size(13)).style(ui::kind_style(ui::K::Out)).on_press(Msg::Show(3))].spacing(12).align_y(iced::Alignment::Center)).padding(12).style(ui::card_s));
    }
    c.push(foot).into()
}

fn link(l: &str, p: u8) -> Element<'static, Msg> {
    button(text(l.to_string()).size(13))
        .style(ui::kind_style(ui::K::Ghost))
        .on_press(Msg::Show(p))
        .into()
}

fn tab(l: &str, on: bool, t: u8) -> Element<'static, Msg> {
    let b = button(text(l.to_string()).size(14)).on_press(Msg::Tab(t));
    if on {
        b.style(ui::kind_style(ui::K::Pri)).into()
    } else {
        b.style(ui::kind_style(ui::K::Out)).into()
    }
}

fn home(s: &State) -> Element<'_, Msg> {
    iced::widget::responsive(move |size| home_at(s, size.width)).into()
}

fn home_at(s: &State, w: f32) -> Element<'_, Msg> {
    let inp =
        |label: &'static str, v: &str, f: fn(String) -> Msg, secret: bool| -> Element<'_, Msg> {
            text_input(label, v)
                .on_input(f)
                .on_submit(Msg::Submit)
                .secure(secret)
                .padding(10)
                .into()
        };
    let mut f = column![row![
        tab("Sign in", s.tab == 0, 0),
        tab("Create company", s.tab == 1, 1),
        tab("Accept invite", s.tab == 2, 2)
    ]
    .spacing(8)]
    .spacing(12);
    if s.tab == 1 {
        f = f
            .push(inp("Company name", &s.company, Msg::Company, false))
            .push(inp("Your name", &s.name, Msg::Name, false));
    }
    f = f.push(inp("Email", &s.email, Msg::Email, false));
    if s.tab == 2 {
        f = f.push(inp("Invite code", &s.code, Msg::Code, false));
    }
    f = f.push(ui::secret_row(
        ui::pal_of(s.dark),
        text_input("Password", &s.password)
            .on_input(Msg::Password)
            .on_submit(Msg::Submit)
            .padding(10),
        s.show_pw,
        Msg::ShowPw,
    ));
    if !s.error.is_empty() {
        f = f.push(text(s.error.clone()).color(theme::DARK.danger));
    }
    f = f.push(
        button(text(match s.tab {
            0 => "Sign in",
            1 => "Create company",
            _ => "Join",
        }))
        .on_press_maybe((!s.busy).then_some(Msg::Submit)),
    );
    if s.tab == 1 {
        f = f.push(text("The first person of a company becomes its Owner. Passwords need at least 12 characters.").size(12).color(muted(s)));
    }
    let narrow = w < 700.0;
    let hero = column![
        text("Find leads. Reach them. Close deals.").size(if narrow { 26 } else { 34 }).font(iced::Font { weight: iced::font::Weight::Semibold, ..theme::GEIST }),
        text("ReachAI finds leads, enriches data, verifies emails, runs personalised cold email sequences with automatic follow-ups, and manages replies, calls, meetings and contracts in one place.").size(if narrow { 14 } else { 16 }).color(muted(s)),
    ].spacing(12).max_width(560);
    if narrow {
        // phone: the sign-in form comes first, so it is on the first screen
        return container(
            column![
                container(f.width(Length::Fill))
                    .padding(16)
                    .style(ui::card_s),
                hero
            ]
            .spacing(24),
        )
        .padding(16)
        .into();
    }
    container(
        row![hero, container(f.width(380)).padding(24).style(ui::card_s)]
            .spacing(48)
            .align_y(iced::Alignment::Center),
    )
    .padding(40)
    .center_x(Length::Fill)
    .into()
}

fn legal<'a>(s: &'a State, title: &'a str, body: &'a [(&'a str, &'a str)]) -> Element<'a, Msg> {
    let mut c = column![
        text(title).size(28),
        text("Last updated: 2 December 2026")
            .size(12)
            .color(muted(s))
    ]
    .spacing(10)
    .max_width(760);
    for (h, t) in body {
        c = c.push(text(*h).size(18)).push(text(*t).size(14));
    }
    container(c).padding(40).center_x(Length::Fill).into()
}

const PRIVACY: &[(&str, &str)] = &[
    ("Who we are", "ReachAI is run by the company that hosts this installation (the \"operator\"). Ask the operator for their legal name and contact address. This notice describes what the software does with data. The operator must check it against the laws that apply to them."),
    ("What data is kept", "Account data (name, email, a salted Argon2id password hash). Business data you or your team enter or import (people, companies, emails, calls, meetings, contracts and similar records). Settings. An audit log of changes (who, what, when) and sign-in history. Provider keys and tokens, which are encrypted before saving."),
    ("Why it is kept", "To run your account, show you your records, send the messages you ask the software to send through providers you connect, keep the service secure, and keep a record of changes."),
    ("Who sees it", "Only people in your own company, according to their role. Companies cannot see each other's data. Support staff of the operator see only what is needed for one case. If you connect a provider (for example an email, AI, calling or payment provider), the data needed for that action is sent to that provider under their terms."),
    ("How long", "Business data and the audit log are kept until you or your company delete them or ask the operator to. Backups are kept for 7 days. Sign-in sessions end after 24 hours."),
    ("Your choices", "You can ask the operator to access, correct, export or delete your data, and to stop contacting people you imported. Imported contacts have their own rights; the company that imports them is responsible for having a lawful reason to contact them and for honouring opt-outs."),
    ("Security", "Data is stored per company with database row level security. Passwords are hashed. Provider keys are encrypted. Connections use HTTPS."),
];
const TERMS: &[(&str, &str)] = &[
    ("Using ReachAI", "You may use ReachAI for your own business. You are responsible for your account, for the people you invite, and for what you send."),
    ("Outreach rules", "You must have a lawful basis to contact people, follow the laws on email and phone marketing that apply to you (for example opt-out and consent rules), keep an easy way to opt out in every cold email, and stop contacting anyone who asks. Do not send deceptive, misleading or harassing messages."),
    ("Providers", "Connected providers (email, calling, AI, calendar, video, payment) have their own terms and costs. You pay them directly. The software only passes your requests to them."),
    ("Availability", "The software is provided as it is. The operator does not promise it will always be available or error free."),
    ("Ending", "You can stop using ReachAI at any time. The operator may close accounts that break these terms."),
    ("Note", "These terms are a plain starting text. The operator should have them reviewed by a lawyer before using them with customers."),
];
const COOKIES: &[(&str, &str)] = &[
    ("What we store in your browser", "One essential cookie that keeps you signed in. It is HttpOnly, so scripts cannot read it, and it ends after 24 hours. One saved setting for your theme (light or dark) and one saved setting that remembers you have seen the cookie notice."),
    ("What we do not use", "No tracking, analytics or advertising cookies. No third-party scripts."),
    ("Your choices", "You can delete these in your browser settings. If you delete the sign-in cookie you will have to sign in again."),
];
