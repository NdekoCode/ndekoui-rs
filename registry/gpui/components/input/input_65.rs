use std::hash::{BuildHasher, RandomState};

use gpui::Role;
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{CheckIcon, CircleIcon, CopyIcon, EyeIcon, EyeOffIcon, KeyIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;

const SEGMENTS: [usize; 4] = [0, 1, 2, 3];
const MAX_LEVEL: usize = SEGMENTS.len();
const MIN_LENGTH: usize = 12;
const GENERATED_LENGTH: usize = 16;
const SCRAMBLE_FRAME_MS: u64 = 45;
const SCRAMBLE_MS: u64 = (GENERATED_LENGTH as u64 + 1) * SCRAMBLE_FRAME_MS;
const SEGMENT_STAGGER_MS: usize = 40;
const LABEL_SHIFT_PX: f64 = 8.0;
const COPIED_FOR_MS: u64 = 1600;
const LOWER: &[u8] = b"abcdefghijkmnopqrstuvwxyz";
const UPPER: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ";
const DIGITS: &[u8] = b"23456789";
const SYMBOLS: &[u8] = b"!@#$%&*?";
const SAMPLE_PASSWORD: &str = "T7#mQ2!xLw9@Rk4v";

struct Rule {
    label: &'static str,
    is_met_by: fn(&str) -> bool,
}

fn is_long_enough(password: &str) -> bool {
    let length = password.encode_utf16().count();
    length >= MIN_LENGTH
}

fn has_mixed_case(password: &str) -> bool {
    let has_lower = password.chars().any(|char| char.is_ascii_lowercase());
    let has_upper = password.chars().any(|char| char.is_ascii_uppercase());
    has_lower && has_upper
}

fn has_number(password: &str) -> bool {
    password.chars().any(|char| char.is_ascii_digit())
}

fn has_symbol(password: &str) -> bool {
    password.chars().any(|char| !char.is_ascii_alphanumeric())
}

const RULES: [Rule; 4] = [
    Rule {
        label: "12+ characters",
        is_met_by: is_long_enough,
    },
    Rule {
        label: "Upper and lower case",
        is_met_by: has_mixed_case,
    },
    Rule {
        label: "A number",
        is_met_by: has_number,
    },
    Rule {
        label: "A symbol",
        is_met_by: has_symbol,
    },
];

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

const fn label_motion_of(offset: f64) -> PresenceMotion {
    PresenceMotion {
        initial: Target {
            opacity: Some(0.0),
            y: Some(offset),
            ..Target::NONE
        },
        animate: Target {
            opacity: Some(1.0),
            y: Some(0.0),
            ..Target::NONE
        },
        exit: Target {
            opacity: Some(0.0),
            y: Some(-offset),
            ..Target::NONE
        },
        transition: LABEL_TRANSITION,
        delay: 0.0,
        exit_transition: LABEL_TRANSITION,
        exit_delay: 0.0,
    }
}

const RISING_LABEL: PresenceMotion = label_motion_of(LABEL_SHIFT_PX);

const FALLING_LABEL: PresenceMotion = label_motion_of(-LABEL_SHIFT_PX);

const FADE_LABEL: PresenceMotion = PresenceMotion {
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

fn label_motion_for(should_reduce_motion: bool, direction: i32) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_LABEL;
    }
    if direction < 0 {
        return FALLING_LABEL;
    }
    RISING_LABEL
}

fn level_of(password: &str) -> usize {
    if password.is_empty() {
        return 0;
    }
    let passed = RULES
        .iter()
        .filter(|rule| (rule.is_met_by)(password))
        .count();
    passed.max(1)
}

fn direction_between(previous_level: usize, next_level: usize) -> i32 {
    if next_level < previous_level {
        return -1;
    }
    1
}

fn segment_delay_of(index: usize, direction: i32) -> Look {
    if direction > 0 {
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

fn strength_message_of(level: usize) -> String {
    let label = LEVELS[level].label;
    format!("Password strength: {label}")
}

fn generated_message() -> String {
    let strength = strength_message_of(MAX_LEVEL);
    format!("Strong password generated. {strength}")
}

fn rule_status_of(is_met: bool) -> &'static str {
    if is_met {
        return "met";
    }
    "not met yet"
}

fn input_type_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "text";
    }
    "password"
}

fn reveal_label_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return "Hide password";
    }
    "Show password"
}

fn rule_ink_of(is_met: bool) -> Look {
    if is_met {
        return Look::new().text_color(theme().foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Generate,
    Copy,
}

/// Dice seeded by the system. A number is only known from the ones before with the seed.
struct Dice {
    seed: RandomState,
    rolls: u64,
}

impl Dice {
    fn new() -> Self {
        Self {
            seed: RandomState::new(),
            rolls: 0,
        }
    }

    fn index_of(&mut self, size: usize) -> usize {
        self.rolls += 1;
        let now = now_ms().to_bits();
        let rolled = self.seed.hash_one((self.rolls, now));
        let index = rolled % size as u64;
        index as usize
    }

    fn letter_of(&mut self, letters: &[u8]) -> char {
        let index = self.index_of(letters.len());
        char::from(letters[index])
    }
}

/// The password, then what the field shows while the letters settle one by one.
fn draw_password() -> (String, Vec<String>) {
    let mut dice = Dice::new();
    let pool = [LOWER, UPPER, DIGITS, SYMBOLS].concat();
    let mut letters = vec![
        dice.letter_of(LOWER),
        dice.letter_of(UPPER),
        dice.letter_of(DIGITS),
        dice.letter_of(SYMBOLS),
    ];
    while letters.len() < GENERATED_LENGTH {
        letters.push(dice.letter_of(&pool));
    }
    for index in (1..letters.len()).rev() {
        let other = dice.index_of(index + 1);
        letters.swap(index, other);
    }
    let mut frames = Vec::new();
    for settled in 0..=letters.len() {
        let mut frame: String = letters[..settled].iter().collect();
        for _ in settled..letters.len() {
            frame.push(dice.letter_of(&pool));
        }
        frames.push(frame);
    }
    (letters.into_iter().collect(), frames)
}

pub struct Input65 {
    key: Key,
}

component!(Input65);
ndekoui_gpui::default_new!(Input65);

#[allow(dead_code)]
impl Input65 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input65 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let password = use_signal(window, cx, || SAMPLE_PASSWORD.to_string());
        let is_revealed = use_signal(window, cx, || false);
        let is_scrambling = use_signal(window, cx, || false);
        let is_copied = use_signal(window, cx, || false);
        let direction = use_signal(window, cx, || 1_i32);
        let announcement = use_signal(window, cx, String::new);
        let (pressed, press) = use_press::<Control>(window, cx);
        let timeouts = use_timeouts(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let level = level_of(&password.read());
        let write_from = {
            let direction = direction.clone();
            let password = password.clone();
            move |from_level: usize, next: String| {
                let next_level = level_of(&next);
                direction.set(direction_between(from_level, next_level));
                password.set(next);
            }
        };
        let write_password = {
            let password = password.clone();
            let write_from = write_from.clone();
            move |next: String| {
                let current_level = level_of(&password.peek());
                write_from(current_level, next);
            }
        };
        let change_password = {
            let announcement = announcement.clone();
            let is_scrambling = is_scrambling.clone();
            let password = password.clone();
            let timeouts = timeouts.clone();
            let write_password = write_password.clone();
            move |next: String| {
                let current_level = level_of(&password.peek());
                let next_level = level_of(&next);
                timeouts.clear_all();
                is_scrambling.set(false);
                write_password(next);
                if next_level != current_level {
                    announcement.set(strength_message_of(next_level));
                }
            }
        };
        let generate = {
            let is_copied = is_copied.clone();
            let is_scrambling = is_scrambling.clone();
            let password = password.clone();
            let should_reduce_motion = should_reduce_motion.clone();
            let timeouts = timeouts.clone();
            let write_password = write_password.clone();
            move |done: Option<Callback<()>>| {
                let (target, frames) = draw_password();
                timeouts.clear_all();
                is_copied.set(false);
                let reduces = *should_reduce_motion.peek();
                let mut duration_ms = 0;
                if reduces {
                    write_password(target);
                } else {
                    is_scrambling.set(true);
                    let from_level = level_of(&password.peek());
                    for (settled, frame) in frames.into_iter().enumerate() {
                        let delay = settled as u64 * SCRAMBLE_FRAME_MS;
                        timeouts.schedule(
                            {
                                let from_level = from_level.clone();
                                let write_from = write_from.clone();
                                move || write_from(from_level, frame)
                            },
                            delay,
                        );
                    }
                    timeouts.schedule(move || is_scrambling.set(false), SCRAMBLE_MS);
                    duration_ms = SCRAMBLE_MS;
                }
                if let Some(done) = done {
                    timeouts.schedule(move || done.call(()), duration_ms);
                }
            }
        };
        let announce_generated = use_callback(window, cx, {
            let announcement = announcement.clone();
            move |()| announcement.set(generated_message())
        });
        let generate_from_person = {
            let generate = generate.clone();
            move |_| generate(Some(announce_generated.clone()))
        };
        let show_copied = {
            let is_copied = is_copied.clone();
            let timeouts = timeouts.clone();
            move || {
                is_copied.set(true);
                timeouts.schedule(
                    {
                        let is_copied = is_copied.clone();
                        move || is_copied.set(false)
                    },
                    COPIED_FOR_MS,
                );
            }
        };
        let copy = {
            let announcement = announcement.clone();
            let password = password.clone();
            let show_copied = show_copied.clone();
            move |_| {
                let text = password.peek().clone();
                spawn({
                    let announcement = announcement.clone();
                    let show_copied = show_copied.clone();
                    async move {
                        let has_written = write_text(text).await;
                        if !has_written {
                            announcement.set("The password could not be copied".to_string());
                            return;
                        }
                        show_copied();
                        announcement.set("Password copied".to_string());
                    }
                });
            }
        };
        let begin_typing = {
            let is_copied = is_copied.clone();
            let is_revealed = is_revealed.clone();
            let is_scrambling = is_scrambling.clone();
            let timeouts = timeouts.clone();
            let write_password = write_password.clone();
            move || {
                timeouts.clear_all();
                is_scrambling.set(false);
                is_copied.set(false);
                is_revealed.set(true);
                write_password(String::new());
            }
        };
        let start_over = {
            let direction = direction.clone();
            let is_copied = is_copied.clone();
            let is_revealed = is_revealed.clone();
            let is_scrambling = is_scrambling.clone();
            let password = password.clone();
            move || {
                timeouts.clear_all();
                is_scrambling.set(false);
                is_copied.set(false);
                is_revealed.set(false);
                direction.set(1);
                password.set(SAMPLE_PASSWORD.to_string());
            }
        };
        let typing = TypingOptions {
            start_after: 600.0,
            character_ms: 85.0,
        };
        let lead = PRESS_LEAD_MS as f64;
        let mut steps = vec![AutoplayStep::new(2600.0, begin_typing)];
        steps.extend(typing_steps("Sunrise2026", write_password, typing));
        steps.extend([
            AutoplayStep::new(1500.0, {
                let press = press.clone();
                move || press.call(Control::Generate)
            }),
            AutoplayStep::new(lead, move || generate(None)),
            AutoplayStep::new(2400.0, move || press.call(Control::Copy)),
            AutoplayStep::new(lead, show_copied),
        ]);
        let options = AutoplayOptions::new()
            .loop_after(2600.0)
            .on_reset(start_over);
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let message = announcement();
        let spoken_message = spoken_unless(autoplay.is_autoplaying(), &message).to_string();
        let revealed = is_revealed();
        let copied = is_copied();
        let shows_text = revealed || is_scrambling();
        let current_label = LEVELS[level].label;
        let current_tone = (LEVELS[level].tone)();
        let shown_direction = direction();
        let held = pressed();
        let is_generate_pressed = held == Some(Control::Generate);
        let is_copy_pressed = held == Some(Control::Copy);
        let is_empty = password.read().is_empty();
        let label_motion = label_motion_for(should_reduce_motion(), shown_direction);
        let label_swap = use_swap(window, cx, &level, |level: &usize| *level);
        let label_rows = label_swap.rows();
        let typed = password();
        div()
            .look(cn([
                Look::new()
                    .container()
                    .flex()
                    .min_h(rems(17.0))
                    .w_full()
                    .max_w_80()
                    .flex_col()
                    .gap_3(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                Field::new()
                    .child(FieldLabel::new().child("Password"))
                    .child(
                        div()
                            .look(Look::new().relative())
                            .child(
                                Input::new()
                                    .look(Look::new().pr_9())
                                    .r#type(input_type_of(shows_text))
                                    .placeholder("Choose a password")
                                    .value(typed.clone())
                                    .on_value_change(change_password),
                            )
                            .child(
                                Button::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .absolute()
                                            .right_0p5()
                                            .top_0p5()
                                            .size_7()
                                            .hover(|look| look.text_color(theme().foreground)),
                                    )
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label(reveal_label_of(revealed))
                                    .aria_pressed(revealed)
                                    .on_click({
                                        let revealed = revealed.clone();
                                        move |_| is_revealed.set(!revealed)
                                    })
                                    .child(Swap::new().swap_key(revealed.to_string()).content(
                                        move || {
                                            Roots::new()
                                                .when(revealed, |parent| {
                                                    parent.child(
                                                        EyeOffIcon::new()
                                                            .look(Look::new().size_4()),
                                                    )
                                                })
                                                .when(!revealed, |parent| {
                                                    parent.child(
                                                        EyeIcon::new().look(Look::new().size_4()),
                                                    )
                                                })
                                        },
                                    )),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_2())
                    .child(
                        Button::new()
                            .look(pressed_quiet_of(is_generate_pressed))
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(generate_from_person)
                            .child(KeyIcon::new().look(Look::new().size_3p5().opacity(0.6)))
                            .child("Generate"),
                    )
                    .child(
                        Button::new()
                            .look(pressed_quiet_of(is_copy_pressed))
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .disabled(is_empty)
                            .on_click(copy)
                            .aria_label("Copy the password")
                            .child(Swap::new().swap_key(copied.to_string()).content(move || {
                                Roots::new()
                                    .when(copied, |parent| {
                                        parent.child(
                                            CheckIcon::new().look(
                                                Look::new()
                                                    .text_color(theme().success_foreground)
                                                    .size_3p5(),
                                            ),
                                        )
                                    })
                                    .when(!copied, |parent| {
                                        parent.child(
                                            CopyIcon::new()
                                                .look(Look::new().size_3p5().opacity(0.6)),
                                        )
                                    })
                            }))
                            .child("Copy"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(Look::new().flex().gap_1p5())
                            .role(Role::Meter)
                            .aria_label("Password strength")
                            .aria_min_numeric_value(0f64)
                            .aria_max_numeric_value((MAX_LEVEL) as f64)
                            .aria_numeric_value((level) as f64)
                            .aria_value(current_label)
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
                                        cn([
                                            segment_fill_look(),
                                            segment_fill_of(index, level),
                                            current_tone.clone(),
                                        ]),
                                        segment_delay_of(index, shown_direction),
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
                                    .children(label_rows.into_iter().map(|row| {
                                        StrengthLabel::new(row.presence, label_motion)
                                            .key(row.key)
                                            .level(row.item)
                                    })),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .gap_1p5()
                            .at_container(px(272.0), |look| look.grid_cols(2)),
                    )
                    .role(Role::List)
                    .aria_label("Password rules")
                    .children(RULES.iter().map(|rule| {
                        RuleRow::new()
                            .key(rule.label)
                            .label(rule.label)
                            .is_met((rule.is_met_by)(&typed))
                    })),
            )
            .child(LiveRegion::new().message(spoken_message))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}

struct StrengthLabel {
    key: Key,
    level: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(StrengthLabel);

impl StrengthLabel {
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

impl RenderOnce for StrengthLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            level,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let label = LEVELS[level].label;
        let ink = (LEVELS[level].ink)();
        div()
            .look(cn([cn([Look::new().flex(), ink]), presence.look()]))
            .child(label)
            .carried(presence)
    }
}

struct RuleRow {
    key: Key,
    label: &'static str,
    is_met: bool,
}

component!(RuleRow);

impl RuleRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            is_met: false,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn is_met(mut self, is_met: bool) -> Self {
        self.is_met = is_met;
        self
    }
}

impl RenderOnce for RuleRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, is_met, .. } = self;

        let ink = rule_ink_of(is_met);
        let status = rule_status_of(is_met);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .text_xs()
                    .line_height(rems(1.0))
                    .transition(Moves::COLORS, 150, Curve::Default),
                ink,
            ]))
            .child(Swap::new().swap_key(is_met.to_string()).content(move || {
                Roots::new()
                    .when(is_met, |parent| {
                        parent.child(
                            CheckIcon::new().look(
                                Look::new()
                                    .text_color(theme().success_foreground)
                                    .size_3p5(),
                            ),
                        )
                    })
                    .when(!is_met, |parent| {
                        parent.child(CircleIcon::new().look(Look::new().size_3p5().opacity(0.6)))
                    })
            }))
            .child(label)
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child(format!(", {status}")),
            )
    }
}
