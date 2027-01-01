use gpui::{App, BoxShadow, Global, Hsla, Pixels, hsla, point, px};

/// The system font, as the sites use it.
pub const FONT: &str = ".SystemUIFont";

const FULL_TURN: f32 = 360.0;
const PERCENT: f32 = 100.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub is_dark: bool,
    pub background: Hsla,
    pub foreground: Hsla,
    pub card: Hsla,
    pub card_foreground: Hsla,
    pub primary: Hsla,
    pub primary_foreground: Hsla,
    pub primary_ink: Hsla,
    pub muted_foreground: Hsla,
    pub destructive: Hsla,
    pub border: Hsla,
    pub input: Hsla,
    pub ring: Hsla,
}

impl Global for Theme {}

/// Takes the three numbers as the stylesheet writes them.
fn hsl(hue: f32, saturation: f32, lightness: f32) -> Hsla {
    hsla(
        hue / FULL_TURN,
        saturation / PERCENT,
        lightness / PERCENT,
        1.0,
    )
}

impl Theme {
    pub fn light() -> Self {
        Self {
            is_dark: false,
            background: hsl(240.0, 11.0, 98.0),
            foreground: hsl(240.0, 6.0, 10.0),
            card: hsl(0.0, 0.0, 100.0),
            card_foreground: hsl(240.0, 6.0, 10.0),
            primary: hsl(18.0, 100.0, 40.0),
            primary_foreground: hsl(0.0, 0.0, 100.0),
            primary_ink: hsl(18.0, 100.0, 35.0),
            muted_foreground: hsl(240.0, 4.0, 42.0),
            destructive: hsl(0.0, 84.0, 60.0),
            border: hsl(240.0, 3.0, 89.0),
            input: hsl(240.0, 3.0, 89.0),
            ring: hsl(18.0, 100.0, 40.0),
        }
    }

    pub fn dark() -> Self {
        Self {
            is_dark: true,
            background: hsl(240.0, 5.0, 7.0),
            foreground: hsl(240.0, 5.0, 90.0),
            card: hsl(240.0, 5.0, 10.0),
            card_foreground: hsl(240.0, 5.0, 90.0),
            primary: hsl(18.0, 100.0, 40.0),
            primary_foreground: hsl(0.0, 0.0, 100.0),
            primary_ink: hsl(20.0, 95.0, 62.0),
            muted_foreground: hsl(240.0, 5.0, 62.0),
            destructive: hsl(0.0, 72.0, 51.0),
            border: hsl(240.0, 4.0, 16.0),
            input: hsl(240.0, 4.0, 18.0),
            ring: hsl(0.0, 0.0, 40.0),
        }
    }

    pub fn of(cx: &App) -> Self {
        *cx.global::<Self>()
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
