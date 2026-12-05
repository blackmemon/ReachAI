//! The look of the ReachAI artifact as small building blocks: tokens, icons, buttons, cards, badges, inputs.
//! Every value here is taken from the artifact's own CSS (THEME tokens, .btn, .card, .tb, .bd, .inp, .ni ...).
use crate::icons;
use iced::widget::{
    button, checkbox, container, pick_list, scrollable, svg, text, text_input, Space,
};
use iced::{
    border, font::Weight, Alignment, Background, Border, Color, Element, Font, Length, Shadow,
    Theme,
};
use std::cell::RefCell;
use std::collections::HashMap;

const fn c(h: u32) -> Color {
    Color {
        r: ((h >> 16) & 255) as f32 / 255.0,
        g: ((h >> 8) & 255) as f32 / 255.0,
        b: (h & 255) as f32 / 255.0,
        a: 1.0,
    }
}

/// Colour tokens (--bg, --fg, --card ... of the artifact), for one theme.
#[derive(Clone, Copy)]
pub struct P {
    pub dark: bool,
    pub bg: Color,
    pub fg: Color,
    pub card: Color,
    pub pop: Color,
    pub mutc: Color,
    pub mfg: Color,
    pub bd: Color,
    pub sb: Color,
    pub sba: Color,
    pub sbb: Color,
    pub sbt: Color,
    pub sbm: Color,
    pub sbi: Color,
    pub pri: Color,
    pub pri_ink: Color,
    pub prf: Color,
    pub des: Color,
    pub suc: Color,
    pub war: Color,
    pub on_suc: Color,
    pub on_war: Color,
    pub on_des: Color,
    pub c3: Color,
    pub c5: Color,
    pub on_info: Color,
    pub av: [Color; 6],
}

pub const DARK: P = P {
    dark: true,
    bg: c(0x010101),
    fg: c(0xe2e6e8),
    card: c(0x141414),
    pop: c(0x181818),
    mutc: c(0x1e1e1e),
    mfg: c(0x869197),
    bd: c(0x292929),
    sb: c(0x040404),
    sba: c(0x161616),
    sbb: c(0x242424),
    sbt: c(0xdbdfe1),
    sbm: c(0x7d878c),
    sbi: c(0x9aa4a9),
    pri: c(0x78C6FF),
    pri_ink: c(0x9DD7FF),
    prf: c(0x06223d),
    des: c(0xff3a37),
    suc: c(0x2f9f3d),
    war: c(0xed9a00),
    on_suc: c(0x04140a),
    on_war: c(0x1a1100),
    on_des: c(0x1c0302),
    c3: c(0x3d95e0),
    c5: c(0xBCE7FF),
    on_info: c(0x010d1a),
    av: [
        c(0x78C6FF),
        c(0x3d95e0),
        c(0x5fb4f2),
        c(0x2c78c0),
        c(0x8fcdf8),
        c(0x5486b3),
    ],
};
pub const LIGHT: P = P {
    dark: false,
    bg: c(0xF5FBFF),
    fg: c(0x0b2236),
    card: c(0xffffff),
    pop: c(0xffffff),
    mutc: c(0xEAF7FF),
    mfg: c(0x4d6a82),
    bd: c(0xD6F0FF),
    sb: c(0xffffff),
    sba: c(0xEAF7FF),
    sbb: c(0xD6F0FF),
    sbt: c(0x0b2236),
    sbm: c(0x5a7890),
    sbi: c(0x5a7890),
    pri: c(0x78C6FF),
    pri_ink: c(0x1566a8),
    prf: c(0x06223d),
    des: c(0xe7000b),
    suc: c(0x007406),
    war: c(0xed9a00),
    on_suc: c(0xffffff),
    on_war: c(0x1a1100),
    on_des: c(0xffffff),
    c3: c(0x2c78c0),
    c5: c(0x9DD7FF),
    on_info: c(0x010d1a),
    av: [
        c(0x78C6FF),
        c(0x2c78c0),
        c(0x3d95e0),
        c(0x1d6fb8),
        c(0x5fb4f2),
        c(0x5486b3),
    ],
};

pub fn pal_of(dark: bool) -> P {
    if dark {
        DARK
    } else {
        LIGHT
    }
}
pub fn pal(t: &Theme) -> P {
    pal_of(t.palette().background.r < 0.5)
}
pub fn alpha(c: Color, a: f32) -> Color {
    Color { a, ..c }
}
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: 1.0,
    }
}
fn bright(c: Color, k: f32) -> Color {
    Color {
        r: (c.r * k).min(1.0),
        g: (c.g * k).min(1.0),
        b: (c.b * k).min(1.0),
        a: c.a,
    }
}

// ---------- text ----------
pub const GEIST: &str = "Geist";
pub fn font(w: Weight) -> Font {
    Font {
        family: iced::font::Family::Name(GEIST),
        weight: w,
        ..Font::DEFAULT
    }
}
pub fn t<'a>(s: impl iced::widget::text::IntoFragment<'a>, size: f32) -> iced::widget::Text<'a> {
    text(s).size(size).font(font(Weight::Normal))
}
pub fn tm<'a>(s: impl iced::widget::text::IntoFragment<'a>, size: f32) -> iced::widget::Text<'a> {
    text(s).size(size).font(font(Weight::Medium))
}
pub fn tb<'a>(s: impl iced::widget::text::IntoFragment<'a>, size: f32) -> iced::widget::Text<'a> {
    text(s).size(size).font(font(Weight::Semibold))
}

/// Underlined link text (iced `text` cannot underline, `rich_text` can).
pub fn link_text<'a, M: 'a>(s: String, size: f32, c: Color) -> Element<'a, M> {
    link_text_w(s, size, c, Weight::Normal)
}
pub fn link_text_w<'a, M: 'a>(s: String, size: f32, c: Color, w: Weight) -> Element<'a, M> {
    let spans: Vec<iced::widget::text::Span<'a, (), Font>> = vec![iced::widget::span(s)
        .underline(true)
        .color(c)
        .size(size)
        .font(font(w))];
    iced::widget::rich_text::<(), M, Theme, iced::Renderer>(spans)
        .wrapping(iced::widget::text::Wrapping::None)
        .into()
}
/// Link colour of table names and company links.
pub fn link_color(p: P) -> Color {
    if p.dark {
        c(0x6AA6FF)
    } else {
        p.pri_ink
    }
}
/// Estimated text width (Geist), used to size table columns to their content like the artifact's auto table.
pub fn text_w(s: &str, size: f32) -> f32 {
    s.chars()
        .map(|ch| match ch {
            'i' | 'l' | 'j' | '.' | ',' | ':' | ';' | '\'' | '|' | '!' => 0.28,
            'f' | 't' | 'r' | ' ' | 'I' | '(' | ')' | '-' | '/' => 0.37,
            'm' | 'w' | 'M' | 'W' | '@' => 0.85,
            ch if ch.is_uppercase() || ch.is_ascii_digit() => 0.62,
            _ => 0.5,
        })
        .sum::<f32>()
        * size
        * 1.05
}

// ---------- icons ----------
thread_local! { static ICONS: RefCell<HashMap<(String, u32), svg::Handle>> = RefCell::new(HashMap::new()); }
fn hex(c: Color) -> String {
    format!(
        "#{:02x}{:02x}{:02x}",
        (c.r * 255.0).round() as u8,
        (c.g * 255.0).round() as u8,
        (c.b * 255.0).round() as u8
    )
}
pub fn icon<'a, M: 'a>(name: &str, size: f32, color: Color) -> Element<'a, M> {
    let key = (
        name.to_string(),
        (color.r * 255.0) as u32 * 65536
            + (color.g * 255.0) as u32 * 256
            + (color.b * 255.0) as u32,
    );
    let h = ICONS.with(|m| {
        m.borrow_mut()
            .entry(key)
            .or_insert_with(|| {
                let s = format!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="{}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="{}"/></svg>"#,
                    hex(color),
                    icons::path(name)
                );
                svg::Handle::from_memory(s.into_bytes())
            })
            .clone()
    });
    svg(h).width(size).height(size).into()
}

// ---------- buttons ----------
#[derive(Clone, Copy, PartialEq)]
pub enum K {
    Pri,
    Out,
    Ghost,
    Sec,
    Des,
    Sq,
}

pub fn kind_style(k: K) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |th, st| {
        let p = pal(th);
        let (bg, fg, bd): (Option<Color>, Color, Color) = match k {
            K::Pri => (Some(p.pri), p.prf, Color::TRANSPARENT),
            K::Out => (None, p.fg, p.bd),
            K::Ghost => (None, p.fg, Color::TRANSPARENT),
            K::Sec => (Some(p.mutc), p.fg, Color::TRANSPARENT),
            K::Des => (Some(p.des), p.on_des, Color::TRANSPARENT),
            K::Sq => (None, p.mfg, Color::TRANSPARENT),
        };
        let hov = matches!(st, button::Status::Hovered | button::Status::Pressed);
        let (bg, fg) = match (k, hov) {
            (K::Pri | K::Des, true) => (bg.map(|b| bright(b, 1.08)), fg),
            (K::Out | K::Ghost, true) => (Some(p.mutc), fg),
            (K::Sq, true) => (Some(p.mutc), p.fg),
            _ => (bg, fg),
        };
        let off = matches!(st, button::Status::Disabled);
        let f = |c: Color| if off { alpha(c, c.a * 0.5) } else { c };
        button::Style {
            background: bg.map(|b| Background::Color(f(b))),
            text_color: f(fg),
            border: Border {
                color: f(bd),
                width: if bd.a > 0.0 { 1.0 } else { 0.0 },
                radius: border::radius(8),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}
pub fn kind_fg(p: P, k: K) -> Color {
    match k {
        K::Pri => p.prf,
        K::Des => p.on_des,
        K::Sq => p.mfg,
        _ => p.fg,
    }
}
/// A button like the artifact's `.btn` (36 px high) or `.btn.sm` (32 px), with an optional icon.
pub fn btn<'a, M: Clone + 'a>(
    p: P,
    k: K,
    label: &str,
    ic: Option<&str>,
    sm: bool,
) -> button::Button<'a, M> {
    let fg = kind_fg(p, k);
    let mut r = iced::widget::Row::new()
        .spacing(6)
        .align_y(Alignment::Center);
    if let Some(i) = ic {
        r = r.push(icon(i, if sm { 14.0 } else { 16.0 }, fg));
    }
    if !label.is_empty() {
        r = r.push(tm(label.to_string(), if sm { 12.0 } else { 14.0 }));
    }
    button(container(r).center_y(Length::Fill))
        .height(if sm { 32 } else { 36 })
        .padding([0.0, if sm { 10.0 } else { 16.0 }])
        .style(kind_style(k))
}
/// Small button with the icon after the label (e.g. "Actions" with a chevron).
pub fn btn_r<'a, M: Clone + 'a>(p: P, k: K, label: &str, ic: &str) -> button::Button<'a, M> {
    let fg = kind_fg(p, k);
    button(
        container(
            iced::widget::Row::new()
                .spacing(6)
                .align_y(Alignment::Center)
                .push(tm(label.to_string(), 12.0))
                .push(icon(ic, 14.0, fg)),
        )
        .center_y(Length::Fill),
    )
    .height(32)
    .padding([0.0, 10.0])
    .style(kind_style(k))
}
pub fn icon_btn<'a, M: Clone + 'a>(p: P, name: &str, size: f32) -> button::Button<'a, M> {
    button(container(icon(name, 16.0, p.mfg)).center(Length::Fill))
        .width(size)
        .height(size)
        .padding(0)
        .style(kind_style(K::Sq))
}
/// Sidebar item (`.ni`): 36 px, radius 8, active = --sba background and --pri-ink text.
pub fn nav_style(on: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |th, st| {
        let p = pal(th);
        let hov = matches!(st, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: if on || hov {
                Some(Background::Color(p.sba))
            } else {
                None
            },
            text_color: if on { p.pri_ink } else { p.sbt },
            border: border::rounded(8),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}
/// A name in a table: underlined link in --pri-ink.
pub fn link_style(th: &Theme, st: button::Status) -> button::Style {
    let p = pal(th);
    button::Style {
        background: None,
        text_color: if matches!(st, button::Status::Hovered) {
            p.pri
        } else {
            p.pri_ink
        },
        border: Border::default(),
        shadow: Shadow::default(),
        snap: true,
    }
}
/// Settings tab list (left column): active = card-like fill.
pub fn tab_style(on: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |th, st| {
        let p = pal(th);
        let hov = matches!(st, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: if on {
                Some(Background::Color(p.mutc))
            } else if hov {
                Some(Background::Color(alpha(p.mutc, 0.6)))
            } else {
                None
            },
            text_color: if on { p.fg } else { p.mfg },
            border: border::rounded(6),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}
/// Segmented control button (`.seg`).
pub fn seg_style(on: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |th, _| {
        let p = pal(th);
        button::Style {
            background: if on {
                Some(Background::Color(p.bg))
            } else {
                None
            },
            text_color: if on { p.fg } else { p.mfg },
            border: border::rounded(7),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

/// Pill filter chip (Conversations): accent fill when on, outlined when off.
pub fn chip_style(on: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |th, _| {
        let p = pal(th);
        button::Style {
            background: if on {
                Some(Background::Color(p.pri))
            } else {
                None
            },
            text_color: if on { p.prf } else { p.fg },
            border: Border {
                color: if on { Color::TRANSPARENT } else { p.bd },
                width: 1.0,
                radius: border::radius(999),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

// ---------- containers ----------
pub fn card_s(th: &Theme) -> container::Style {
    let p = pal(th);
    container::Style {
        background: Some(Background::Color(p.card)),
        border: Border {
            color: p.bd,
            width: 1.0,
            radius: border::radius(14),
        },
        shadow: Shadow::default(),
        text_color: None,
        snap: true,
    }
}
pub fn fill(color: impl Fn(P) -> Color + 'static, r: f32) -> impl Fn(&Theme) -> container::Style {
    move |th| container::Style {
        background: Some(Background::Color(color(pal(th)))),
        border: border::rounded(r),
        ..Default::default()
    }
}
pub fn outline(
    color: impl Fn(P) -> Color + 'static,
    line: impl Fn(P) -> Color + 'static,
    r: f32,
) -> impl Fn(&Theme) -> container::Style {
    move |th| {
        let p = pal(th);
        container::Style {
            background: Some(Background::Color(color(p))),
            border: Border {
                color: line(p),
                width: 1.0,
                radius: border::radius(r),
            },
            ..Default::default()
        }
    }
}
pub fn drawer_s(th: &Theme) -> container::Style {
    let p = pal(th);
    container::Style {
        background: Some(Background::Color(p.pop)),
        border: Border {
            color: p.bd,
            width: 1.0,
            radius: border::radius(0),
        },
        shadow: Shadow::default(),
        text_color: None,
        snap: true,
    }
}
pub fn modal_s(th: &Theme) -> container::Style {
    let p = pal(th);
    container::Style {
        background: Some(Background::Color(p.pop)),
        border: Border {
            color: p.bd,
            width: 1.0,
            radius: border::radius(14),
        },
        shadow: Shadow::default(),
        text_color: None,
        snap: true,
    }
}
pub fn scrim_s(th: &Theme) -> container::Style {
    let p = pal(th);
    container::Style {
        background: Some(Background::Color(Color::from_rgba(
            0.0,
            0.0,
            0.0,
            if p.dark { 0.6 } else { 0.4 },
        ))),
        ..Default::default()
    }
}
/// A thin horizontal line of a fixed width (inside a horizontally scrolling area).
pub fn hline_w<'a, M: 'a>(color: impl Fn(P) -> Color + 'static, w: f32) -> Element<'a, M> {
    container(Space::new())
        .width(w)
        .height(1)
        .style(fill(color, 0.0))
        .into()
}
/// A thin line (1 px) in a token colour.
pub fn hline<'a, M: 'a>(color: impl Fn(P) -> Color + 'static) -> Element<'a, M> {
    container(Space::new())
        .width(Length::Fill)
        .height(1)
        .style(fill(color, 0.0))
        .into()
}
pub fn vline<'a, M: 'a>(color: impl Fn(P) -> Color + 'static, h: Length) -> Element<'a, M> {
    container(Space::new())
        .width(1)
        .height(h)
        .style(fill(color, 0.0))
        .into()
}
/// Note box (`.note`): left-bordered info block used in Settings.
pub fn note_s(th: &Theme) -> container::Style {
    let p = pal(th);
    container::Style {
        background: Some(Background::Color(alpha(p.pri, 0.08))),
        border: Border {
            color: alpha(p.pri, 0.4),
            width: 1.0,
            radius: border::radius(8),
        },
        ..Default::default()
    }
}

// ---------- badge and avatar ----------
#[derive(Clone, Copy, PartialEq)]
pub enum BK {
    Ok,
    Warn,
    Bad,
    Mut,
    Pro,
    Info,
    Out,
}
pub fn status_kind(v: &str) -> BK {
    match v.to_lowercase().as_str() {
        "active" | "connected" | "done" | "paid" | "won" | "completed" | "sent" | "scheduled"
        | "replied" | "ready" | "running" | "success" | "verified" | "pass" | "good"
        | "approved" | "signed" => BK::Ok,
        "pending" | "open" | "in progress" | "draft" | "paused" | "waiting" | "queued"
        | "partial" | "fair" | "warm" | "monitoring" | "weak" | "awaiting payment"
        | "offer sent" => BK::Warn,
        "failed" | "bounced" | "lost" | "overdue" | "error" | "invalid" | "missing" | "poor"
        | "cancelled" | "do not contact" | "blocked" => BK::Bad,
        "high" => BK::Bad,
        "medium" => BK::Warn,
        "low" => BK::Ok,
        _ => BK::Mut,
    }
}
pub fn badge_colors(p: P, k: BK) -> (Color, Color, Color) {
    match k {
        BK::Ok => (p.suc, p.on_suc, Color::TRANSPARENT),
        BK::Warn => (p.war, p.on_war, Color::TRANSPARENT),
        BK::Bad => (p.des, p.on_des, Color::TRANSPARENT),
        BK::Pro => (p.pri, p.prf, Color::TRANSPARENT),
        BK::Info => (p.c3, p.on_info, Color::TRANSPARENT),
        BK::Mut => (p.mutc, p.fg, p.bd),
        BK::Out => (Color::TRANSPARENT, p.fg, p.bd),
    }
}
pub fn badge<'a, M: 'a>(label: String, k: BK) -> Element<'a, M> {
    // a badge never wraps its text; a column that is too narrow clips it instead of squeezing it into two lines
    container(tm(label, 12.0).wrapping(iced::widget::text::Wrapping::None))
        .padding([0.0, 8.0])
        .height(22)
        .center_y(22)
        .style(move |th: &Theme| {
            let p = pal(th);
            let (bg, fg, bd) = badge_colors(p, k);
            container::Style {
                background: Some(Background::Color(bg)),
                text_color: Some(fg),
                border: Border {
                    color: bd,
                    width: if bd.a > 0.0 { 1.0 } else { 0.0 },
                    radius: border::radius(6),
                },
                ..Default::default()
            }
        })
        .into()
}
pub fn initials(name: &str) -> String {
    let mut it = name.split_whitespace().filter_map(|w| w.chars().next());
    let a = it.next();
    let b = it.next_back();
    match (a, b) {
        (Some(a), Some(b)) => format!("{}{}", a, b).to_uppercase(),
        (Some(a), None) => a.to_uppercase().to_string(),
        _ => "?".into(),
    }
}
/// Initials of the signed-in user: a one-word name gives its first two letters ("Memon" = "ME").
pub fn user_initials(name: &str) -> String {
    if name.split_whitespace().count() == 1 {
        name.trim()
            .chars()
            .take(2)
            .collect::<String>()
            .to_uppercase()
    } else {
        initials(name)
    }
}
/// Round avatar with initials (`.av`), colour picked from the name like the artifact does.
pub fn avatar<'a, M: 'a>(name: &str, size: f32) -> Element<'a, M> {
    let idx = name
        .bytes()
        .fold(0usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize))
        % 6;
    container(tb(initials(name), if size > 36.0 { 13.0 } else { 11.0 }))
        .width(size)
        .height(size)
        .center(size)
        .style(move |th: &Theme| container::Style {
            background: Some(Background::Color(pal(th).av[idx])),
            text_color: Some(Color::WHITE),
            border: border::rounded(size / 2.0),
            ..Default::default()
        })
        .into()
}
/// Round avatar tinted with the accent (`.avp`, used for the signed-in user).
pub fn avatar_tint<'a, M: 'a>(label: &str, size: f32) -> Element<'a, M> {
    container(tb(label.to_string(), 12.0))
        .width(size)
        .height(size)
        .center(size)
        .style(move |th: &Theme| {
            let p = pal(th);
            container::Style {
                background: Some(Background::Color(alpha(p.pri, 0.2))),
                text_color: Some(p.pri_ink),
                border: border::rounded(size / 2.0),
                ..Default::default()
            }
        })
        .into()
}

// ---------- inputs ----------
pub fn input_style(th: &Theme, st: text_input::Status) -> text_input::Style {
    let p = pal(th);
    let focus = matches!(st, text_input::Status::Focused { .. });
    text_input::Style {
        background: Background::Color(mix(p.bg, p.card, 0.4)),
        border: Border {
            color: if focus { p.pri_ink } else { p.bd },
            width: 1.0,
            radius: border::radius(8),
        },
        icon: p.mfg,
        placeholder: p.mfg,
        value: p.fg,
        selection: alpha(p.pri, 0.35),
    }
}
/// Multi-line text box: same look as the single-line input.
pub fn editor_style(
    th: &Theme,
    st: iced::widget::text_editor::Status,
) -> iced::widget::text_editor::Style {
    let p = pal(th);
    let focus = matches!(st, iced::widget::text_editor::Status::Focused { .. });
    iced::widget::text_editor::Style {
        background: Background::Color(mix(p.bg, p.card, 0.4)),
        border: Border {
            color: if focus { p.pri_ink } else { p.bd },
            width: 1.0,
            radius: border::radius(8),
        },
        placeholder: p.mfg,
        value: p.fg,
        selection: alpha(p.pri, 0.35),
    }
}
pub fn input<'a, M: Clone + 'a>(ph: &str, v: &str) -> text_input::TextInput<'a, M> {
    text_input(ph, v)
        .size(14)
        .padding([9.0, 12.0])
        .font(font(Weight::Normal))
        .style(input_style)
}
/// Separate values of one cell, each in its own box. Boxes that do not fit in `max_w` become "+N".
pub fn chips<'a, M: 'a>(p: P, parts: &[String], max_w: f32) -> Element<'a, M> {
    let mut r = iced::widget::row![]
        .spacing(6)
        .align_y(iced::Alignment::Center);
    let mut used = 0.0;
    for (i, part) in parts.iter().enumerate() {
        let w = text_w(part, 12.0) + 18.0;
        let more = parts.len() - i;
        // keep room for the "+N" box when more values follow
        let reserve = if more > 1 { 34.0 } else { 0.0 };
        if used + w + reserve > max_w && i > 0 {
            r = r.push(chip_box(p, format!("+{more}")));
            return r.into();
        }
        used += w + 6.0;
        r = r.push(chip_box(p, part.clone()));
    }
    r.into()
}
fn chip_box<'a, M: 'a>(p: P, label: String) -> Element<'a, M> {
    container(
        tm(label, 12.0)
            .color(p.fg)
            .wrapping(iced::widget::text::Wrapping::None),
    )
    .padding([2, 8])
    .style(outline(|p| p.mutc, |p| p.bd, 6.0))
    .into()
}

/// A secret field with a Show / Hide button next to it (one look for every secret field).
/// `show` is the revealed state; `toggle` is the message the button sends.
pub fn secret_row<'a, M: Clone + 'a>(
    p: P,
    input: text_input::TextInput<'a, M>,
    show: bool,
    toggle: M,
) -> Element<'a, M> {
    iced::widget::row![
        input.secure(!show),
        btn(
            p,
            K::Out,
            if show { "Hide" } else { "Show" },
            Some("eye"),
            true
        )
        .on_press(toggle)
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center)
    .into()
}
pub fn pick_style(th: &Theme, st: pick_list::Status) -> pick_list::Style {
    let p = pal(th);
    let focus = matches!(st, pick_list::Status::Opened { .. });
    pick_list::Style {
        text_color: p.fg,
        placeholder_color: p.mfg,
        handle_color: p.mfg,
        background: Background::Color(mix(p.bg, p.card, 0.4)),
        border: Border {
            color: if focus { p.pri_ink } else { p.bd },
            width: 1.0,
            radius: border::radius(8),
        },
    }
}
pub fn menu_style(th: &Theme) -> iced::overlay::menu::Style {
    let p = pal(th);
    iced::overlay::menu::Style {
        background: Background::Color(p.pop),
        border: Border {
            color: p.bd,
            width: 1.0,
            radius: border::radius(8),
        },
        text_color: p.fg,
        selected_text_color: p.fg,
        selected_background: Background::Color(p.mutc),
        shadow: Shadow::default(),
    }
}
/// Events emitted by the legacy native pick-list wrapper.
#[derive(Debug, Clone, Copy)]
pub struct MenuEv(pub bool);

#[derive(Debug, Clone)]
pub enum PickEv {
    Toggle(u32, bool, bool),
    Search(u32, String),
}

thread_local! {
    static MENU_EPOCH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static PICK_CURSOR: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static ACTIVE_PICK: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
    static PICK_QUERY: RefCell<String> = const { RefCell::new(String::new()) };
    static PICK_DARK: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

pub fn begin_pick_pass(active: Option<u32>, query: &str, dark: bool) {
    PICK_CURSOR.with(|cursor| cursor.set(0));
    ACTIVE_PICK.with(|current| current.set(active));
    PICK_QUERY.with(|current| *current.borrow_mut() = query.to_string());
    PICK_DARK.with(|current| current.set(dark));
}

/// Closes every open dropdown menu (Escape). The pick list keeps its "open" flag in widget state, and
/// the state is dropped when the widget at that place in the tree changes type, so the next view wraps
/// the lists differently (see `menu_wrap`).
pub fn reset_menus() {
    MENU_EPOCH.with(|e| e.set(e.get().wrapping_add(1)));
    ACTIVE_PICK.with(|current| current.set(None));
    PICK_QUERY.with(|current| current.borrow_mut().clear());
}

fn next_pick_id() -> u32 {
    PICK_CURSOR.with(|cursor| {
        let id = cursor.get();
        cursor.set(id.wrapping_add(1));
        id
    })
}

/// Wraps a dropdown so that `reset_menus` drops its open state.
pub fn menu_wrap<'a, M: 'a>(e: impl Into<Element<'a, M>>, width: Length) -> Element<'a, M> {
    let e: Element<'a, M> = e.into();
    if MENU_EPOCH.with(|e| e.get()).is_multiple_of(2) {
        container(e).width(width).into()
    } else {
        iced::widget::column![e].width(width).into()
    }
}

/// A dropdown with the app style. Use `.placeholder()` and `.width()`, then `.into()`.
pub struct Pick<'a, T, L, V, M>
where
    T: ToString + PartialEq + Clone,
    L: std::borrow::Borrow<[T]>,
    V: std::borrow::Borrow<T>,
{
    inner: pick_list::PickList<'a, T, L, V, M>,
    width: Length,
}

impl<'a, T, L, V, M> Pick<'a, T, L, V, M>
where
    T: ToString + PartialEq + Clone + 'a,
    L: std::borrow::Borrow<[T]> + 'a,
    V: std::borrow::Borrow<T> + 'a,
    M: Clone + 'a,
{
    pub fn placeholder(mut self, p: impl Into<String>) -> Self {
        self.inner = self.inner.placeholder(p);
        self
    }
    pub fn width(mut self, w: impl Into<Length>) -> Self {
        let w = w.into();
        self.inner = self.inner.width(w);
        self.width = w;
        self
    }
}

impl<'a, T, L, V, M> From<Pick<'a, T, L, V, M>> for Element<'a, M>
where
    T: ToString + PartialEq + Clone + 'a,
    L: std::borrow::Borrow<[T]> + 'a,
    V: std::borrow::Borrow<T> + 'a,
    M: Clone + 'a,
{
    fn from(p: Pick<'a, T, L, V, M>) -> Self {
        menu_wrap(p.inner, p.width)
    }
}

pub fn native_pick<'a, T, L, V, M>(
    options: L,
    selected: Option<V>,
    on: impl Fn(T) -> M + 'a,
) -> Pick<'a, T, L, V, M>
where
    T: ToString + PartialEq + Clone + 'a,
    L: std::borrow::Borrow<[T]> + 'a,
    V: std::borrow::Borrow<T> + 'a,
    M: Clone + From<MenuEv> + 'a,
{
    Pick {
        inner: pick_list(options, selected, on)
            .text_size(14)
            .padding([9.0, 12.0])
            .font(font(Weight::Normal))
            .style(pick_style)
            .menu_style(menu_style)
            .on_open(M::from(MenuEv(true)))
            .on_close(M::from(MenuEv(false))),
        width: Length::Shrink,
    }
}

pub struct SearchPick<'a, M> {
    options: Vec<String>,
    selected: Vec<String>,
    placeholder: String,
    width: Length,
    id: u32,
    open: bool,
    multi: bool,
    query: String,
    palette: P,
    on: std::rc::Rc<dyn Fn(String) -> M + 'a>,
}

impl<'a, M> SearchPick<'a, M> {
    pub fn placeholder(mut self, value: impl Into<String>) -> Self {
        self.placeholder = value.into();
        self
    }

    pub fn width(mut self, value: impl Into<Length>) -> Self {
        self.width = value.into();
        self
    }

    pub fn multi_select(mut self) -> Self {
        self.multi = true;
        self
    }
}

impl<'a, M> From<SearchPick<'a, M>> for Element<'a, M>
where
    M: Clone + From<PickEv> + 'a,
{
    fn from(p: SearchPick<'a, M>) -> Self {
        let label = if p.selected.is_empty() {
            p.placeholder.clone()
        } else {
            p.selected.join(", ")
        };
        let trigger = button(
            iced::widget::row![
                tm(label, 14.0).color(p.palette.fg).width(Length::Fill),
                icon("chevD", 14.0, p.palette.mfg)
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .width(p.width)
        .padding([9.0, 12.0])
        .style(pick_trigger_style)
        .on_press(M::from(PickEv::Toggle(p.id, !p.open, p.multi)));

        let mut content = iced::widget::column![trigger].spacing(0);
        if p.open {
            let id = p.id;
            let query = p.query.to_lowercase();
            let search = input("Search options...", &p.query)
                .on_input(move |value| M::from(PickEv::Search(id, value)));
            let search_row = iced::widget::row![
                container(search).width(Length::FillPortion(1)),
                Space::new().width(Length::FillPortion(1))
            ]
            .width(p.width);

            let visible: Vec<String> = p
                .options
                .iter()
                .filter(|option| option.to_lowercase().contains(&query))
                .cloned()
                .collect();
            let mut items = iced::widget::column![].spacing(2);
            for option in visible.iter() {
                let selected = p.selected.contains(option);
                let marker: Element<'a, M> = if selected {
                    icon("check", 14.0, p.palette.pri_ink).into()
                } else {
                    Space::new().width(14).into()
                };
                let mut next = p.selected.clone();
                if !p.multi {
                    next = vec![option.clone()];
                } else if option == "Any" || option == "(ignore)" || option.starts_with("All ") {
                    next = if selected {
                        Vec::new()
                    } else {
                        vec![option.clone()]
                    };
                } else {
                    next.retain(|value| {
                        value != "Any" && value != "(ignore)" && !value.starts_with("All ")
                    });
                    if selected {
                        next.retain(|value| value != option);
                    } else {
                        next.push(option.clone());
                    }
                }
                let on = p.on.clone();
                items = items.push(
                    button(
                        iced::widget::row![
                            container(marker).width(18),
                            tm(option.clone(), 13.0)
                                .color(p.palette.fg)
                                .width(Length::Fill)
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .width(Length::Fill)
                    .height(32)
                    .padding([0, 8])
                    .style(pick_option_style(selected))
                    .on_press(on(if p.multi {
                        next.join(",")
                    } else {
                        option.clone()
                    })),
                );
            }
            if visible.is_empty() {
                items = items
                    .push(container(tm("No options found", 12.0).color(p.palette.mfg)).padding(8));
            }
            let list_height = (visible.len().min(6).max(1) as f32) * 34.0;
            let menu = container(
                iced::widget::column![
                    search_row,
                    scrollable(items)
                        .height(Length::Fixed(list_height))
                        .style(scroll_style)
                ]
                .spacing(8),
            )
            .padding(8)
            .width(p.width)
            .style(menu_container_style);
            content = content.push(menu);
        }
        content.width(p.width).into()
    }
}

fn pick_trigger_style(th: &Theme, status: button::Status) -> button::Style {
    let p = pal(th);
    button::Style {
        background: Some(Background::Color(mix(p.bg, p.card, 0.4))),
        text_color: p.fg,
        border: Border {
            color: if matches!(status, button::Status::Hovered | button::Status::Pressed) {
                p.pri_ink
            } else {
                p.bd
            },
            width: 1.0,
            radius: border::radius(8),
        },
        shadow: Shadow::default(),
        snap: true,
    }
}

fn pick_option_style(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |th, status| {
        let p = pal(th);
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: if selected || hovered {
                Some(Background::Color(p.mutc))
            } else {
                None
            },
            text_color: if selected { p.pri_ink } else { p.fg },
            border: border::rounded(6),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

fn menu_container_style(th: &Theme) -> container::Style {
    let p = pal(th);
    container::Style {
        background: Some(Background::Color(p.pop)),
        border: Border {
            color: p.bd,
            width: 1.0,
            radius: border::radius(8),
        },
        shadow: Shadow::default(),
        text_color: None,
        snap: true,
    }
}

pub fn pick<'a, T, L, V, M>(
    options: L,
    selected: Option<V>,
    on: impl Fn(String) -> M + 'a,
) -> SearchPick<'a, M>
where
    T: ToString + Clone + 'a,
    L: std::borrow::Borrow<[T]> + 'a,
    V: std::borrow::Borrow<T> + 'a,
    M: Clone + From<PickEv> + 'a,
{
    let selected = selected
        .map(|value| value.borrow().to_string())
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .collect();
    let id = next_pick_id();
    SearchPick {
        options: options.borrow().iter().map(ToString::to_string).collect(),
        selected,
        placeholder: String::new(),
        width: Length::Shrink,
        id,
        open: ACTIVE_PICK.with(|active| active.get() == Some(id)),
        multi: false,
        query: PICK_QUERY.with(|query| query.borrow().clone()),
        palette: if PICK_DARK.with(|dark| dark.get()) {
            DARK
        } else {
            LIGHT
        },
        on: std::rc::Rc::new(on),
    }
}

pub fn check_style(th: &Theme, st: checkbox::Status) -> checkbox::Style {
    let p = pal(th);
    let on = match st {
        checkbox::Status::Active { is_checked }
        | checkbox::Status::Hovered { is_checked }
        | checkbox::Status::Disabled { is_checked } => is_checked,
    };
    checkbox::Style {
        background: Background::Color(if on {
            p.pri_ink
        } else {
            mix(p.bg, p.card, 0.4)
        }),
        icon_color: if on {
            if p.dark {
                p.prf
            } else {
                Color::WHITE
            }
        } else {
            p.fg
        },
        border: Border {
            color: if on {
                p.pri_ink
            } else {
                mix(p.bd, p.mfg, 0.45)
            },
            width: 1.0,
            radius: border::radius(4),
        },
        text_color: Some(p.fg),
    }
}
pub fn check<'a, M: 'a>(on: bool) -> checkbox::Checkbox<'a, M> {
    checkbox(on).size(16).style(check_style)
}
pub fn scroll_style(th: &Theme, st: scrollable::Status) -> scrollable::Style {
    let p = pal(th);
    let mut s = scrollable::default(th, st);
    for r in [&mut s.vertical_rail, &mut s.horizontal_rail] {
        r.background = None;
        r.border = Border::default();
        r.scroller.background = Background::Color(alpha(p.mfg, 0.35));
        r.scroller.border = border::rounded(99);
    }
    s
}

// ---------- small layout helpers ----------
/// Field label (`.lbl`): 14 px medium.
pub fn label<'a>(s: impl iced::widget::text::IntoFragment<'a>) -> iced::widget::Text<'a> {
    tm(s, 14.0)
}
pub fn muted<'a>(
    p: P,
    s: impl iced::widget::text::IntoFragment<'a>,
    size: f32,
) -> iced::widget::Text<'a> {
    t(s, size).color(p.mfg)
}

pub fn plain_style(th: &Theme, _st: button::Status) -> button::Style {
    let p = pal(th);
    button::Style {
        background: None,
        text_color: p.fg,
        border: Border::default(),
        shadow: Shadow::default(),
        snap: true,
    }
}
/// Square tile with initials (company logo tile).
pub fn tile<'a, M: 'a>(name: &str, size: f32) -> Element<'a, M> {
    let idx = name
        .bytes()
        .fold(0usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize))
        % 6;
    container(tb(initials(name), 11.0))
        .width(size)
        .height(size)
        .center(size)
        .style(move |th: &Theme| container::Style {
            background: Some(Background::Color(pal(th).av[idx])),
            text_color: Some(Color::WHITE),
            border: border::rounded(8),
            ..Default::default()
        })
        .into()
}
