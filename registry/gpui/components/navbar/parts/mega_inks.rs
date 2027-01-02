use ndekoui_gpui::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(dead_code, reason = "an app uses only some of the inks")]
pub enum Ink {
    Indigo,
    Amber,
    Rose,
    Night,
    #[default]
    Tint,
}

pub fn night_look() -> Look {
    Look::new()
        .var(
            "night",
            mix(theme().primary, Hsla::from(rgb(0x0d0d0d)), 0.14),
        )
        .bg(mix(theme().primary, Hsla::from(rgb(0x0d0d0d)), 0.14))
        .text_color(white())
        .var("ink-muted", Hsla::from(rgb(0xbbbdcb)))
        .dark(|look| {
            look.var(
                "night",
                mix(theme().primary, Hsla::from(rgb(0x070707)), 0.09),
            )
            .bg(mix(theme().primary, Hsla::from(rgb(0x070707)), 0.09))
        })
}

pub fn on_photo_look() -> Look {
    Look::new()
        .var(
            "night",
            mix(theme().primary, Hsla::from(rgb(0x0d0d0d)), 0.14),
        )
        .bg(mix(theme().primary, Hsla::from(rgb(0x0d0d0d)), 0.14))
        .text_color(white())
        .min_h_72()
        .var("ink-muted", white().opacity(0.86))
        .dark(|look| {
            look.var(
                "night",
                mix(theme().primary, Hsla::from(rgb(0x070707)), 0.09),
            )
            .bg(mix(theme().primary, Hsla::from(rgb(0x070707)), 0.09))
        })
}

fn indigo_look() -> Look {
    Look::new()
        .bg(mix(theme().primary, black(), 0.8))
        .text_color(white())
        .var("ink-muted", mix(white(), theme().primary, 0.86))
        .dark(|look| look.bg(mix(theme().primary, black(), 0.46)))
}

fn amber_look() -> Look {
    Look::new()
        .bg(Hsla::from(rgb(0xfabd54)))
        .text_color(Hsla::from(rgb(0x1d1406)))
        .var("ink-muted", Hsla::from(rgb(0x412f13)))
        .dark(|look| {
            look.bg(Hsla::from(rgb(0x503406)))
                .text_color(white())
                .var("ink-muted", Hsla::from(rgb(0xe3cead)))
        })
}

fn rose_look() -> Look {
    Look::new()
        .var("rose", Hsla::from(rgb(0xf6339a)))
        .bg(mix(Hsla::from(rgb(0xf6339a)), white(), 0.46))
        .text_color(Hsla::from(rgb(0x270b18)))
        .var("ink-muted", Hsla::from(rgb(0x571e38)))
        .dark(|look| {
            look.bg(mix(Hsla::from(rgb(0xf6339a)), black(), 0.4))
                .text_color(white())
                .var("ink-muted", Hsla::from(rgb(0xedc4d3)))
        })
}

fn tint_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .var("ink-muted", theme().muted_foreground)
}

impl Ink {
    pub fn look(self) -> Look {
        match self {
            Self::Indigo => indigo_look(),
            Self::Amber => amber_look(),
            Self::Rose => rose_look(),
            Self::Night => night_look(),
            Self::Tint => tint_look(),
        }
    }
}

pub fn sheet_look() -> Look {
    Look::new()
        .bg(theme().card)
        .text_color(theme().card_foreground)
        .ring(theme().hairline, black().opacity(0.075))
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0)),
            BoxShadow::new(px(0.0), px(12.0), black().opacity(0.14))
                .blur_radius(px(28.0))
                .spread_radius(px(-18.0)),
        ])
        .dark(|look| {
            look.ring_color(white().opacity(0.07))
                .shadow_css(&[BoxShadow::new(px(0.0), px(12.0), black().opacity(0.5))
                    .blur_radius(px(28.0))
                    .spread_radius(px(-18.0))])
        })
}
