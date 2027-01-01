use gpui::Role;
use ndekoui_gpui::icons::ink;
use ndekoui_gpui::paint::oklch;
use ndekoui_gpui::prelude::*;

use crate::components::lib::seeded::{hash_of, picked_from};

const GLYPHS: [&str; 8] = [
    "M10 21 16 9l6 12M12.4 17h7.2",
    "M9 13h14M9 19h14M16 9v14",
    "M10 10h12v12H10zM16 10v12",
    "M16 8a8 8 0 1 0 8 8M16 12v4h8",
    "M9 21V11l7 6 7-6v10",
    "M16 8l8 8-8 8-8-8zM16 13v6",
    "M10 22c0-7 5-12 12-12M10 10c7 0 12 5 12 12",
    "M8 16h4l3-6 3 12 2-6h4",
];

const GLYPH_SHIFT: u32 = 9;

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TokenMarkSize {
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
}

impl TokenMarkSize {
    pub fn look(self) -> Look {
        match self {
            Self::Xs => Look::new().size_4(),
            Self::Sm => Look::new().size_6(),
            Self::Md => Look::new().size_8(),
            Self::Lg => Look::new().size_11(),
        }
    }

    pub fn badge_look(self) -> Look {
        match self {
            Self::Xs => Look::new().size_2(),
            Self::Sm => Look::new().size_3(),
            Self::Md => Look::new().size_3p5(),
            Self::Lg => Look::new().size_5(),
        }
    }
}

fn fill_of(seed: &str) -> Hsla {
    let hash = hash_of(seed);
    let hue = hash % 360;
    oklch(0.56, 0.14, hue as f32)
}

fn glyph_of(seed: &str) -> &'static str {
    let hash = hash_of(seed);
    let glyph = picked_from(&GLYPHS, hash, GLYPH_SHIFT);
    glyph.copied().unwrap_or(GLYPHS[0])
}

fn token_mark() -> Look {
    Look::new().relative().flex().flex_shrink_0()
}

fn disc(seed: &str) -> Look {
    Look::new()
        .size_full()
        .rounded_full()
        .bg(fill_of(seed))
        .text_color(white())
}

fn badge() -> Look {
    Look::new()
        .absolute()
        .right(px(-4.0))
        .bottom(px(-4.0))
        .ring(px(2.0), theme().card)
}

fn disc_of(seed: &str, look: Look) -> Boxed {
    let glyph = glyph_of(seed);
    let drawing = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32" fill="none"><path d="{glyph}" stroke="currentColor" stroke-width="2.25" stroke-linecap="round" stroke-linejoin="round"/></svg>"#
    );
    div().look(cn([disc(seed), look])).child(ink(drawing))
}

pub struct TokenMark {
    key: Key,
    seed: SharedString,
    badge: Option<SharedString>,
    size: TokenMarkSize,
    title: Option<SharedString>,
    look: Look,
}

component!(TokenMark);
ndekoui_gpui::default_new!(TokenMark);

impl TokenMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            seed: SharedString::default(),
            badge: None,
            size: TokenMarkSize::default(),
            title: None,
            look: Look::new(),
        }
    }

    pub fn seed(mut self, seed: impl Into<SharedString>) -> Self {
        self.seed = seed.into();
        self
    }

    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    pub fn size(mut self, size: TokenMarkSize) -> Self {
        self.size = size;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for TokenMark {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let look = cn([token_mark(), self.size.look(), self.look]);
        let badge = self.badge.map(|seed| {
            let look = cn([badge(), self.size.badge_look()]);
            disc_of(&seed, look)
        });
        div()
            .id("token-mark")
            .look(look)
            .when_some(self.title, |mark, title| {
                mark.role(Role::Image).aria_label(title)
            })
            .child(disc_of(&self.seed, Look::new()))
            .children(badge)
    }
}
