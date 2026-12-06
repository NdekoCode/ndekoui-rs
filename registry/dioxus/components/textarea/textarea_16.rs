use dioxus::prelude::*;
use ndekoui_dioxus::character_limit::js_length;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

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

const COUNTER: &str = "text-end text-xs tabular-nums transition-colors duration-150";

/// The new figure comes in from the side the count moved towards, and the
/// old one leaves on the other, as motion's `custom` looks.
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

fn counter_tone_of(remaining: usize) -> &'static str {
    if remaining == 0 {
        return "text-destructive-ink";
    }
    if remaining <= NEAR_LIMIT {
        return "text-warning-foreground";
    }
    "text-muted-foreground"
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

/// A bio field that counts down the characters left; the count turns amber
/// near the limit and red at it.
#[component]
pub fn Textarea16() -> Element {
    let id = use_id();
    let counter_id = format!("{id}-counter");
    let mut direction = use_signal(|| -1.0);
    let limit = use_character_limit(CharacterLimitOptions {
        max_length: MAX_LENGTH,
        ..Default::default()
    });
    let should_reduce_motion = use_prefers_reduced_motion();
    let digit_motion = digit_variants_for(should_reduce_motion(), direction());
    let character_count = (limit.character_count)();
    let remaining = MAX_LENGTH.saturating_sub(character_count);
    let swap = use_swap(&remaining, |remaining: &usize| *remaining);
    let rows = swap.rows();
    let counter_class = cn(&[COUNTER, counter_tone_of(remaining)]);
    let change_bio = move |event: FormEvent| {
        let next_length = js_length(&event.value());
        let next_remaining = MAX_LENGTH.saturating_sub(next_length);
        let previous_count = *limit.character_count.peek();
        let previous = MAX_LENGTH.saturating_sub(previous_count);
        direction.set(direction_of(previous, next_remaining));
        limit.handle_change(&event);
    };
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-2",
            Label { r#for: "{id}", "Bio" }
            Textarea {
                id: "{id}",
                value: "{limit.value}",
                maxlength: MAX_LENGTH,
                oninput: change_bio,
                placeholder: "A few words about you",
                aria_describedby: "{counter_id}",
            }
            p { id: "{counter_id}", class: counter_class,
                span { class: "sr-only", "{remaining_label_of(remaining)}" }
                span { aria_hidden: "true",
                    span { class: "relative inline-flex",
                        for row in rows {
                            FigureSlide {
                                key: "{row.key}",
                                remaining: row.item,
                                presence: row.presence,
                                motion: digit_motion,
                            }
                        }
                    }
                    " {remaining_words_of(remaining)}"
                }
            }
        }
    }
}

/// One figure of the count, entering and leaving its place.
#[component]
fn FigureSlide(remaining: usize, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "inline-flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{remaining_figure_of(remaining)}"
        }
    }
}
