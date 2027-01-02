use ndekoui_gpui::character_limit::js_length;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::hooks::use_character_limit::{CharacterLimitOptions, use_character_limit};
use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

const MAX_LENGTH: usize = 180;

const NEAR_LIMIT: usize = 20;

const DIGIT_SHIFT_PX: f64 = 8.0;

const DIGIT_TRANSITION: Transition = Transition::tween(0.18, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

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
    transition: DIGIT_TRANSITION,
    delay: 0.0,
    exit_transition: DIGIT_TRANSITION,
    exit_delay: 0.0,
};

fn counter_look() -> Look {
    Look::new()
        .text_right()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn digit_variants_of(direction: f64) -> PresenceMotion {
    let offset = direction * DIGIT_SHIFT_PX;
    let enter = Target {
        opacity: Some(0.0),
        y: Some(offset),
        ..Target::NONE
    };
    let visible = Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    };
    let exit = Target {
        opacity: Some(0.0),
        y: Some(-offset),
        ..Target::NONE
    };
    PresenceMotion {
        initial: enter,
        animate: visible,
        exit,
        transition: DIGIT_TRANSITION,
        delay: 0.0,
        exit_transition: DIGIT_TRANSITION,
        exit_delay: 0.0,
    }
}

fn digit_variants_for(should_reduce_motion: bool, direction: f64) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    digit_variants_of(direction)
}

fn direction_of(previous: usize, next: usize) -> f64 {
    if next < previous {
        return -1.0;
    }
    1.0
}

fn counter_tone_of(remaining: usize) -> Look {
    if remaining == 0 {
        return Look::new().text_color(theme().destructive_ink);
    }
    if remaining <= NEAR_LIMIT {
        return Look::new().text_color(theme().warning_foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn remaining_label_of(remaining: usize) -> String {
    if remaining == 0 {
        return "No characters left".to_string();
    }
    if remaining == 1 {
        return "1 character left".to_string();
    }
    format!("{remaining} characters left")
}

fn remaining_figure_of(remaining: usize) -> String {
    if remaining == 0 {
        return "No".to_string();
    }
    remaining.to_string()
}

fn remaining_words_of(remaining: usize) -> &'static str {
    if remaining == 1 {
        return "character left";
    }
    "characters left"
}

pub struct Textarea16 {
    key: Key,
}

component!(Textarea16);
ndekoui_gpui::default_new!(Textarea16);

#[allow(dead_code)]
impl Textarea16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Textarea16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let direction = use_signal(window, cx, || -1.0);
        let limit = use_character_limit(
            window,
            cx,
            CharacterLimitOptions {
                max_length: MAX_LENGTH,
                ..Default::default()
            },
        );
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let digit_motion = digit_variants_for(should_reduce_motion(), direction());
        let character_count = (limit.character_count)();
        let remaining = MAX_LENGTH.saturating_sub(character_count);
        let swap = use_swap(window, cx, &remaining, |remaining: &usize| *remaining);
        let rows = swap.rows();
        let own_counter_look = cn([counter_look(), counter_tone_of(remaining)]);
        let change_bio = {
            let limit = limit.clone();
            move |event: FormEvent| {
                let next_length = js_length(&event.value());
                let next_remaining = MAX_LENGTH.saturating_sub(next_length);
                let previous_count = *limit.character_count.peek();
                let previous = MAX_LENGTH.saturating_sub(previous_count);
                direction.set(direction_of(previous, next_remaining));
                limit.handle_change(&event);
            }
        };
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child("Bio"))
            .child(
                Textarea::new()
                    .id(id)
                    .value(limit.value.to_string())
                    .maxlength(MAX_LENGTH)
                    .on_input(change_bio)
                    .placeholder("A few words about you"),
            )
            .child(
                div()
                    .look(own_counter_look)
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child(remaining_label_of(remaining)),
                    )
                    .child(
                        html::inline()
                            .look(Look::new().justify_end())
                            .data("aria-hidden", true)
                            .child(div().look(Look::new().relative().flex()).children(
                                rows.into_iter().map(|row| {
                                    FigureSlide::new(row.presence, digit_motion)
                                        .key(row.key)
                                        .remaining(row.item)
                                }),
                            ))
                            .child(format!(" {}", remaining_words_of(remaining))),
                    ),
            )
    }
}

struct FigureSlide {
    key: Key,
    remaining: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(FigureSlide);

impl FigureSlide {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            remaining: 0,
            presence,
            motion,
        }
    }

    pub fn remaining(mut self, remaining: usize) -> Self {
        self.remaining = remaining;
        self
    }
}

impl RenderOnce for FigureSlide {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            remaining,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(remaining_figure_of(remaining))
            .carried(presence)
    }
}
