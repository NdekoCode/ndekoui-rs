use std::ops::Range;

use gpui::{Div, Pixels};
use ndekoui_gpui::icons::{CompassIcon, FeatherIcon, Icon, ImageIcon, MoonIcon, SunIcon};
use ndekoui_gpui::motion::{InViewOptions, Reveal, Target, use_reveal};
use ndekoui_gpui::prelude::*;

use crate::components::core::in_view::{InView, InViewState};

const STAGGER: f64 = 0.09;

/// From here the shots stand in three columns.
const WIDE: Pixels = px(640.0);

#[derive(Clone)]
struct Tone {
    tile: fn() -> Look,
    gem: fn() -> Look,
}

const TONES: [Tone; 5] = [
    Tone {
        tile: || Look::new().bg(theme().primary.opacity(0.1)),
        gem: || Look::new().var("gem", theme().primary),
    },
    Tone {
        tile: || Look::new().bg(theme().success.opacity(0.1)),
        gem: || Look::new().var("gem", theme().success),
    },
    Tone {
        tile: || Look::new().bg(theme().warning.opacity(0.1)),
        gem: || Look::new().var("gem", theme().warning),
    },
    Tone {
        tile: || Look::new().bg(theme().info.opacity(0.1)),
        gem: || Look::new().var("gem", theme().info),
    },
    Tone {
        tile: || Look::new().bg(theme().foreground.opacity(0.04)),
        gem: || Look::new().var("gem", theme().muted_foreground),
    },
];

struct Shot {
    label: &'static str,
    icon: Icon,
    ratio: fn() -> Look,
}

const SHOTS: [Shot; 10] = [
    Shot {
        label: "Shoreline",
        icon: SunIcon,
        ratio: || Look::new().aspect_ratio(3.0 / 4.0),
    },
    Shot {
        label: "Ceramics",
        icon: ImageIcon,
        ratio: || Look::new().aspect_square(),
    },
    Shot {
        label: "Night ferry",
        icon: MoonIcon,
        ratio: || Look::new().aspect_ratio(4.0 / 5.0),
    },
    Shot {
        label: "Orchard",
        icon: FeatherIcon,
        ratio: || Look::new().aspect_ratio(3.0 / 2.0),
    },
    Shot {
        label: "Old map",
        icon: CompassIcon,
        ratio: || Look::new().aspect_ratio(3.0 / 4.0),
    },
    Shot {
        label: "Studio wall",
        icon: ImageIcon,
        ratio: || Look::new().aspect_ratio(3.0 / 2.0),
    },
    Shot {
        label: "Market day",
        icon: SunIcon,
        ratio: || Look::new().aspect_square(),
    },
    Shot {
        label: "Window light",
        icon: MoonIcon,
        ratio: || Look::new().aspect_ratio(4.0 / 5.0),
    },
    Shot {
        label: "Paper cuts",
        icon: FeatherIcon,
        ratio: || Look::new().aspect_ratio(3.0 / 4.0),
    },
    Shot {
        label: "Harbour",
        icon: CompassIcon,
        ratio: || Look::new().aspect_square(),
    },
];

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const LIT: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const BLURRED: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.8),
    blur: Some(10.0),
    ..Target::NONE
};

const SHARP: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

fn tile_reveal_of(delay: f64, should_reduce_motion: bool) -> Reveal {
    if should_reduce_motion {
        return Reveal {
            hidden: FADED,
            visible: LIT,
            transition: None,
            delay,
            skips_movement: true,
        };
    }
    Reveal {
        hidden: BLURRED,
        visible: SHARP,
        transition: None,
        delay,
        skips_movement: false,
    }
}

struct ShotTile {
    key: Key,
    index: usize,
}

component!(ShotTile);

impl ShotTile {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for ShotTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { index, .. } = self;

        let shot = &SHOTS[index];
        let state = use_context::<InViewState>(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let delay = index as f64 * STAGGER;
        let reveal = tile_reveal_of(delay, should_reduce_motion());
        let style = use_reveal(window, cx, &reveal, state.is_visible());
        let tone_index = index % TONES.len();
        let tone = &TONES[tone_index];
        let tile_look = cn([
            Look::new()
                .flex()
                .w_full()
                .flex_col()
                .justify_between()
                .rounded(theme().radius_lg)
                .p_3(),
            (shot.ratio)(),
            (tone.tile)(),
        ]);
        let gem_look = cn([
            Look::new()
                .using(|look, vars| look.gem_plate(vars.color_or("gem", vars.current())))
                .size_8()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .rounded(theme().radius_md),
            (tone.gem)(),
        ]);

        div().look(cn([style, Look::new().mb_4()])).child(
            div()
                .look(tile_look)
                .child(
                    div().look(gem_look).child(
                        (shot.icon)
                            .draw()
                            .look(Look::new().size_4())
                            .into_any_element(),
                    ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().foreground)
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(shot.label),
                ),
        )
    }
}

/// The shots of each column, so that the columns end near the same line.
fn columns_of(is_wide: bool) -> &'static [Range<usize>] {
    if is_wide {
        return &[0..3, 3..7, 7..10];
    }
    &[0..5, 5..10]
}

fn shot_column(places: Range<usize>) -> Div {
    let tiles = places.map(|index| ShotTile::new().key(index).index(index));
    div().flex().flex_1().flex_col().children(tiles)
}

pub struct InViewImagesGrid {
    key: Key,
}

component!(InViewImagesGrid);
ndekoui_gpui::default_new!(InViewImagesGrid);

#[allow(dead_code)]
impl InViewImagesGrid {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for InViewImagesGrid {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let view_options = InViewOptions {
            once: true,
            margin: Some("0px 0px -250px 0px"),
            ..InViewOptions::default()
        };
        let is_wide = window.viewport_size().width >= WIDE;
        let columns = columns_of(is_wide).iter().cloned().map(shot_column);

        div()
            .look(Look::new().h_full().w_full().overflow_y_scroll())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mb_20()
                            .py_12()
                            .text_center()
                            .text_size(px(13.0)),
                    )
                    .child("Scroll down"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h(px(1200.0))
                            .items_end()
                            .justify_center()
                            .pb_12(),
                    )
                    .child(
                        InView::new().view_options(view_options).child(
                            div()
                                .look(Look::new().flex().w_full().gap_4().px_8())
                                .children(columns),
                        ),
                    ),
            )
    }
}
