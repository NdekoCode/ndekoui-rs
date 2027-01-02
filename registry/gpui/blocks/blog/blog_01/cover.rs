use ndekoui_gpui::icons::{BoxIcon, BrushIcon, CodeIcon, MapPinIcon, UsersIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::hatch::hatch_of;
use crate::components::lib::seeded::{hash_of, picked_from};

use super::data::{TopicId, topic_of};

#[derive(Clone)]
struct Placement {
    gem: fn() -> Look,
    near: fn() -> Look,
    far: fn() -> Look,
}

const PLACEMENTS: &[Placement] = &[
    Placement {
        gem: || Look::new().left(relative(0.24)).top(relative(0.52)),
        near: || Look::new().left_2_5().top(relative(0.3)),
        far: || Look::new().left(relative(0.54)).top(relative(0.66)),
    },
    Placement {
        gem: || Look::new().left_1_2().top(relative(0.46)),
        near: || Look::new().left(relative(0.3)).top(relative(0.66)),
        far: || Look::new().left(relative(0.7)).top(relative(0.28)),
    },
    Placement {
        gem: || Look::new().left(relative(0.72)).top(relative(0.52)),
        near: || Look::new().left(relative(0.54)).top(relative(0.28)),
        far: || Look::new().left(relative(0.38)).top(relative(0.66)),
    },
];

fn plate_look() -> Look {
    Look::new()
        .absolute()
        .translate(relative(-0.5), relative(-0.5))
}

fn ghost_look() -> Look {
    Look::new().using(|look, vars| {
        look.bg(vars.color("topic").opacity(0.1))
            .shadow_css(&[
                BoxShadow::new(px(0.0), px(0.0), vars.color("topic").opacity(0.3))
                    .spread_radius(px(1.0))
                    .inset(),
            ])
    })
}

fn gem_look() -> Look {
    Look::new()
        .using(|look, vars| look.gem_plate(vars.color_or("gem", vars.current())))
        .flex()
        .items_center()
        .justify_center()
}

fn frame_look() -> Look {
    Look::new().relative().w_full().overflow_hidden()
}

const HATCH_PERCENT: f64 = 14.0;

#[derive(Clone)]
struct SizeClass {
    frame: fn() -> Look,
    gem: fn() -> Look,
    ghost: fn() -> Look,
}

const CARD_SIZE: SizeClass = SizeClass {
    frame: || {
        Look::new()
            .aspect_ratio(16.0 / 9.0)
            .rounded(theme().radius_lg)
    },
    gem: || {
        Look::new()
            .size_12()
            .rounded(px(14.0))
            .svg_look(|look| look.size_6())
    },
    ghost: || Look::new().size_9().rounded(px(11.0)),
};

const FEATURED_SIZE: SizeClass = SizeClass {
    frame: || {
        Look::new()
            .aspect_ratio(16.0 / 9.0)
            .rounded(theme().radius_xl)
            .at_container(px(768.0), |look| look.h_full())
    },
    gem: || {
        Look::new()
            .size_16()
            .rounded(px(18.0))
            .svg_look(|look| look.size_8())
    },
    ghost: || Look::new().size_12().rounded(px(14.0)),
};

#[derive(Clone, Copy, Default, PartialEq)]
pub enum CoverSize {
    #[default]
    Card,
    Featured,
}

const fn size_class_of(size: CoverSize) -> SizeClass {
    match size {
        CoverSize::Card => CARD_SIZE,
        CoverSize::Featured => FEATURED_SIZE,
    }
}

fn glyph_of(topic: TopicId) -> AnyElement {
    match topic {
        TopicId::Engineering => CodeIcon::new().into_any_element(),
        TopicId::Product => BoxIcon::new().into_any_element(),
        TopicId::Design => BrushIcon::new().into_any_element(),
        TopicId::Field => MapPinIcon::new().into_any_element(),
        TopicId::Company => UsersIcon::new().into_any_element(),
    }
}

pub struct Cover {
    key: Key,
    topic: TopicId,
    seed: &'static str,
    size: CoverSize,
}

component!(Cover);

#[allow(dead_code)]
impl Cover {
    #[track_caller]
    pub fn new(topic: TopicId) -> Self {
        Self {
            key: Key::here(),
            topic,
            seed: "",
            size: Default::default(),
        }
    }

    pub fn seed(mut self, seed: &'static str) -> Self {
        self.seed = seed;
        self
    }

    pub fn size(mut self, size: CoverSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for Cover {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            topic, seed, size, ..
        } = self;

        let series = topic_of(topic).series;
        let color = series_color_of(series);
        let hash = hash_of(seed);
        let picked = picked_from(PLACEMENTS, hash, 0);
        let placement = picked.unwrap_or(&PLACEMENTS[0]);
        let size_class = size_class_of(size);
        let cover_style = Look::new()
            .var("topic", color)
            .bg(mix(color, theme().card, 0.09));
        let hatch_style = Look::new().hatch(hatch_of(color, HATCH_PERCENT)).mask_fade(
            Edge::Left,
            relative(0.25),
            relative(1.0),
        );
        let gem_style = Look::new().var("gem", color);
        let own_frame_look = cn([frame_look(), (size_class.frame)()]);
        let far_look = cn([
            plate_look(),
            ghost_look(),
            (size_class.ghost)(),
            (placement.far)(),
        ]);
        let near_look = cn([
            plate_look(),
            ghost_look(),
            (size_class.ghost)(),
            (placement.near)(),
        ]);
        let own_gem_look = cn([
            plate_look(),
            gem_look(),
            (size_class.gem)(),
            (placement.gem)(),
        ]);
        div()
            .look(cn([cover_style, own_frame_look]))
            .data("aria-hidden", true)
            .child(div().look(cn([hatch_style, Look::new().absolute().inset_0()])))
            .child(div().look(far_look))
            .child(div().look(near_look))
            .child(
                div()
                    .look(cn([gem_style, own_gem_look]))
                    .child(glyph_of(topic)),
            )
    }
}
