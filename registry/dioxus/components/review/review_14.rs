use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CircleDashedIcon, CircleIcon, EyeIcon, EyeOffIcon, FileIcon, FileInputIcon, KeyIcon,
    PencilIcon, TriangleAlertIcon,
};
use ndekoui_dioxus::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::fade_presence;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::parts::settled_line::SettledLine;
use super::parts::shake::{SHAKE_REST, use_shake};
use super::parts::use_focus_hand_off::use_focus_hand_off;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SecretPhase {
    Editing,
    Saving,
    Saved,
}

/// How the typed key stands against the prefix a right key starts with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrefixStatus {
    Empty,
    Typing,
    Right,
    Wrong,
}

/// The control a demonstration holds down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecretRequestPress {
    Save,
    Reveal,
    Paste,
    Replace,
}

#[derive(Clone, Copy)]
struct SecretActions {
    save: Callback<()>,
    replace: Callback<()>,
    toggle_reveal: Callback<()>,
}

/// Saves, replaces or reveals from outside, for a demonstration or a
/// shortcut of the page.
#[derive(Clone, Copy, PartialEq)]
pub struct SecretRequestHandle {
    actions: CopyValue<Option<SecretActions>>,
}

impl SecretRequestHandle {
    pub fn save(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.save.call(());
    }

    pub fn replace(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.replace.call(());
    }

    pub fn toggle_reveal(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.toggle_reveal.call(());
    }
}

/// A handle for a secret request, kept for the life of the component.
fn use_secret_request_handle() -> SecretRequestHandle {
    let actions = use_hook(|| CopyValue::new(None));
    SecretRequestHandle { actions }
}

const SAVING_MS: u64 = 700;

const LAST_CHARACTERS: usize = 4;

/// Shorter keys cannot be saved.
const MIN_LENGTH: usize = 20;

const NAME: &str = "LEDGER_API_KEY";

const PURPOSE: &str = "Lets Reviewer read your test invoices while it checks the totals";

const DESTINATION: &str = ".env.local";

const EXPECTED_PREFIX: &str = "kl_test_";

const PASTE_BLOCKED: &str = "Paste is blocked here, type the key or press Control V";

/// Reads the page's clipboard and sends its text, or nothing when the
/// browser refuses.
const READ_CLIPBOARD: &str = r#"
try {
  const text = await navigator.clipboard.readText();
  dioxus.send(text);
} catch {
  dioxus.send(null);
}
"#;

fn prefix_status_of(value: &str, expected_prefix: &str) -> PrefixStatus {
    if value.is_empty() {
        return PrefixStatus::Empty;
    }
    if value.starts_with(expected_prefix) {
        return PrefixStatus::Right;
    }
    if expected_prefix.starts_with(value) {
        return PrefixStatus::Typing;
    }
    PrefixStatus::Wrong
}

fn status_key_of(status: PrefixStatus) -> &'static str {
    match status {
        PrefixStatus::Empty => "empty",
        PrefixStatus::Typing => "typing",
        PrefixStatus::Right => "right",
        PrefixStatus::Wrong => "wrong",
    }
}

fn spoken_word_of(status: PrefixStatus, expected_prefix: &str) -> String {
    if status == PrefixStatus::Right {
        return "The prefix is right".to_string();
    }
    if status == PrefixStatus::Wrong {
        return format!("Wrong prefix, it should start with {expected_prefix}");
    }
    String::new()
}

fn save_state_of(phase: SecretPhase) -> MorphState {
    if phase == SecretPhase::Saving {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn view_of(phase: SecretPhase) -> &'static str {
    if phase == SecretPhase::Saved {
        return "saved";
    }
    "form"
}

fn input_type_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return "text";
    }
    "password"
}

fn reveal_label_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return "Hide the key";
    }
    "Show the key"
}

fn field_ring_of(status: PrefixStatus) -> &'static str {
    if status == PrefixStatus::Right {
        return "ring-success/50";
    }
    ""
}

fn masked_end_of(last_four: &str) -> String {
    format!("••••{last_four}")
}

/// The last characters of the key, all a saved card keeps.
fn last_four_of(secret: &str) -> String {
    let count = secret.chars().count();
    let skipped = count.saturating_sub(LAST_CHARACTERS);
    secret.chars().skip(skipped).collect()
}

fn is_savable_of(value: &str) -> bool {
    let status = prefix_status_of(value, EXPECTED_PREFIX);
    let is_right = status == PrefixStatus::Right;
    let is_long_enough = value.chars().count() >= MIN_LENGTH;
    is_right && is_long_enough
}

/// The text of the page's clipboard, or `None` when the browser refuses.
async fn read_clipboard() -> Option<String> {
    let mut reading = document::eval(READ_CLIPBOARD);
    let read = reading.recv::<Option<String>>().await;
    read.ok().flatten()
}

/// The check line of a wrong prefix: it shakes as it appears.
#[component]
fn WrongPrefix(expected_prefix: &'static str) -> Element {
    let shake = use_shake();
    rsx! {
        span {
            style: SHAKE_REST,
            class: "text-destructive-ink inline-flex items-center gap-1.5",
            "data-ndekoui-shake": shake.mark(),
            onmounted: move |event| shake.on_mounted(event),
            TriangleAlertIcon { class: "size-3.5 shrink-0" }
            span {
                "Wrong prefix, it should start with "
                code { class: "font-mono", "{expected_prefix}" }
            }
        }
    }
}

fn check_line_of(status: PrefixStatus, expected_prefix: &'static str) -> Element {
    match status {
        PrefixStatus::Right => rsx! {
            span { class: "text-success-foreground inline-flex items-center gap-1.5",
                DrawnCheck {
                    tone: DrawnCheckTone::Success,
                    entrance: DrawnCheckEntrance::Draw,
                    class: "size-4",
                }
                "Prefix is right"
            }
        },
        PrefixStatus::Wrong => rsx! {
            WrongPrefix { expected_prefix }
        },
        PrefixStatus::Typing => rsx! {
            span { class: "text-muted-foreground inline-flex items-center gap-1.5",
                CircleIcon { class: "size-3.5 shrink-0" }
                "Matching so far"
            }
        },
        PrefixStatus::Empty => rsx! {
            span { class: "text-muted-foreground inline-flex items-center gap-1.5",
                CircleDashedIcon { class: "size-3.5 shrink-0" }
                span {
                    "Should start with "
                    code { class: "font-mono", "{expected_prefix}" }
                }
            }
        },
    }
}

/// What the card shows: the form, or the saved line with the end of the
/// key it kept.
#[derive(Clone, Debug, PartialEq)]
enum SecretFace {
    Form,
    Saved(String),
}

fn face_key_of(face: &SecretFace) -> &'static str {
    match face {
        SecretFace::Form => "form",
        SecretFace::Saved(_) => "saved",
    }
}

fn face_of(phase: SecretPhase, last_four: String) -> SecretFace {
    if phase == SecretPhase::Saved {
        return SecretFace::Saved(last_four);
    }
    SecretFace::Form
}

/// The form: what the key is for, where it is saved, the field with its
/// prefix check, Paste and Save.
#[component]
fn SecretForm(
    value: String,
    on_value_change: EventHandler<String>,
    phase: SecretPhase,
    is_revealed: bool,
    pressed: Option<SecretRequestPress>,
    on_save: EventHandler<()>,
    on_toggle_reveal: EventHandler<()>,
    on_paste: EventHandler<()>,
    on_input_mounted: EventHandler<Rc<MountedData>>,
) -> Element {
    let input_id = use_id();
    let label_for = input_id.clone();
    let check_id = use_id();
    let status = prefix_status_of(&value, EXPECTED_PREFIX);
    let is_busy = phase == SecretPhase::Saving;
    let is_savable = is_savable_of(&value);
    let is_right = status == PrefixStatus::Right;
    let is_long_enough = value.chars().count() >= MIN_LENGTH;
    let needs_more = is_right && !is_long_enough;
    let is_wrong = status == PrefixStatus::Wrong;
    let ring = field_ring_of(status);
    let input_class = cn(&["pe-9 font-mono", ring]);
    let is_reveal_pressed = pressed == Some(SecretRequestPress::Reveal);
    let reveal_pressed = pressed_quiet_of(is_reveal_pressed);
    let reveal_class = cn(&[
        "text-muted-foreground absolute end-0.5 top-0.5 size-7",
        reveal_pressed,
    ]);
    let is_paste_pressed = pressed == Some(SecretRequestPress::Paste);
    let paste_class = pressed_quiet_of(is_paste_pressed);
    let is_save_pressed = pressed == Some(SecretRequestPress::Save);
    let save_class = pressed_solid_of(is_save_pressed);
    let save_from_key = move |event: KeyboardEvent| {
        let is_enter = event.key() == Key::Enter;
        let is_composing = event.is_composing();
        if is_enter && !is_composing {
            event.prevent_default();
            on_save.call(());
        }
    };
    rsx! {
        div { class: "flex flex-col gap-3.5 p-4",
            div { class: "flex items-start gap-3",
                span { class: "keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg",
                    KeyIcon { class: "size-4" }
                }
                div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    p { class: "truncate font-mono text-[13px] font-medium", "{NAME}" }
                    p { class: "text-muted-foreground text-xs leading-5", "{PURPOSE}" }
                }
            }
            p { class: "text-muted-foreground flex flex-wrap items-center gap-x-1.5 gap-y-1 text-xs",
                "Saved to"
                Badge { variant: BadgeVariant::Outline, class: "font-mono",
                    FileIcon {}
                    "{DESTINATION}"
                }
                "on this machine, never in the chat"
            }
            div { class: "flex flex-col gap-1.5",
                label { r#for: label_for, class: "text-xs font-medium", "Paste the key" }
                div { class: "flex items-start gap-2",
                    div { class: "relative min-w-0 flex-1",
                        Input {
                            id: input_id,
                            r#type: input_type_of(is_revealed),
                            value,
                            disabled: is_busy,
                            autocomplete: "off",
                            autocapitalize: "off",
                            "spellcheck": "false",
                            "data-1p-ignore": "",
                            "data-lpignore": "true",
                            "data-hand-off": "",
                            aria_invalid: "{is_wrong}",
                            aria_describedby: check_id.clone(),
                            on_value_change: move |text: String| on_value_change.call(text),
                            onkeydown: save_from_key,
                            onmounted: move |event: MountedEvent| on_input_mounted.call(event.data()),
                            class: input_class,
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: reveal_label_of(is_revealed),
                            aria_pressed: "{is_revealed}",
                            onclick: move |_| on_toggle_reveal.call(()),
                            class: reveal_class,
                            Swap { swap_key: is_revealed.to_string(),
                                if is_revealed {
                                    EyeOffIcon {}
                                }
                                if !is_revealed {
                                    EyeIcon {}
                                }
                            }
                        }
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Default,
                        disabled: is_busy,
                        onclick: move |_| on_paste.call(()),
                        class: paste_class,
                        FileInputIcon {}
                        "Paste"
                    }
                }
                p { id: check_id, class: "flex min-h-5 items-center text-xs",
                    Swap { swap_key: status_key_of(status), {check_line_of(status, EXPECTED_PREFIX)} }
                }
            }
            div { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                MorphButton {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    state: save_state_of(phase),
                    labels: MorphLabels::new("Save", "Saving", "Saved"),
                    disabled: !is_savable,
                    onclick: move |_| on_save.call(()),
                    class: save_class,
                }
                if needs_more {
                    p { class: "text-muted-foreground text-xs", "The key looks short, add the rest" }
                }
            }
        }
    }
}

/// One face of the card, fading in or out as the other takes its place.
#[component]
fn FaceRow(content: Element, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content}
        }
    }
}

/// A request for a secret key: the field checks its prefix as it is typed,
/// the key can be shown or pasted, and Save turns the card into one line
/// that keeps only the key's last four characters.
#[component]
fn SecretRequest(
    value: String,
    on_value_change: EventHandler<String>,
    /// Putting the card back to its first state: change this number.
    reset_token: u32,
    handle: SecretRequestHandle,
    pressed: Option<SecretRequestPress>,
    /// A demonstration is not read aloud.
    is_demonstrating: bool,
) -> Element {
    let mut phase = use_signal(|| SecretPhase::Editing);
    let mut is_revealed = use_signal(|| false);
    let mut last_four = use_signal(String::new);
    let mut notice = use_signal(String::new);
    let mut seen_token = use_signal(|| reset_token);
    let mut input = use_signal(|| None::<Rc<MountedData>>);
    let timeouts = use_timeouts();
    let view_name = view_of(phase()).to_string();
    let hand_off = use_focus_hand_off(view_name);
    use_effect(use_reactive!(|reset_token| {
        let seen = *seen_token.peek();
        if seen == reset_token {
            return;
        }
        seen_token.set(reset_token);
        timeouts.clear_all();
        phase.set(SecretPhase::Editing);
        is_revealed.set(false);
        last_four.set(String::new());
    }));
    let current_value = value.clone();
    let save = use_callback(move |_: ()| {
        let is_busy = *phase.peek() == SecretPhase::Saving;
        if is_busy {
            return;
        }
        let is_savable = is_savable_of(&current_value);
        if !is_savable {
            let warning = format!("Check the key first, it should start with {EXPECTED_PREFIX}");
            notice.set(warning);
            return;
        }
        let kept = last_four_of(&current_value);
        last_four.set(kept);
        is_revealed.set(false);
        phase.set(SecretPhase::Saving);
        let finish = move || {
            hand_off.mark_if_focus_inside();
            on_value_change.call(String::new());
            phase.set(SecretPhase::Saved);
            let saved = format!("Saved to {DESTINATION}");
            notice.set(saved);
        };
        timeouts.schedule(finish, SAVING_MS);
    });
    let replace = use_callback(move |_: ()| {
        hand_off.mark_if_focus_inside();
        on_value_change.call(String::new());
        last_four.set(String::new());
        phase.set(SecretPhase::Editing);
        notice.set("Paste the new key".to_string());
    });
    let toggle_reveal = use_callback(move |_: ()| is_revealed.toggle());
    let paste = use_callback(move |_: ()| {
        spawn(async move {
            let Some(text) = read_clipboard().await else {
                notice.set(PASTE_BLOCKED.to_string());
                return;
            };
            let pasted = text.trim().to_string();
            on_value_change.call(pasted);
            let Some(field) = input.peek().clone() else {
                return;
            };
            let _ = field.set_focus(true).await;
        });
    });
    let mut kept = handle.actions;
    kept.set(Some(SecretActions {
        save,
        replace,
        toggle_reveal,
    }));
    let face = face_of(phase(), last_four());
    let faces = use_swap(&face, face_key_of);
    let rows = faces.rows();
    let status = prefix_status_of(&value, EXPECTED_PREFIX);
    let spoken = spoken_word_of(status, EXPECTED_PREFIX);
    let spoken_status = spoken_unless(is_demonstrating, &spoken).to_string();
    let current_notice = notice();
    let spoken_notice = spoken_unless(is_demonstrating, &current_notice).to_string();
    let is_replace_pressed = pressed == Some(SecretRequestPress::Replace);
    let content_of = move |face: SecretFace| {
        let SecretFace::Saved(kept) = face else {
            return rsx! {
                SecretForm {
                    value: value.clone(),
                    on_value_change,
                    phase: phase(),
                    is_revealed: is_revealed(),
                    pressed,
                    on_save: save,
                    on_toggle_reveal: toggle_reveal,
                    on_paste: paste,
                    on_input_mounted: move |data: Rc<MountedData>| input.set(Some(data)),
                }
            };
        };
        let masked = masked_end_of(&kept);
        rsx! {
            SettledLine {
                icon: rsx! {
                    DrawnCheck { tone: DrawnCheckTone::Success, entrance: DrawnCheckEntrance::Draw }
                },
                action_label: "Replace",
                action_icon: rsx! {
                    PencilIcon {}
                },
                on_action: replace,
                is_action_pressed: is_replace_pressed,
                span { class: "text-muted-foreground", "Saved to " }
                code { class: "font-mono font-medium", "{DESTINATION}" }
                span { class: "text-muted-foreground", ", ending in " }
                code { class: "font-mono font-medium tabular-nums", "{masked}" }
            }
        }
    };
    rsx! {
        div {
            class: "surface-raised @container overflow-hidden rounded-xl",
            "data-ndekoui-hand-off": hand_off.mark(),
            onmounted: move |event| hand_off.on_mounted(event),
            AnimatedSize {
                for row in rows {
                    FaceRow {
                        key: "{row.key}",
                        content: content_of(row.item),
                        presence: row.presence,
                    }
                }
            }
            LiveRegion { message: spoken_status }
            LiveRegion { message: spoken_notice }
        }
    }
}

const FAKE_KEY: &str = "kl_test_not-a-real-key-9f3a";

const WRONG_START: &str = "pk_te";

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

fn resting_value_of(is_resting: bool) -> String {
    if is_resting {
        return FAKE_KEY.to_string();
    }
    String::new()
}

/// The card and its demonstration: a wrong start, the right key, a look at
/// it, and Save.
#[component]
fn SecretDemo(is_resting: bool) -> Element {
    let mut value = use_signal(|| resting_value_of(is_resting));
    let mut round = use_signal(|| 0_u32);
    let card = use_secret_request_handle();
    let (pressed, press) = use_press::<SecretRequestPress>();
    let reset_demo = move || {
        value.set(String::new());
        round += 1;
    };
    let wrong_typing = TypingOptions {
        start_after: 1400.0,
        character_ms: 150.0,
    };
    let key_typing = TypingOptions {
        start_after: 500.0,
        character_ms: 85.0,
    };
    let mut steps = typing_steps(WRONG_START, move |text| value.set(text), wrong_typing);
    steps.push(AutoplayStep::new(1700.0, move || value.set(String::new())));
    steps.extend(typing_steps(
        FAKE_KEY,
        move |text| value.set(text),
        key_typing,
    ));
    steps.extend([
        AutoplayStep::new(900.0, move || press.call(SecretRequestPress::Reveal)),
        AutoplayStep::new(PRESS_LEAD, move || card.toggle_reveal()),
        AutoplayStep::new(1700.0, move || press.call(SecretRequestPress::Reveal)),
        AutoplayStep::new(PRESS_LEAD, move || card.toggle_reveal()),
        AutoplayStep::new(700.0, move || press.call(SecretRequestPress::Save)),
        AutoplayStep::new(PRESS_LEAD, move || card.save()),
        AutoplayStep::new(3000.0, hold),
    ]);
    let options = AutoplayOptions::new()
        .loop_after(2000.0)
        .on_reset(reset_demo);
    let demo = use_autoplay(steps, options);
    let kept = use_kept_height();
    rsx! {
        div {
            class: "flex min-h-[16rem] w-full max-w-[28rem] flex-col",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            SecretRequest {
                value: value(),
                on_value_change: move |text: String| value.set(text),
                reset_token: round(),
                handle: card,
                pressed: pressed(),
                is_demonstrating: demo.is_autoplaying(),
            }
        }
    }
}

/// A request for a secret key whose prefix is checked as it is typed, kept
/// out of the chat and saved to a local file, then shown only by its last
/// four characters. Under reduced motion the card rests on a typed key.
#[component]
pub fn Review14() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_resting = should_reduce_motion();
    rsx! {
        SecretDemo { key: "{is_resting}", is_resting }
    }
}
