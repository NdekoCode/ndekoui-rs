use ndekoui_gpui::icons::{CheckIcon, InfoIcon, LoaderIcon, TriangleAlertIcon, XIcon};
use ndekoui_gpui::paint::RadialGradient;
use ndekoui_gpui::prelude::*;

/// From the light at the top of the disc to its farthest corner, in shares of the disc.
const LIGHT_REACH: f32 = 0.96;

#[allow(dead_code, reason = "an app uses only some of the tones")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusOrbTone {
    Success,
    Error,
    Warning,
    Info,
    Loading,
    Neutral,
    Brand,
}

impl StatusOrbTone {
    pub fn color(self) -> Hsla {
        let theme = theme();
        match self {
            Self::Success => theme.success,
            Self::Error => theme.destructive,
            Self::Warning => theme.warning,
            Self::Info => theme.info,
            Self::Loading | Self::Brand => theme.primary,
            Self::Neutral => theme.muted_foreground,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
            Self::Loading => "loading",
            Self::Neutral => "neutral",
            Self::Brand => "brand",
        }
    }
}

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatusOrbSize {
    #[default]
    Md,
    Sm,
}

fn halo(width: f32, color: Hsla) -> BoxShadow {
    BoxShadow::new(px(0.0), px(0.0), color).spread_radius(px(width))
}

fn resting_shadows(color: Hsla) -> [BoxShadow; 2] {
    let contact = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08));
    let glow = BoxShadow::new(px(0.0), px(3.0), color.opacity(0.45));
    [
        contact.blur_radius(px(2.0)),
        glow.blur_radius(px(8.0)).spread_radius(px(-2.0)),
    ]
}

impl StatusOrbSize {
    pub fn bezel_look(self, color: Hsla) -> Look {
        let theme = theme();
        let line = halo(f32::from(theme.hairline), theme.border);
        let [contact, glow] = resting_shadows(color);
        match self {
            Self::Md => Look::new().size_8().p(px(3.0)).shadow_css(&[
                line,
                halo(4.0, color.opacity(0.1)),
                halo(8.0, color.opacity(0.05)),
                contact,
                glow,
            ]),
            Self::Sm => Look::new()
                .size_6()
                .p(px(2.0))
                .shadow_css(&[line, contact, glow]),
        }
    }

    pub fn glyph_look(self) -> Look {
        match self {
            Self::Md => Look::new().svg_look(|look| look.size_3p5()),
            Self::Sm => Look::new().svg_look(|look| look.size_3()),
        }
    }
}

fn bezel() -> Look {
    let theme = theme();
    Look::new()
        .flex()
        .flex_shrink_0()
        .rounded_full()
        .bg(theme.popover)
        .dark(move |look| look.bg(theme.foreground.opacity(0.06)))
}

fn disc(color: Hsla) -> Look {
    let stops = [
        (mix(color, white(), 0.62), 0.0),
        (color, 0.58),
        (mix(color, black(), 0.82), 1.0),
    ];
    let light = RadialGradient::new(stops)
        .at(0.5, 0.18)
        .radius(LIGHT_REACH, LIGHT_REACH);
    let top = BoxShadow::new(px(0.0), px(1.0), white().opacity(0.35));
    let bottom = BoxShadow::new(px(0.0), px(-1.0), black().opacity(0.12));
    Look::new()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_color(mix(color, white(), 0.12))
        .radial(light)
        .shadow_css(&[top.inset(), bottom.blur_radius(px(1.0)).inset()])
        .animate(Animation::OrbArrive)
}

fn default_glyph_of(tone: StatusOrbTone) -> AnyElement {
    let icon = match tone {
        StatusOrbTone::Success => CheckIcon::new().stroke_width(2.5),
        StatusOrbTone::Error => XIcon::new().stroke_width(2.5),
        StatusOrbTone::Warning => TriangleAlertIcon::new().stroke_width(2.25),
        StatusOrbTone::Loading => {
            let spin = Look::new().animate(Animation::Spin);
            LoaderIcon::new().stroke_width(2.25).look(spin)
        }
        StatusOrbTone::Info | StatusOrbTone::Neutral | StatusOrbTone::Brand => {
            InfoIcon::new().stroke_width(2.25)
        }
    };
    icon.into_any_element()
}

pub struct StatusOrb {
    key: Key,
    tone: StatusOrbTone,
    glyph: Option<AnyElement>,
    size: StatusOrbSize,
    look: Look,
}

component!(StatusOrb);
ndekoui_gpui::default_new!(StatusOrb);

impl StatusOrb {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            tone: StatusOrbTone::Neutral,
            glyph: None,
            size: StatusOrbSize::default(),
            look: Look::new(),
        }
    }

    pub fn tone(mut self, tone: StatusOrbTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn glyph(mut self, glyph: impl IntoElement) -> Self {
        self.glyph = Some(glyph.into_any_element());
        self
    }

    pub fn size(mut self, size: StatusOrbSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for StatusOrb {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let tone = self.tone;
        let color = tone.color();
        let look = cn([bezel(), self.size.bezel_look(color), self.look]);
        let disc_look = cn([disc(color), self.size.glyph_look()]);
        let glyph = self.glyph.unwrap_or_else(|| default_glyph_of(tone));
        let disc = div().id(tone.name()).look(disc_look).child(glyph);
        div().id("status-orb").look(look).child(disc)
    }
}
