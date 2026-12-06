use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const SEGMENTS: [usize; 4] = [0, 1, 2, 3];
const MAX_LEVEL: usize = SEGMENTS.len();
const MIN_LENGTH: usize = 12;
const SEGMENT_STAGGER_MS: usize = 40;
const LABEL_SHIFT_PX: f64 = 8.0;

/// A strength level: its name, the colour of the filled segments and the
/// colour of its name.
struct Level {
    label: &'static str,
    tone: &'static str,
    ink: &'static str,
}

const LEVELS: [Level; 5] = [
    Level {
        label: "Not set",
        tone: "bg-transparent",
        ink: "text-muted-foreground",
    },
    Level {
        label: "Weak",
        tone: "bg-destructive",
        ink: "text-destructive-ink",
    },
    Level {
        label: "Fair",
        tone: "bg-warning",
        ink: "text-warning-foreground",
    },
    Level {
        label: "Good",
        tone: "bg-success",
        ink: "text-success-foreground",
    },
    Level {
        label: "Strong",
        tone: "bg-success",
        ink: "text-success-foreground",
    },
];

const SEGMENT_FILL: &str = "h-full w-full origin-left rounded-full transition-[scale,background-color] duration-200 ease-(--ease-out-strong) rtl:origin-right";

const LABEL_TRANSITION: Transition = Transition::tween(0.18, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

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
    transition: LABEL_TRANSITION,
    delay: 0.0,
    exit_transition: LABEL_TRANSITION,
    exit_delay: 0.0,
};

/// The new name comes in from the side the strength moved towards, and the
/// old one leaves on the other, as motion's `custom` looks.
fn label_variants_of(direction: f64) -> PresenceMotion {
    let offset = direction * LABEL_SHIFT_PX;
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
        transition: LABEL_TRANSITION,
        delay: 0.0,
        exit_transition: LABEL_TRANSITION,
        exit_delay: 0.0,
    }
}

fn variants_of(should_reduce_motion: bool, direction: f64) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    label_variants_of(direction)
}

fn has_mixed_case(password: &str) -> bool {
    let has_lower = password
        .chars()
        .any(|character| character.is_ascii_lowercase());
    let has_upper = password
        .chars()
        .any(|character| character.is_ascii_uppercase());
    has_lower && has_upper
}

fn has_digit(password: &str) -> bool {
    password.chars().any(|character| character.is_ascii_digit())
}

fn has_symbol(password: &str) -> bool {
    password
        .chars()
        .any(|character| !character.is_ascii_alphanumeric())
}

/// The strength from 0 (empty) to 4: one point a check, at least 1 once
/// anything is typed. The length counts UTF-16 units, as JavaScript does.
fn level_of(password: &str) -> usize {
    if password.is_empty() {
        return 0;
    }
    let length = password.encode_utf16().count();
    let checks = [
        length >= MIN_LENGTH,
        has_mixed_case(password),
        has_digit(password),
        has_symbol(password),
    ];
    let passed = checks.iter().filter(|check| **check).count();
    passed.max(1)
}

fn direction_between(previous_level: usize, next_level: usize) -> f64 {
    if next_level < previous_level {
        return -1.0;
    }
    1.0
}

/// The segments fill from the start when the strength rises, and empty
/// from the end when it falls.
fn segment_delay_of(index: usize, direction: f64) -> String {
    if direction > 0.0 {
        let delay = index * SEGMENT_STAGGER_MS;
        return format!("transition-delay:{delay}ms");
    }
    let reversed_index = MAX_LEVEL - 1 - index;
    let delay = reversed_index * SEGMENT_STAGGER_MS;
    format!("transition-delay:{delay}ms")
}

fn segment_fill_of(index: usize, level: usize) -> &'static str {
    let is_filled = index < level;
    if is_filled {
        return "scale-x-100";
    }
    "scale-x-0"
}

fn segment_class_of(index: usize, level: usize) -> String {
    let fill = segment_fill_of(index, level);
    cn(&[SEGMENT_FILL, fill, LEVELS[level].tone])
}

/// Four segments fill in turn as the password gets stronger and the
/// strength label slides in the same direction.
#[component]
pub fn Input63() -> Element {
    let label_id = use_id();
    let mut password = use_signal(String::new);
    let mut direction = use_signal(|| 1.0);
    let should_reduce_motion = use_prefers_reduced_motion();
    let current_direction = direction();
    let label_variants = variants_of(should_reduce_motion(), current_direction);
    let level = level_of(&password());
    let current = &LEVELS[level];
    let swap = use_swap(&level, |level: &usize| *level);
    let swap_rows = swap.rows();
    let change_password = move |next_password: String| {
        let next_level = level_of(&next_password);
        direction.set(direction_between(level, next_level));
        password.set(next_password);
    };
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-3",
            Field {
                FieldLabel { "Password" }
                Input {
                    r#type: "password",
                    autocomplete: "new-password",
                    placeholder: "Choose a password",
                    value: "{password()}",
                    on_value_change: change_password,
                }
            }
            div { class: "flex flex-col gap-2",
                div {
                    class: "flex gap-1.5",
                    role: "meter",
                    aria_labelledby: "{label_id}",
                    aria_valuemin: "0",
                    aria_valuemax: "{MAX_LEVEL}",
                    aria_valuenow: "{level}",
                    aria_valuetext: current.label,
                    for index in SEGMENTS {
                        span {
                            key: "{index}",
                            class: "bg-foreground/[0.08] h-1 flex-1 overflow-hidden rounded-full",
                            span {
                                class: segment_class_of(index, level),
                                style: segment_delay_of(index, current_direction),
                            }
                        }
                    }
                }
                div { class: "flex items-center justify-between text-xs",
                    span { id: "{label_id}", class: "text-muted-foreground", "Password strength" }
                    span {
                        class: "relative flex font-medium",
                        aria_hidden: "true",
                        for row in swap_rows {
                            LabelRow {
                                key: "{row.key}",
                                level: row.item,
                                presence: row.presence,
                                motion: label_variants,
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One strength name, entering and leaving its place.
#[component]
fn LabelRow(level: usize, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let shown = &LEVELS[level];
    let class = cn(&["flex", shown.ink]);
    rsx! {
        span {
            class,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{shown.label}"
        }
    }
}
