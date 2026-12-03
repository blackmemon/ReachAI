//! Colours and fonts of the ReachAI artifact (its THEME TOKENS block), dark and light.
use iced::theme::Palette;
use iced::{Color, Font, Theme};

const fn rgb(h: u32) -> Color {
    Color {
        r: ((h >> 16) & 255) as f32 / 255.0,
        g: ((h >> 8) & 255) as f32 / 255.0,
        b: (h & 255) as f32 / 255.0,
        a: 1.0,
    }
}

pub const PRI: Color = rgb(0x78C6FF);
pub const DARK: Palette = Palette {
    background: rgb(0x010101),
    text: rgb(0xe2e6e8),
    primary: PRI,
    success: rgb(0x2f9f3d),
    warning: rgb(0xed9a00),
    danger: rgb(0xff3a37),
};
pub const LIGHT: Palette = Palette {
    background: rgb(0xF5FBFF),
    text: rgb(0x0b2236),
    primary: PRI,
    success: rgb(0x007406),
    warning: rgb(0xed9a00),
    danger: rgb(0xe7000b),
};
// card, border, muted text
pub fn card(dark: bool) -> Color {
    if dark {
        rgb(0x141414)
    } else {
        rgb(0xffffff)
    }
}
pub fn border(dark: bool) -> Color {
    if dark {
        rgb(0x292929)
    } else {
        rgb(0xD6F0FF)
    }
}
pub fn muted(dark: bool) -> Color {
    if dark {
        rgb(0x869197)
    } else {
        rgb(0x616b70)
    }
}
pub fn sidebar(dark: bool) -> Color {
    if dark {
        rgb(0x040404)
    } else {
        rgb(0xffffff)
    }
}
pub fn sidebar_active(dark: bool) -> Color {
    if dark {
        rgb(0x161616)
    } else {
        rgb(0xeff2f4)
    }
}

pub const GEIST: Font = Font::with_name("Geist");
pub const GEIST_MONO: Font = Font::with_name("Geist Mono");

pub fn theme(dark: bool) -> Theme {
    Theme::custom(
        if dark {
            "ReachAI Dark"
        } else {
            "ReachAI Light"
        },
        if dark { DARK } else { LIGHT },
    )
}

pub const REGULAR: &[u8] = include_bytes!("../assets/fonts/Geist-Regular.ttf");
pub const MEDIUM: &[u8] = include_bytes!("../assets/fonts/Geist-Medium.ttf");
pub const SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Geist-SemiBold.ttf");
pub const MONO: &[u8] = include_bytes!("../assets/fonts/GeistMono-Regular.ttf");

/// Saved choice (browser only). Default: dark, like the artifact.
pub fn saved_dark() -> bool {
    crate::platform::get_pref("theme")
        .map(|v| v != "light")
        .unwrap_or(true)
}
pub fn save_dark(d: bool) {
    crate::platform::set_pref("theme", if d { "dark" } else { "light" });
}
