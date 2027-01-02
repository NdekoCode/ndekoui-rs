//! The colours and radii of ndeko.css, light and dark, for the ten presets.

mod in_dark;
mod presets;

use std::cell::Cell;

use gpui::{App, BoxShadow, Global, Hsla, Pixels, Window, point, px};

pub use in_dark::{InDark, in_dark};
use presets::PRESETS;
pub use presets::Theme;

/// The system font, as the sites use it. A page in a browser has none: it loads Geist itself.
#[cfg(not(target_family = "wasm"))]
pub const FONT: &str = ".SystemUIFont";
#[cfg(target_family = "wasm")]
pub const FONT: &str = "Geist";

#[cfg(target_os = "windows")]
pub const MONO: &str = "Consolas";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub const MONO: &str = "Menlo";
#[cfg(target_family = "wasm")]
pub const MONO: &str = "Geist Mono";
#[cfg(not(any(
    target_os = "windows",
    target_os = "macos",
    target_os = "ios",
    target_family = "wasm"
)))]
pub const MONO: &str = "DejaVu Sans Mono";

#[cfg(any(target_os = "windows", target_os = "macos", target_os = "ios"))]
pub const SERIF: &str = "Georgia";
#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "ios")))]
pub const SERIF: &str = "DejaVu Serif";

const FULL_TURN: f32 = 360.0;
const PERCENT: f32 = 100.0;

thread_local! {
    static CURRENT: Cell<Theme> = const { Cell::new(PRESETS[0].0) };
    /// The size of a dot of the screen that shows the window being drawn.
    static DOT: Cell<Pixels> = const { Cell::new(px(0.0)) };
}

/// The theme in use, readable anywhere on the main thread.
pub fn theme() -> Theme {
    let mut theme = CURRENT.get();
    // Half a pixel is no line on a screen with one dot per pixel: GPUI would round a side away.
    theme.hairline = theme.hairline.max(DOT.get());
    theme
}

/// Tells on which screen the next lines are drawn.
pub(crate) fn measure_dot(window: &Window) {
    DOT.set(px(1.0 / window.scale_factor()));
}

impl Global for Theme {}

/// Runs `work` with another theme than the one around it.
pub(crate) fn with_theme<R>(theme: Theme, work: impl FnOnce() -> R) -> R {
    let around = CURRENT.replace(theme);
    let result = work();
    CURRENT.set(around);
    result
}

/// Takes the three numbers as the stylesheet writes them.
const fn hsl(hue: f32, saturation: f32, lightness: f32) -> Hsla {
    Hsla {
        h: hue / FULL_TURN,
        s: saturation / PERCENT,
        l: lightness / PERCENT,
        a: 1.0,
    }
}

impl Theme {
    /// The names `Theme::preset` knows, the default one first.
    pub fn names() -> impl Iterator<Item = &'static str> {
        PRESETS.iter().map(|(light, _)| light.name)
    }

    /// An unknown name gives the default preset.
    pub fn preset(name: &str, is_dark: bool) -> Self {
        let found = PRESETS.iter().find(|(light, _)| light.name == name);
        let (light, dark) = found.unwrap_or(&PRESETS[0]);
        if is_dark {
            return *dark;
        }
        *light
    }

    /// Sets the theme and draws every window again.
    pub fn apply(cx: &mut App, theme: Self) {
        CURRENT.set(theme);
        cx.set_global(theme);
        cx.refresh_windows();
    }

    pub fn light() -> Self {
        PRESETS[0].0
    }

    pub fn dark() -> Self {
        PRESETS[0].1
    }

    pub fn of(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_else(theme)
    }
}

/// A line around a box that takes no room, as `ring-1` draws it.
pub fn ring(color: Hsla, width: Pixels) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: width,
        inset: false,
    }
}

pub fn drop(color: Hsla, down: Pixels, blur: Pixels) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.0), down),
        blur_radius: blur,
        spread_radius: px(0.0),
        inset: false,
    }
}

pub fn top_light(color: Hsla) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.0), px(1.0)),
        blur_radius: px(0.0),
        spread_radius: px(0.0),
        inset: true,
    }
}
