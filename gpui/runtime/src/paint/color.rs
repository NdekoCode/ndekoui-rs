//! Colours mixed as the browser does: in oklab, weighted by their alpha.

use gpui::{Hsla, Rgba};

const PERCENT: f32 = 100.0;
const FULL_TURN: f32 = 360.0;
const HALF_TURN: f32 = 180.0;
/// Under this chroma a colour has no hue of its own.
const GREY: f32 = 0.0002;

/// A colour in oklab. `mix` reads it, and gradients step through it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lab {
    lightness: f32,
    a: f32,
    b: f32,
    alpha: f32,
}

fn to_linear(channel: f32) -> f32 {
    let is_dark = channel <= 0.04045;
    if is_dark {
        return channel / 12.92;
    }
    ((channel + 0.055) / 1.055).powf(2.4)
}

fn to_gamma(channel: f32) -> f32 {
    let is_dark = channel <= 0.003_130_8;
    if is_dark {
        return channel * 12.92;
    }
    1.055 * channel.powf(1.0 / 2.4) - 0.055
}

fn lerp(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

impl From<Hsla> for Lab {
    fn from(color: Hsla) -> Self {
        let rgba = Rgba::from(color);
        let red = to_linear(rgba.r);
        let green = to_linear(rgba.g);
        let blue = to_linear(rgba.b);
        let long = 0.412_221_46 * red + 0.536_332_55 * green + 0.051_445_995 * blue;
        let medium = 0.211_903_5 * red + 0.680_699_5 * green + 0.107_396_96 * blue;
        let short = 0.088_302_46 * red + 0.281_718_85 * green + 0.629_978_7 * blue;
        let long = long.cbrt();
        let medium = medium.cbrt();
        let short = short.cbrt();
        Self {
            lightness: 0.210_454_26 * long + 0.793_617_8 * medium - 0.004_072_047 * short,
            a: 1.977_998_5 * long - 2.428_592_2 * medium + 0.450_593_7 * short,
            b: 0.025_904_037 * long + 0.782_771_77 * medium - 0.808_675_77 * short,
            alpha: rgba.a,
        }
    }
}

impl From<Lab> for Hsla {
    fn from(color: Lab) -> Self {
        let Lab {
            lightness,
            a,
            b,
            alpha,
        } = color;
        let long = lightness + 0.396_337_78 * a + 0.215_803_76 * b;
        let medium = lightness - 0.105_561_346 * a - 0.063_854_17 * b;
        let short = lightness - 0.089_484_18 * a - 1.291_485_5 * b;
        let long = long.powi(3);
        let medium = medium.powi(3);
        let short = short.powi(3);
        let red = 4.076_741_7 * long - 3.307_711_6 * medium + 0.230_969_94 * short;
        let green = -1.268_438 * long + 2.609_757_4 * medium - 0.341_319_38 * short;
        let blue = -0.004_196_086_3 * long - 0.703_418_6 * medium + 1.707_614_7 * short;
        Self::from(Rgba {
            r: to_gamma(red).clamp(0.0, 1.0),
            g: to_gamma(green).clamp(0.0, 1.0),
            b: to_gamma(blue).clamp(0.0, 1.0),
            a: alpha,
        })
    }
}

impl Lab {
    /// A see-through colour weighs less, so `transparent` never darkens the other one.
    pub(crate) fn toward(self, other: Self, share: f32) -> Self {
        let alpha = lerp(self.alpha, other.alpha, share);
        let is_clear = alpha <= 0.0;
        if is_clear {
            return Self {
                alpha: 0.0,
                ..other
            };
        }
        let part = |from: f32, to: f32| {
            let weighted = lerp(from * self.alpha, to * other.alpha, share);
            weighted / alpha
        };
        Self {
            lightness: part(self.lightness, other.lightness),
            a: part(self.a, other.a),
            b: part(self.b, other.b),
            alpha,
        }
    }
}

/// `color-mix(in oklab, a 30%, b)` is `mix(a, b, 0.3)`. A value above 1 is read as a percentage.
pub fn mix(a: impl Into<Hsla>, b: impl Into<Hsla>, share_of_a: f32) -> Hsla {
    let first = Lab::from(a.into());
    let second = Lab::from(b.into());
    let mixed = second.toward(first, share_of(share_of_a));
    Hsla::from(mixed)
}

fn share_of(value: f32) -> f32 {
    let is_percent = value > 1.0;
    if is_percent {
        return (value / PERCENT).min(1.0);
    }
    value.max(0.0)
}

/// `color-mix(in oklch, a 22%, b)`: the hue turns the short way round.
pub fn mix_oklch(a: impl Into<Hsla>, b: impl Into<Hsla>, share_of_a: f32) -> Hsla {
    let first = Lab::from(b.into());
    let second = Lab::from(a.into());
    let share = share_of(share_of_a);
    let first_chroma = first.a.hypot(first.b);
    let second_chroma = second.a.hypot(second.b);
    let mut first_hue = first.b.atan2(first.a).to_degrees();
    let mut second_hue = second.b.atan2(second.a).to_degrees();
    if first_chroma < GREY {
        first_hue = second_hue;
    }
    if second_chroma < GREY {
        second_hue = first_hue;
    }
    let turn = (second_hue - first_hue + HALF_TURN + FULL_TURN).rem_euclid(FULL_TURN) - HALF_TURN;
    let hue = (first_hue + turn * share).to_radians();
    let chroma = lerp(first_chroma, second_chroma, share);
    let mixed = Lab {
        lightness: lerp(first.lightness, second.lightness, share),
        a: chroma * hue.cos(),
        b: chroma * hue.sin(),
        alpha: lerp(first.alpha, second.alpha, share),
    };
    Hsla::from(mixed)
}

/// `oklab(0.7 0.1 0.05)`.
pub fn oklab(lightness: f32, a: f32, b: f32) -> Hsla {
    Hsla::from(Lab {
        lightness,
        a,
        b,
        alpha: 1.0,
    })
}

/// `oklch(0.98 0.05 95)`, the hue in degrees.
pub fn oklch(lightness: f32, chroma: f32, hue: f32) -> Hsla {
    let hue = hue.to_radians();
    oklab(lightness, chroma * hue.cos(), chroma * hue.sin())
}

pub fn transparent() -> Hsla {
    gpui::transparent_black()
}

/// Between two colours, as a CSS transition goes.
pub(crate) fn between(from: Hsla, to: Hsla, share: f32) -> Hsla {
    let from = Rgba::from(from);
    let to = Rgba::from(to);
    let alpha = lerp(from.a, to.a, share);
    let is_clear = alpha <= 0.0;
    if is_clear {
        return Hsla::from(Rgba { a: 0.0, ..to });
    }
    let part = |start: f32, end: f32| {
        let weighted = lerp(start * from.a, end * to.a, share);
        (weighted / alpha).clamp(0.0, 1.0)
    };
    Hsla::from(Rgba {
        r: part(from.r, to.r),
        g: part(from.g, to.g),
        b: part(from.b, to.b),
        a: alpha,
    })
}

/// `#rrggbb`, the alpha apart.
pub fn hex(color: Hsla) -> String {
    let [red, green, blue, _] = u32::from(rounded(color)).to_be_bytes();
    format!("#{red:02x}{green:02x}{blue:02x}")
}

fn rounded(color: Hsla) -> Rgba {
    const HALF_STEP: f32 = 0.5 / 255.0;
    let mut rgba = Rgba::from(color);
    rgba.r = (rgba.r + HALF_STEP).min(1.0);
    rgba.g = (rgba.g + HALF_STEP).min(1.0);
    rgba.b = (rgba.b + HALF_STEP).min(1.0);
    rgba
}
