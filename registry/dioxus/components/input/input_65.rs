use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::icons::{CheckIcon, CircleIcon, CopyIcon, EyeIcon, EyeOffIcon, KeyIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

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
const SAMPLE_PASSWORD: &str = "T7#mQ2!xLw9@Rk4v";

/// Draws a strong password from the page's cryptographic source, one
/// character of each kind first so it meets every rule, then the scramble
/// frames that settle on it one character at a time. It gives back the
/// password followed by the frames. The script runs in the page, since
/// Dioxus desktop and mobile run Rust outside the webview, and only the
/// page has `crypto.getRandomValues`.
const DRAW_PASSWORD: &str = r#"
const LOWER = "abcdefghijkmnopqrstuvwxyz";
const UPPER = "ABCDEFGHJKLMNPQRSTUVWXYZ";
const DIGITS = "23456789";
const SYMBOLS = "!@#$%&*?";
const POOL = `${LOWER}${UPPER}${DIGITS}${SYMBOLS}`;
function randomIndexOf(size) {
  const values = new Uint32Array(1);
  crypto.getRandomValues(values);
  return values[0] % size;
}
function randomCharOf(source) {
  return source[randomIndexOf(source.length)];
}
const characters = [
  randomCharOf(LOWER),
  randomCharOf(UPPER),
  randomCharOf(DIGITS),
  randomCharOf(SYMBOLS),
];
while (characters.length < __LENGTH__) {
  characters.push(randomCharOf(POOL));
}
for (let index = characters.length - 1; index > 0; index -= 1) {
  const swapIndex = randomIndexOf(index + 1);
  const held = characters[index];
  characters[index] = characters[swapIndex];
  characters[swapIndex] = held;
}
const target = characters.join("");
const drawn = [target];
for (let settled = 0; settled <= target.length; settled += 1) {
  let rest = "";
  for (let index = settled; index < target.length; index += 1) {
    rest += randomCharOf(POOL);
  }
  drawn.push(`${target.slice(0, settled)}${rest}`);
}
return drawn;
"#;

/// A rule a strong password meets.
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

/// How a strength level reads and is drawn.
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

/// A stronger password slides its label up, a weaker one down.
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

fn segment_delay_of(index: usize, direction: i32) -> String {
    if direction > 0 {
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

fn rule_ink_of(is_met: bool) -> &'static str {
    if is_met {
        return "text-foreground";
    }
    "text-muted-foreground"
}

/// The controls the demonstration presses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Generate,
    Copy,
}

/// A strong password and the scramble frames that settle on it, drawn by
/// the page, or `None` when the page cannot draw them.
async fn draw_password() -> Option<(String, Vec<String>)> {
    let length = GENERATED_LENGTH.to_string();
    let script = DRAW_PASSWORD.replace("__LENGTH__", &length);
    let answer = document::eval(&script).join::<Vec<String>>().await;
    let mut drawn = answer.ok()?;
    let has_target = !drawn.is_empty();
    if !has_target {
        return None;
    }
    let target = drawn.remove(0);
    Some((target, drawn))
}

/// A password field with a strength meter, a generator that scrambles into
/// a strong password, a copy button and the rules it meets.
#[component]
pub fn Input65() -> Element {
    let mut password = use_signal(|| SAMPLE_PASSWORD.to_string());
    let mut is_revealed = use_signal(|| false);
    let mut is_scrambling = use_signal(|| false);
    let mut is_copied = use_signal(|| false);
    let mut direction = use_signal(|| 1_i32);
    let mut announcement = use_signal(String::new);
    let (pressed, press) = use_press::<Control>();
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let level = level_of(&password.read());
    // The direction is taken from the level the writer last saw, as a
    // scheduled frame keeps the level of the render that scheduled it.
    let mut write_from = move |from_level: usize, next: String| {
        let next_level = level_of(&next);
        direction.set(direction_between(from_level, next_level));
        password.set(next);
    };
    let mut write_password = move |next: String| {
        let current_level = level_of(&password.peek());
        write_from(current_level, next);
    };
    let change_password = move |next: String| {
        let current_level = level_of(&password.peek());
        let next_level = level_of(&next);
        timeouts.clear_all();
        is_scrambling.set(false);
        write_password(next);
        if next_level != current_level {
            announcement.set(strength_message_of(next_level));
        }
    };
    // Plays the scramble and calls `done` once the password has settled.
    let generate = move |done: Option<Callback<()>>| {
        spawn(async move {
            let Some((target, frames)) = draw_password().await else {
                return;
            };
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
                    timeouts.schedule(move || write_from(from_level, frame), delay);
                }
                timeouts.schedule(move || is_scrambling.set(false), SCRAMBLE_MS);
                duration_ms = SCRAMBLE_MS;
            }
            if let Some(done) = done {
                timeouts.schedule(move || done.call(()), duration_ms);
            }
        });
    };
    let announce_generated = use_callback(move |()| announcement.set(generated_message()));
    let generate_from_person = move |_| generate(Some(announce_generated));
    let mut show_copied = move || {
        is_copied.set(true);
        timeouts.schedule(move || is_copied.set(false), COPIED_FOR_MS);
    };
    let copy = move |_| {
        let text = password.peek().clone();
        spawn(async move {
            let has_written = write_text(text).await;
            if !has_written {
                announcement.set("The password could not be copied".to_string());
                return;
            }
            show_copied();
            announcement.set("Password copied".to_string());
        });
    };
    let begin_typing = move || {
        timeouts.clear_all();
        is_scrambling.set(false);
        is_copied.set(false);
        is_revealed.set(true);
        write_password(String::new());
    };
    let start_over = move || {
        timeouts.clear_all();
        is_scrambling.set(false);
        is_copied.set(false);
        is_revealed.set(false);
        direction.set(1);
        password.set(SAMPLE_PASSWORD.to_string());
    };
    let typing = TypingOptions {
        start_after: 600.0,
        character_ms: 85.0,
    };
    let lead = PRESS_LEAD_MS as f64;
    let mut steps = vec![AutoplayStep::new(2600.0, begin_typing)];
    steps.extend(typing_steps("Sunrise2026", write_password, typing));
    steps.extend([
        AutoplayStep::new(1500.0, move || press.call(Control::Generate)),
        AutoplayStep::new(lead, move || generate(None)),
        AutoplayStep::new(2400.0, move || press.call(Control::Copy)),
        AutoplayStep::new(lead, show_copied),
    ]);
    let options = AutoplayOptions::new()
        .loop_after(2600.0)
        .on_reset(start_over);
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    let message = announcement();
    let spoken_message = spoken_unless(autoplay.is_autoplaying(), &message).to_string();
    let revealed = is_revealed();
    let copied = is_copied();
    let shows_text = revealed || is_scrambling();
    let current_label = LEVELS[level].label;
    let current_tone = LEVELS[level].tone;
    let shown_direction = direction();
    let held = pressed();
    let is_generate_pressed = held == Some(Control::Generate);
    let is_copy_pressed = held == Some(Control::Copy);
    let is_empty = password.read().is_empty();
    let label_motion = label_motion_for(should_reduce_motion(), shown_direction);
    let label_swap = use_swap(&level, |level: &usize| *level);
    let label_rows = label_swap.rows();
    let typed = password();
    rsx! {
        div {
            class: "@container flex min-h-[17rem] w-full max-w-xs flex-col gap-3",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            Field {
                FieldLabel { "Password" }
                div { class: "relative",
                    Input {
                        r#type: input_type_of(shows_text),
                        autocomplete: "new-password",
                        placeholder: "Choose a password",
                        value: typed.clone(),
                        on_value_change: change_password,
                        class: "pe-9",
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        "aria-label": reveal_label_of(revealed),
                        "aria-pressed": "{revealed}",
                        onclick: move |_| is_revealed.set(!revealed),
                        class: "text-muted-foreground hover:text-foreground absolute end-0.5 top-0.5 size-7",
                        Swap { swap_key: revealed.to_string(),
                            if revealed {
                                EyeOffIcon { class: "size-4" }
                            }
                            if !revealed {
                                EyeIcon { class: "size-4" }
                            }
                        }
                    }
                }
            }
            div { class: "flex gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: generate_from_person,
                    class: pressed_quiet_of(is_generate_pressed),
                    KeyIcon { class: "size-3.5 opacity-60" }
                    "Generate"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    disabled: is_empty,
                    onclick: copy,
                    "aria-label": "Copy the password",
                    class: pressed_quiet_of(is_copy_pressed),
                    Swap { swap_key: copied.to_string(),
                        if copied {
                            CheckIcon { class: "text-success-foreground size-3.5" }
                        }
                        if !copied {
                            CopyIcon { class: "size-3.5 opacity-60" }
                        }
                    }
                    "Copy"
                }
            }
            div { class: "flex flex-col gap-2",
                div {
                    class: "flex gap-1.5",
                    role: "meter",
                    "aria-label": "Password strength",
                    "aria-valuemin": "0",
                    "aria-valuemax": "{MAX_LEVEL}",
                    "aria-valuenow": "{level}",
                    "aria-valuetext": current_label,
                    for index in SEGMENTS {
                        span {
                            key: "{index}",
                            class: "bg-foreground/[0.08] h-1 flex-1 overflow-hidden rounded-full",
                            span {
                                class: cn(&[SEGMENT_FILL, segment_fill_of(index, level), current_tone]),
                                style: segment_delay_of(index, shown_direction),
                            }
                        }
                    }
                }
                div { class: "flex items-center justify-between text-xs",
                    span { class: "text-muted-foreground", "Password strength" }
                    span {
                        class: "relative flex font-medium",
                        "aria-hidden": "true",
                        for row in label_rows {
                            StrengthLabel {
                                key: "{row.key}",
                                level: row.item,
                                presence: row.presence,
                                motion: label_motion,
                            }
                        }
                    }
                }
            }
            ul {
                "aria-label": "Password rules",
                class: "grid gap-1.5 @[17rem]:grid-cols-2",
                for rule in RULES.iter() {
                    RuleRow {
                        key: "{rule.label}",
                        label: rule.label,
                        is_met: (rule.is_met_by)(&typed),
                    }
                }
            }
            LiveRegion { message: spoken_message }
        }
    }
}

/// The name of a strength level, sliding in and out as the level changes.
#[component]
fn StrengthLabel(level: usize, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let label = LEVELS[level].label;
    let ink = LEVELS[level].ink;
    rsx! {
        span {
            class: cn(&["flex", ink]),
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {label}
        }
    }
}

/// A rule of the password, its glyph swapping as it becomes met.
#[component]
fn RuleRow(label: &'static str, is_met: bool) -> Element {
    let ink = rule_ink_of(is_met);
    let status = rule_status_of(is_met);
    rsx! {
        li { class: cn(&["flex items-center gap-1.5 text-xs transition-colors duration-150", ink]),
            Swap { swap_key: is_met.to_string(),
                if is_met {
                    CheckIcon { class: "text-success-foreground size-3.5" }
                }
                if !is_met {
                    CircleIcon { class: "size-3.5 opacity-60" }
                }
            }
            {label}
            span { class: "sr-only", ", {status}" }
        }
    }
}
