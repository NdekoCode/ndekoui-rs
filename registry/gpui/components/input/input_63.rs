use gpui::Role;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const SEGMENTS: [usize; 4] = [0, 1, 2, 3];
const MAX_LEVEL: usize = SEGMENTS.len();
const MIN_LENGTH: usize = 12;
const SEGMENT_STAGGER_MS: usize = 40;
const LABEL_SHIFT_PX: f64 = 8.0;

#[derive(Clone)]
struct Level {
    label: &'static str,
    tone: fn() -> Look,
    ink: fn() -> Look,
}

const LEVELS: [Level; 5] = [
    Level {
        label: "Not set",
        tone: || Look::new().bg(transparent_black()),
        ink: || Look::new().text_color(theme().muted_foreground),
    },
    Level {
        label: "Weak",
        tone: || Look::new().bg(theme().destructive),
        ink: || Look::new().text_color(theme().destructive_ink),
    },
    Level {
        label: "Fair",
        tone: || Look::new().bg(theme().warning),
        ink: || Look::new().text_color(theme().warning_foreground),
    },
    Level {
        label: "Good",
        tone: || Look::new().bg(theme().success),
        ink: || Look::new().text_color(theme().success_foreground),
    },
    Level {
        label: "Strong",
        tone: || Look::new().bg(theme().success),
        ink: || Look::new().text_color(theme().success_foreground),
    },
];

fn segment_fill_look() -> Look {
    Look::new()
        .h_full()
        .w_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE | Moves::COLORS, 200, Curve::OutStrong)
}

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

fn segment_delay_of(index: usize, direction: f64) -> Look {
    if direction > 0.0 {
        let delay = index * SEGMENT_STAGGER_MS;
        return Look::new().transition_delay(delay as u64);
    }
    let reversed_index = MAX_LEVEL - 1 - index;
    let delay = reversed_index * SEGMENT_STAGGER_MS;
    Look::new().transition_delay(delay as u64)
}

fn segment_fill_of(index: usize, level: usize) -> Look {
    let is_filled = index < level;
    if is_filled {
        return Look::new().scale_x(1.0);
    }
    Look::new().scale_x(0.0)
}

fn segment_look_of(index: usize, level: usize) -> Look {
    let fill = segment_fill_of(index, level);
    cn([segment_fill_look(), fill, (LEVELS[level].tone)()])
}

pub struct Input63 {
    key: Key,
}

component!(Input63);
ndekoui_gpui::default_new!(Input63);

#[allow(dead_code)]
impl Input63 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input63 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let password = use_signal(window, cx, String::new);
        let direction = use_signal(window, cx, || 1.0);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let current_direction = direction();
        let label_variants = variants_of(should_reduce_motion(), current_direction);
        let level = level_of(&password());
        let current = &LEVELS[level];
        let swap = use_swap(window, cx, &level, |level: &usize| *level);
        let swap_rows = swap.rows();
        let change_password = {
            let level = level.clone();
            let password = password.clone();
            move |next_password: String| {
                let next_level = level_of(&next_password);
                direction.set(direction_between(level, next_level));
                password.set(next_password);
            }
        };
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(
                Field::new()
                    .child(FieldLabel::new().child("Password"))
                    .child(
                        Input::new()
                            .r#type("password")
                            .placeholder("Choose a password")
                            .value(password())
                            .on_value_change(change_password),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(Look::new().flex().gap_1p5())
                            .role(Role::Meter)
                            .aria_min_numeric_value(0f64)
                            .aria_max_numeric_value((MAX_LEVEL) as f64)
                            .aria_numeric_value((level) as f64)
                            .aria_value(current.label)
                            .children(SEGMENTS.into_iter().map(|index| {
                                div()
                                    .id(index)
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.08))
                                            .h_1()
                                            .flex_1()
                                            .overflow_hidden()
                                            .rounded_full(),
                                    )
                                    .child(div().look(cn([
                                        segment_look_of(index, level),
                                        segment_delay_of(index, current_direction),
                                    ])))
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("Password strength"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .relative()
                                            .flex()
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .data("aria-hidden", true)
                                    .children(swap_rows.into_iter().map(|row| {
                                        LabelRow::new(row.presence, label_variants)
                                            .key(row.key)
                                            .level(row.item)
                                    })),
                            ),
                    ),
            )
    }
}

struct LabelRow {
    key: Key,
    level: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(LabelRow);

impl LabelRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            level: 0,
            presence,
            motion,
        }
    }

    pub fn level(mut self, level: usize) -> Self {
        self.level = level;
        self
    }
}

impl RenderOnce for LabelRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            level,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let shown = &LEVELS[level];
        let look = cn([Look::new().flex(), (shown.ink)()]);
        div()
            .look(cn([look, presence.look()]))
            .child(shown.label)
            .carried(presence)
    }
}
