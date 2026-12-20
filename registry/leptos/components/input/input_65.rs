use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys;
use leptos::web_sys::js_sys::{Function, Reflect, Uint32Array};
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::icons::{CheckIcon, CircleIcon, CopyIcon, EyeIcon, EyeOffIcon, KeyIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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

const LOWER: &str = "abcdefghijkmnopqrstuvwxyz";
const UPPER: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ";
const DIGITS: &str = "23456789";
const SYMBOLS: &str = "!@#$%&*?";
const POOL: &str = "abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789!@#$%&*?";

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

/// The method `name` of `object`, when it has one.
fn method_of(object: &JsValue, name: &str) -> Option<Function> {
    let key = JsValue::from_str(name);
    let found = Reflect::get(object, &key).ok()?;
    found.dyn_into::<Function>().ok()
}

/// A number from the page's cryptographic source, as
/// `crypto.getRandomValues(new Uint32Array(1))[0] % size`. It is `None`
/// when the page has no such source.
fn random_index_of(size: usize) -> Option<usize> {
    let global = js_sys::global();
    let crypto = Reflect::get(&global, &JsValue::from_str("crypto")).ok()?;
    let get_random_values = method_of(&crypto, "getRandomValues")?;
    let values = Uint32Array::new_with_length(1);
    get_random_values.call1(&crypto, &values).ok()?;
    let value = values.get_index(0) as usize;
    Some(value % size)
}

fn random_char_of(source: &str) -> Option<char> {
    let chars: Vec<char> = source.chars().collect();
    let index = random_index_of(chars.len())?;
    chars.get(index).copied()
}

fn shuffled(characters: &[char]) -> Option<Vec<char>> {
    let mut result = characters.to_vec();
    for index in (1..result.len()).rev() {
        let swap_index = random_index_of(index + 1)?;
        result.swap(index, swap_index);
    }
    Some(result)
}

/// One character of each kind first, so the result always meets every
/// rule.
fn strong_password_of(length: usize) -> Option<String> {
    let mut characters = vec![
        random_char_of(LOWER)?,
        random_char_of(UPPER)?,
        random_char_of(DIGITS)?,
        random_char_of(SYMBOLS)?,
    ];
    while characters.len() < length {
        characters.push(random_char_of(POOL)?);
    }
    let mixed = shuffled(&characters)?;
    Some(mixed.into_iter().collect())
}

fn scramble_frame_of(target: &str, settled_count: usize) -> Option<String> {
    let mut frame: String = target.chars().take(settled_count).collect();
    let rest_count = target.chars().count() - settled_count;
    for _ in 0..rest_count {
        frame.push(random_char_of(POOL)?);
    }
    Some(frame)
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

fn rule_glyph_of(is_met: bool) -> AnyView {
    if is_met {
        return view! { <CheckIcon class="text-success-foreground size-3.5" /> }.into_any();
    }
    view! { <CircleIcon class="size-3.5 opacity-60" /> }.into_any()
}

fn reveal_glyph_of(is_revealed: bool) -> AnyView {
    if is_revealed {
        return view! { <EyeOffIcon class="size-4" /> }.into_any();
    }
    view! { <EyeIcon class="size-4" /> }.into_any()
}

fn copy_glyph_of(is_copied: bool) -> AnyView {
    if is_copied {
        return view! { <CheckIcon class="text-success-foreground size-3.5" /> }.into_any();
    }
    view! { <CopyIcon class="size-3.5 opacity-60" /> }.into_any()
}

/// The controls the demonstration presses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Generate,
    Copy,
}

/// A password field with a strength meter, a generator that scrambles into
/// a strong password, a copy button and the rules it meets.
#[component]
pub fn Input65() -> impl IntoView {
    let password = RwSignal::new(SAMPLE_PASSWORD.to_string());
    let is_revealed = RwSignal::new(false);
    let is_scrambling = RwSignal::new(false);
    let is_copied = RwSignal::new(false);
    let direction = RwSignal::new(1_i32);
    let announcement = RwSignal::new(String::new());
    let (pressed, press) = use_press::<Control>();
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let level = Memo::new(move |_| password.with(|text| level_of(text)));
    // The direction is taken from the level the writer last saw, as a
    // scheduled frame keeps the level of the render that scheduled it.
    let write_from = move |from_level: usize, next: String| {
        let next_level = level_of(&next);
        direction.set(direction_between(from_level, next_level));
        password.set(next);
    };
    let write_password = move |next: String| write_from(level.get_untracked(), next);
    let change_password = Callback::new(move |next: String| {
        let next_level = level_of(&next);
        let current_level = level.get_untracked();
        timeouts.clear_all();
        is_scrambling.set(false);
        write_password(next);
        if next_level != current_level {
            announcement.set(strength_message_of(next_level));
        }
    });
    // How long the scramble takes, or `None` when the page could not draw
    // a password.
    let generate = move || -> Option<u64> {
        let target = strong_password_of(GENERATED_LENGTH)?;
        timeouts.clear_all();
        is_copied.set(false);
        if should_reduce_motion.get_untracked() {
            write_password(target);
            return Some(0);
        }
        is_scrambling.set(true);
        let from_level = level.get_untracked();
        for settled in 0..=GENERATED_LENGTH {
            let Some(frame) = scramble_frame_of(&target, settled) else {
                continue;
            };
            let delay = settled as u64 * SCRAMBLE_FRAME_MS;
            timeouts.schedule(move || write_from(from_level, frame), delay);
        }
        timeouts.schedule(move || is_scrambling.set(false), SCRAMBLE_MS);
        Some(SCRAMBLE_MS)
    };
    let generate_from_person = move |_: ev::MouseEvent| {
        let Some(duration_ms) = generate() else {
            return;
        };
        timeouts.schedule(move || announcement.set(generated_message()), duration_ms);
    };
    let show_copied = move || {
        is_copied.set(true);
        timeouts.schedule(move || is_copied.set(false), COPIED_FOR_MS);
    };
    let copy = move |_: ev::MouseEvent| {
        let text = password.get_untracked();
        spawn_local(async move {
            let has_written = write_text(&text).await;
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
    steps.extend(typing_steps(
        "Sunrise2026",
        Callback::new(write_password),
        typing,
    ));
    steps.extend([
        AutoplayStep::new(1500.0, move || press.run(Control::Generate)),
        AutoplayStep::new(lead, move || {
            generate();
        }),
        AutoplayStep::new(2400.0, move || press.run(Control::Copy)),
        AutoplayStep::new(lead, show_copied),
    ]);
    let options = AutoplayOptions::new()
        .loop_after(2600.0)
        .on_reset(start_over);
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    let is_autoplaying = autoplay.is_autoplaying;
    let spoken_message = Signal::derive(move || {
        let message = announcement.get();
        spoken_unless(is_autoplaying.get(), &message).to_string()
    });
    let input_type = move || {
        let shows_text = is_revealed.get() || is_scrambling.get();
        input_type_of(shows_text)
    };
    let value = Signal::derive(move || password.get());
    let reveal_label = move || reveal_label_of(is_revealed.get());
    let is_pressed = move || is_revealed.get().to_string();
    let toggle_reveal =
        move |_: ev::MouseEvent| is_revealed.update(|revealed| *revealed = !*revealed);
    let reveal_key = Signal::derive(move || is_revealed.get().to_string());
    let copied_key = Signal::derive(move || is_copied.get().to_string());
    let generate_class = Signal::derive(move || {
        pressed_quiet_of(pressed.get() == Some(Control::Generate)).to_string()
    });
    let copy_class =
        Signal::derive(move || pressed_quiet_of(pressed.get() == Some(Control::Copy)).to_string());
    let is_empty = Signal::derive(move || password.with(String::is_empty));
    let segments = move || {
        SEGMENTS
            .iter()
            .map(|index| {
                let index = *index;
                let fill = move || {
                    let current = level.get();
                    let filled = segment_fill_of(index, current);
                    cn(&[SEGMENT_FILL, filled, LEVELS[current].tone])
                };
                let delay = move || segment_delay_of(index, direction.get());
                view! {
                    <span class="bg-foreground/[0.08] h-1 flex-1 overflow-hidden rounded-full">
                        <span class=fill style=delay />
                    </span>
                }
            })
            .collect_view()
    };
    let label_key = Signal::derive(move || level.get());
    let label_swap = use_swap(label_key, |level: &usize| *level);
    let label_motion =
        Signal::derive(move || label_motion_for(should_reduce_motion.get(), direction.get()));
    let rules = move || {
        RULES
            .iter()
            .map(|rule| {
                let label = rule.label;
                let is_met_by = rule.is_met_by;
                let is_met = Signal::derive(move || password.with(|text| is_met_by(text)));
                view! { <RuleRow label=label is_met=is_met /> }
            })
            .collect_view()
    };
    view! {
        <div
            node_ref=autoplay.node_ref
            class="@container flex min-h-[17rem] w-full max-w-xs flex-col gap-3"
        >
            <Field>
                <FieldLabel>"Password"</FieldLabel>
                <div class="relative">
                    <Input
                        attr:r#type=input_type
                        attr:autocomplete="new-password"
                        attr:placeholder="Choose a password"
                        value=value
                        on_value_change=change_password
                        class="pe-9"
                    />
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label=reveal_label
                        attr:aria-pressed=is_pressed
                        on_click=toggle_reveal
                        class="text-muted-foreground hover:text-foreground absolute end-0.5 top-0.5 size-7"
                    >
                        <Swap swap_key=reveal_key>
                            {move || reveal_glyph_of(is_revealed.get())}
                        </Swap>
                    </Button>
                </div>
            </Field>
            <div class="flex gap-2">
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=generate_from_person
                    class=generate_class
                >
                    <KeyIcon class="size-3.5 opacity-60" />
                    "Generate"
                </Button>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    disabled=is_empty
                    on_click=copy
                    attr:aria-label="Copy the password"
                    class=copy_class
                >
                    <Swap swap_key=copied_key>{move || copy_glyph_of(is_copied.get())}</Swap>
                    "Copy"
                </Button>
            </div>
            <div class="flex flex-col gap-2">
                <div
                    class="flex gap-1.5"
                    role="meter"
                    aria-label="Password strength"
                    aria-valuemin="0"
                    aria-valuemax=MAX_LEVEL.to_string()
                    aria-valuenow=move || level.get().to_string()
                    aria-valuetext=move || LEVELS[level.get()].label
                >
                    {segments}
                </div>
                <div class="flex items-center justify-between text-xs">
                    <span class="text-muted-foreground">"Password strength"</span>
                    <span class="relative flex font-medium" aria-hidden="true">
                        <For each=move || label_swap.rows() key=|row| row.key let:row>
                            <StrengthLabel
                                level=row.item
                                presence=row.presence
                                motion=label_motion
                            />
                        </For>
                    </span>
                </div>
            </div>
            <ul aria-label="Password rules" class="grid gap-1.5 @[17rem]:grid-cols-2">
                {rules}
            </ul>
            <LiveRegion message=spoken_message />
        </div>
    }
}

/// The name of a strength level, sliding in and out as the level changes.
#[component]
fn StrengthLabel(
    level: usize,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let label = LEVELS[level].label;
    let ink = LEVELS[level].ink;
    let class = cn(&["flex", ink]);
    view! {
        <span class=class style=move || presence.style() node_ref=presence.node()>
            {label}
        </span>
    }
}

/// A rule of the password, its glyph swapping as it becomes met.
#[component]
fn RuleRow(label: &'static str, is_met: Signal<bool>) -> impl IntoView {
    let glyph_key = Signal::derive(move || is_met.get().to_string());
    let class = move || {
        let ink = rule_ink_of(is_met.get());
        cn(&[
            "flex items-center gap-1.5 text-xs transition-colors duration-150",
            ink,
        ])
    };
    view! {
        <li class=class>
            <Swap swap_key=glyph_key>{move || rule_glyph_of(is_met.get())}</Swap>
            {label}
            <span class="sr-only">", " {move || rule_status_of(is_met.get())}</span>
        </li>
    }
}
