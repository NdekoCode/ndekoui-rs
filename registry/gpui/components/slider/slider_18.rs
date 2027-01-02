use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::paint;
use ndekoui_gpui::paint::Shape;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::slider::{
    Slider as SliderPrimitive, SliderControl, SliderIndicator, SliderThumb, SliderTrack,
};

use crate::components::ui::label::Label;
use crate::components::ui::slider::SliderThumbValue;

const RATINGS: [&str; 5] = ["Awful", "Poor", "Okay", "Good", "Amazing"];

const RATING_COUNT: f64 = 5.0;

const INITIAL_RATING: usize = 3;

fn control_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .w_full()
        .items_center()
        .py_2()
        .select_none()
        .when_data("disabled", |look| look.opacity(0.5))
}

fn track_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.1))
        .relative()
        .h_1()
        .w_full()
        .flex_grow_1()
        .rounded_full()
}

fn thumb_look() -> Look {
    Look::new()
        .group("thumb")
        .block()
        .size_4()
        .flex_shrink_0()
        .rounded_full()
        .bg(white())
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.18)).blur_radius(px(3.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.15))
        .transition(Moves::MOVE | Moves::SHADOW, 150, Curve::OutStrong)
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
        .when_data("dragging", |look| look.scale(1.1))
}

fn bubble_look() -> Look {
    Look::new()
        .mb_2p5()
        .rounded(theme().radius_lg)
        .bg(transparent_black())
        .px_2()
        .py_1()
        .text_color(theme().popover_foreground)
        .var("bubble-top", theme().popover)
        .var("bubble-bottom", mix(theme().popover, theme().primary, 0.91))
        .gradient(
            180.0,
            &[
                (theme().popover, 0.0),
                (mix(theme().popover, theme().primary, 0.91), 1.0),
            ],
        )
        .ring(theme().hairline, theme().border)
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(4.0), black().opacity(0.06))
                .blur_radius(px(6.0))
                .spread_radius(px(-1.0)),
            BoxShadow::new(px(0.0), px(2.0), black().opacity(0.06))
                .blur_radius(px(4.0))
                .spread_radius(px(-2.0)),
        ])
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const FACE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const DOT_EYES: &str = "M9 10.5h.01M15 10.5h.01";

fn face_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    FACE_VARIANTS
}

fn rating_label_of(rating: usize) -> &'static str {
    let index = rating.saturating_sub(1);
    let label = RATINGS.get(index);
    label.copied().unwrap_or_default()
}

fn rating_text_of((_formatted_value, rating, _index): (String, f64, usize)) -> String {
    let whole_rating = rating as usize;
    rating_label_of(whole_rating).to_string()
}

fn first_rating_of(values: &[f64]) -> usize {
    let first = values.first();
    let value = first.copied().unwrap_or_default();
    value as usize
}

#[allow(dead_code)]
fn stroke_of(d: &str) -> Shape {
    paint::path(d)
        .attribute("fill", "none")
        .attribute("stroke-linecap", "round")
        .attribute("stroke-linejoin", "round")
}

fn eyes() -> Shape {
    stroke_of(DOT_EYES).look(Look::new().stroke_width(px(2.25)))
}

fn face_features_of(rating: usize) -> Vec<Shape> {
    match rating {
        1 => vec![
            stroke_of("M7.75 7.75 10 8.75M16.25 7.75 14 8.75"),
            eyes(),
            stroke_of("M8.75 16.75c.8-1 1.9-1.5 3.25-1.5s2.45.5 3.25 1.5"),
        ],
        2 => vec![eyes(), stroke_of("M9 16.25c.75-.65 1.75-1 3-1s2.25.35 3 1")],
        3 => vec![eyes(), stroke_of("M9 15.5h6")],
        4 => vec![
            eyes(),
            stroke_of("M9 14.5c.75.85 1.75 1.25 3 1.25s2.25-.4 3-1.25"),
        ],
        5 => vec![
            stroke_of("M8 10.25c.5-.9 1.75-.9 2.25 0M13.75 10.25c.5-.9 1.75-.9 2.25 0"),
            stroke_of("M8.25 13.5h7.5c-.4 2-1.9 3.25-3.75 3.25s-3.35-1.25-3.75-3.25Z"),
        ],
        _ => Vec::new(),
    }
}

struct RatingFace {
    key: Key,
    rating: usize,
}

component!(RatingFace);

#[allow(dead_code)]
impl RatingFace {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            rating: 0,
        }
    }

    pub fn rating(mut self, rating: usize) -> Self {
        self.rating = rating;
        self
    }
}

impl RenderOnce for RatingFace {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        paint::vector(24.0, 24.0)
            .look(cn([
                Look::new().stroke_width(px(1.75)),
                Look::new().using(|look, vars| look.stroke(vars.current())),
                Look::new().size_6(),
            ]))
            .shape(paint::circle(12.0, 12.0, 9.25).attribute("fill", "none"))
            .shapes(face_features_of(self.rating))
    }
}

struct SwappingFace {
    key: Key,
    rating: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwappingFace);

impl SwappingFace {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            rating: 0,
            presence,
            motion,
        }
    }

    pub fn rating(mut self, rating: usize) -> Self {
        self.rating = rating;
        self
    }
}

impl RenderOnce for SwappingFace {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            rating,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(RatingFace::new().rating(rating))
            .carried(presence)
    }
}

pub struct Slider18 {
    key: Key,
}

component!(Slider18);
ndekoui_gpui::default_new!(Slider18);

#[allow(dead_code)]
impl Slider18 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider18 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rating = use_signal(window, cx, || INITIAL_RATING);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let face_variants = face_variants_of(should_reduce_motion());
        let current = rating();
        let slider_value = vec![current as f64];
        let rating_label = rating_label_of(current);
        let change_rating = move |values: Vec<f64>| {
            let next_rating = first_rating_of(&values);
            rating.set(next_rating);
        };
        let swap = use_swap(window, cx, &current, |rating: &usize| *rating);
        let swap_rows = swap.rows();
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(Label::new().child("Rate your experience"))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        SliderPrimitive::new()
                            .look(Look::new().w_full())
                            .value(slider_value)
                            .on_value_change(change_rating)
                            .min(1.0)
                            .max(RATING_COUNT)
                            .child(
                                SliderControl::new().look(control_look()).child(
                                    SliderTrack::new()
                                        .look(track_look())
                                        .child(
                                            SliderIndicator::new().look(
                                                Look::new().bg(theme().primary).rounded_full(),
                                            ),
                                        )
                                        .child(
                                            SliderThumb::new()
                                                .look(thumb_look())
                                                .aria_label("Rate your experience")
                                                .value_text(Callback::new(rating_text_of))
                                                .child(
                                                    SliderThumbValue::new()
                                                        .look(bubble_look())
                                                        .child(rating_label),
                                                ),
                                        ),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().relative().flex().flex_shrink_0())
                            .children(swap_rows.into_iter().map(|row| {
                                SwappingFace::new(row.presence, face_variants)
                                    .key(row.key)
                                    .rating(row.item)
                            })),
                    ),
            )
    }
}
