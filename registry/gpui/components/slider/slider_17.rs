use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

const RATINGS: [&str; 5] = ["Awful", "Poor", "Okay", "Good", "Amazing"];
const INITIAL_RATING: f64 = 3.0;
const MAX_RATING: f64 = RATINGS.len() as f64;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LABEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const LABEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: LABEL_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: LABEL_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn face_look() -> Look {
    Look::new().size_6().flex_shrink_0()
}

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

fn first_value_of(values: &[f64]) -> f64 {
    let first = values.first();
    first.copied().unwrap_or_default()
}

fn rating_label_of(rating: f64) -> &'static str {
    let position = rating - 1.0;
    let index = position as usize;
    let label = RATINGS.get(index);
    label.copied().unwrap_or_default()
}

struct AwfulFace {
    key: Key,
    look: Look,
}

component!(AwfulFace);

impl AwfulFace {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for AwfulFace {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { look, .. } = self;

        let look = cn([face_look(), look]);
        paint::vector(24.0, 24.0)
            .look(cn([
                Look::new().stroke_width(px(1.75)),
                Look::new().using(|look, vars| look.stroke(vars.current())),
                look,
            ]))
            .data("aria-hidden", true)
            .shape(
                paint::circle(12.0, 12.0, 9.25)
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-linejoin", "round"),
            )
            .shape(
                paint::path("M7.75 8.5 10 9.5M16.25 8.5 14 9.5")
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-linejoin", "round"),
            )
            .shape(
                paint::path("M9 11.5h.01M15 11.5h.01")
                    .look(Look::new().stroke_width(px(2.25)))
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-linejoin", "round"),
            )
            .shape(
                paint::path("M8.75 16.75c.8-1 1.9-1.5 3.25-1.5s2.45.5 3.25 1.5")
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-linejoin", "round"),
            )
    }
}

struct AmazingFace {
    key: Key,
    look: Look,
}

component!(AmazingFace);

impl AmazingFace {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for AmazingFace {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { look, .. } = self;

        let look = cn([face_look(), look]);
        paint::vector(24.0, 24.0)
            .look(cn([
                Look::new().stroke_width(px(1.75)),
                Look::new().using(|look, vars| look.stroke(vars.current())),
                look,
            ]))
            .data("aria-hidden", true)
            .shape(
                paint::circle(12.0, 12.0, 9.25)
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-linejoin", "round"),
            )
            .shape(
                paint::path("M8 10.25c.5-.9 1.75-.9 2.25 0M13.75 10.25c.5-.9 1.75-.9 2.25 0")
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-linejoin", "round"),
            )
            .shape(
                paint::path("M8.25 13.5h7.5c-.4 2-1.9 3.25-3.75 3.25s-3.35-1.25-3.75-3.25Z")
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-linejoin", "round"),
            )
    }
}

pub struct Slider17 {
    key: Key,
}

component!(Slider17);
ndekoui_gpui::default_new!(Slider17);

#[allow(dead_code)]
impl Slider17 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider17 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rating = use_signal(window, cx, || INITIAL_RATING);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let label_motion = label_variants_of(should_reduce_motion());
        let current = rating();
        let rating_label = rating_label_of(current);
        let labels = use_swap(window, cx, &rating_label, |label: &&'static str| *label);
        let label_rows = labels.rows();
        let slider_value = vec![current];
        let thumb_labels = vec!["Rate your experience".to_string()];
        let change_rating = move |values: Vec<f64>| {
            let next_rating = first_value_of(&values);
            rating.set(next_rating);
        };
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_2())
                    .child(Label::new().child("Rate your experience"))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .relative()
                                    .flex()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .children(label_rows.into_iter().map(|row| {
                                LabelRow::new(row.presence, label_motion)
                                    .key(row.key)
                                    .label(row.item)
                            })),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(AwfulFace::new().look(Look::new().text_color(theme().muted_foreground)))
                    .child(
                        Slider::new()
                            .value(slider_value)
                            .on_value_change(change_rating)
                            .min(1.0)
                            .max(MAX_RATING)
                            .thumb_labels(thumb_labels),
                    )
                    .child(
                        AmazingFace::new().look(Look::new().text_color(theme().muted_foreground)),
                    ),
            )
    }
}

struct LabelRow {
    key: Key,
    label: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(LabelRow);

impl LabelRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            label: "",
            presence,
            motion,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for LabelRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(label)
            .carried(presence)
    }
}
