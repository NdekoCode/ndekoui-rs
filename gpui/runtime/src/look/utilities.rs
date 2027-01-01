//! The `@utility` rules of ndeko.css and of the site's stylesheet, under the same names.

use gpui::{BoxShadow, FontWeight, Hsla, Pixels, Styled, black, hsla, px, white};

use super::{Curve, Look, Moves};
use crate::paint::{RadialGradient, mix, mix_oklch, oklch, transparent};
use crate::theme::{MONO, theme};

const TO_BOTTOM: f32 = 180.0;
const REVEAL_MS: u64 = 600;

/// The thinnest line: half a pixel, drawn as one real pixel at least.
pub fn hairline() -> Pixels {
    theme().hairline
}

fn shade(alpha: f32) -> Hsla {
    black().opacity(alpha)
}

fn light(alpha: f32) -> Hsla {
    white().opacity(alpha)
}

fn inner_line(color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.0), px(0.0), color)
        .spread_radius(hairline())
        .inset()
}

fn outer_line(color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.0), px(0.0), color).spread_radius(hairline())
}

/// A light or a shade on the inner edge: 1 lights the top, -1 shades the bottom.
fn inner_edge(down: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.0), px(down), color).inset()
}

fn under(down: f32, blur: f32, spread: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.0), px(down), color)
        .blur_radius(px(blur))
        .spread_radius(px(spread))
}

impl Look {
    pub fn hairline_border(self) -> Self {
        self.border(hairline())
    }

    pub fn hairline_t(self) -> Self {
        self.border_t(hairline())
    }

    pub fn hairline_b(self) -> Self {
        self.border_b(hairline())
    }

    pub fn hairline_l(self) -> Self {
        self.border_l(hairline())
    }

    pub fn hairline_r(self) -> Self {
        self.border_r(hairline())
    }

    pub fn hairline_x(self) -> Self {
        self.border_x(hairline())
    }

    pub fn hairline_y(self) -> Self {
        self.border_y(hairline())
    }

    pub fn hairline_divide_y(self) -> Self {
        self.children_look(|look| look.not_last(|look| look.border_t(px(0.0)).hairline_b()))
    }

    pub fn hairline_divide_x(self) -> Self {
        self.children_look(|look| look.not_last(|look| look.border_l(px(0.0)).hairline_r()))
    }

    /// The width alone: `ring_color` gives the colour.
    pub fn hairline_ring(self) -> Self {
        self.ring_width(hairline())
    }

    pub fn chip_3d(self, chip: impl Into<Hsla>) -> Self {
        let chip = chip.into();
        let clear = |share: f32| mix(chip, transparent(), share);
        if theme().is_dark {
            return self
                .text_color(mix(chip, white(), 0.62))
                .no_gradient()
                .gradient(TO_BOTTOM, &[(clear(0.16), 0.0), (clear(0.24), 1.0)])
                .shadow_css(&[inner_line(clear(0.36)), inner_edge(1.0, light(0.06))]);
        }
        self.text_color(mix(chip, black(), 0.72))
            .no_gradient()
            .gradient(
                TO_BOTTOM,
                &[
                    (mix(chip, white(), 0.07), 0.0),
                    (mix(chip, white(), 0.17), 1.0),
                ],
            )
            .shadow_css(&[
                inner_line(clear(0.30)),
                inner_edge(-1.0, clear(0.26)),
                under(1.0, 1.5, 0.0, clear(0.16)),
            ])
    }

    pub fn keycap_3d(self) -> Self {
        let theme = theme();
        if theme.is_dark {
            let top = hsla(240.0 / 360.0, 0.05, 0.16, 1.0);
            let bottom = hsla(240.0 / 360.0, 0.05, 0.12, 1.0);
            return self
                .no_gradient()
                .gradient(TO_BOTTOM, &[(top, 0.0), (bottom, 1.0)])
                .shadow_css(&[inner_line(theme.border), inner_edge(1.0, light(0.06))]);
        }
        self.no_gradient()
            .gradient(
                TO_BOTTOM,
                &[(white(), 0.0), (gpui::rgb(0x00f1_f2f4).into(), 1.0)],
            )
            .shadow_css(&[
                inner_line(theme.border),
                inner_edge(-1.0, shade(0.05)),
                under(1.0, 1.5, 0.0, shade(0.05)),
            ])
    }

    pub fn gem_plate(self, gem: impl Into<Hsla>) -> Self {
        const SHINE: f32 = 135.0;
        let gem = gem.into();
        let look = self
            .text_color(white())
            .no_gradient()
            .gradient(SHINE, &[(light(0.30), 0.0), (light(0.0), 0.5)])
            .gradient(TO_BOTTOM, &[(mix(gem, white(), 0.78), 0.0), (gem, 1.0)]);
        if theme().is_dark {
            return look.shadow_css(&[inner_line(light(0.22)), inner_edge(1.0, light(0.16))]);
        }
        look.shadow_css(&[
            inner_line(light(0.28)),
            inner_edge(1.0, light(0.22)),
            outer_line(mix(gem, transparent(), 0.40)),
            under(1.0, 1.5, 0.0, mix(gem, transparent(), 0.28)),
        ])
    }

    /// `mesh-fill` with its three lights where the stylesheet puts them.
    pub fn mesh_fill(self, body: impl Into<Hsla>) -> Self {
        self.mesh_fill_at(body, (0.23, 0.23), (0.83, 0.83), (0.88, 0.18))
    }

    /// `--mesh-key`, `--mesh-shade` and `--mesh-rim`, in shares of the box.
    pub fn mesh_fill_at(
        self,
        body: impl Into<Hsla>,
        key: (f32, f32),
        shadow: (f32, f32),
        rim: (f32, f32),
    ) -> Self {
        let body = body.into();
        let spot = |center: (f32, f32), color: Hsla, end: f32| {
            // `circle at x y` reaches the farthest corner.
            let across = center.0.max(1.0 - center.0);
            let down = center.1.max(1.0 - center.1);
            let reach = across.hypot(down);
            RadialGradient {
                center,
                radius: (reach, reach),
                stops: vec![(color, 0.0), (transparent(), end)],
            }
        };
        let light = mix_oklch(body, oklch(0.98, 0.05, 95.0), 0.22);
        let dark = mix_oklch(body, oklch(0.58, 0.19, 292.0), 0.52);
        let warm = mix_oklch(body, oklch(0.82, 0.14, 18.0), 0.48);
        self.bg(body)
            .no_gradient()
            .radial(spot(key, light, 0.60))
            .radial(spot(shadow, dark, 0.66))
            .radial(spot(rim, warm, 0.50))
    }

    /// `grain-wash`: two lights at the top, seen through grain, gone at the bottom.
    pub fn grain_wash(self, ink: impl Into<Hsla>) -> Self {
        self.grain_wash_at(ink, (0.10, 0.0), (0.92, 0.0))
    }

    /// `--wash-a` and `--wash-b`, in shares of the box.
    pub fn grain_wash_at(self, ink: impl Into<Hsla>, a: (f32, f32), b: (f32, f32)) -> Self {
        let ink = ink.into();
        let is_dark = theme().is_dark;
        let strength = if is_dark { 0.9 } else { 0.6 };
        let look = self
            .no_gradient()
            .radial(RadialGradient {
                center: a,
                radius: (0.75, 1.30),
                stops: vec![(mix(ink, transparent(), 0.62), 0.0), (transparent(), 0.72)],
            })
            .radial(RadialGradient {
                center: b,
                radius: (0.60, 1.10),
                stops: vec![(mix(ink, transparent(), 0.34), 0.0), (transparent(), 0.70)],
            })
            .grain();
        look.mask_to_bottom()
            .opacity(strength)
            .transition(Moves::OPACITY, 300, Curve::Out)
            .when_data("hidden", |look| look.opacity(0.0))
    }

    fn mask_to_bottom(self) -> Self {
        self.no_mask().mask_fade(
            crate::paint::Edge::Bottom,
            gpui::relative(0.0),
            gpui::relative(1.0),
        )
    }

    pub fn surface_raised(self) -> Self {
        let theme = theme();
        let look = self.bg(theme.popover).text_color(theme.popover_foreground);
        if theme.is_dark {
            return look.shadow_css(&[
                outer_line(theme.border),
                under(12.0, 32.0, -4.0, shade(0.50)),
            ]);
        }
        look.shadow_css(&[
            outer_line(theme.border),
            under(4.0, 8.0, -2.0, shade(0.06)),
            under(12.0, 32.0, -4.0, shade(0.10)),
        ])
    }

    pub fn surface_brand(self) -> Self {
        let theme = theme();
        self.bg(theme.card).shadow_css(&[
            outer_line(mix(theme.primary, theme.border, 0.35)),
            under(1.0, 2.0, 0.0, shade(0.04)),
        ])
    }

    /// `step`, with the number the web counts by itself: a disc in the margin.
    pub fn step(self, number: usize) -> Self {
        let theme = theme();
        self.before(|look| {
            look.content(number.to_string())
                .absolute()
                .flex()
                .items_center()
                .justify_center()
                .size_9()
                .mt(px(-4.0))
                .ml(px(-50.0))
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .bg(theme.card)
                .font_family(MONO)
                .text_base()
                .font_weight(FontWeight::MEDIUM)
        })
    }

    pub fn text_tint(self) -> Self {
        let theme = theme();
        self.text_color(mix(theme.primary_ink, theme.foreground, 0.94))
    }

    /// Hidden until `.data("inview=true", true)`, then it rises into place.
    pub fn reveal(self) -> Self {
        self.reveal_from(12.0, 8.0)
    }

    pub fn reveal_plain(self) -> Self {
        self.reveal_from(16.0, 0.0)
    }

    fn reveal_from(self, down: f32, blur: f32) -> Self {
        self.opacity(0.0)
            .translate_y(px(down))
            .blur(px(blur))
            .transition(Moves::OPACITY | Moves::MOVE, REVEAL_MS, Curve::OutStrong)
            .when_data("inview=true", |look| {
                look.opacity(1.0).translate_y(px(0.0)).blur(px(0.0))
            })
            .motion_reduce(|look| look.translate_y(px(0.0)).blur(px(0.0)))
    }

    pub fn ease_out_strong(self) -> Self {
        self.transition_curve(Curve::OutStrong)
    }

    pub fn ease_in_out_strong(self) -> Self {
        self.transition_curve(Curve::InOutStrong)
    }

    pub fn ease_out_quint(self) -> Self {
        self.transition_curve(Curve::OutQuint)
    }

    pub fn ease_standard(self) -> Self {
        self.transition_curve(Curve::Standard)
    }

    pub fn ease_drawer(self) -> Self {
        self.transition_curve(Curve::Drawer)
    }
}
