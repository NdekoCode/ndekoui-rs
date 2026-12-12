use js_sys::Reflect;
use leptos::attr::custom::custom_attribute;
use leptos::ev;
use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_leptos::icons::{
    CircleDashedIcon, CircleIcon, EyeIcon, EyeOffIcon, FileIcon, FileInputIcon, KeyIcon,
    PencilIcon, TriangleAlertIcon,
};
use ndekoui_leptos::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};
use wasm_bindgen_futures::JsFuture;
use web_sys::Clipboard;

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
#[derive(Clone, Copy)]
pub struct SecretRequestHandle {
    actions: StoredValue<Option<SecretActions>>,
}

impl Default for SecretRequestHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
        }
    }
}

impl SecretRequestHandle {
    pub fn save(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.save.run(());
    }

    pub fn replace(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.replace.run(());
    }

    pub fn toggle_reveal(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.toggle_reveal.run(());
    }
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

/// The text of the page's clipboard, or `None` when the browser refuses.
async fn read_clipboard() -> Option<String> {
    let navigator = window().navigator();
    let key = JsValue::from_str("clipboard");
    let found = Reflect::get(&navigator, &key).ok()?;
    let clipboard = found.dyn_into::<Clipboard>().ok()?;
    let promise = clipboard.read_text();
    let read = JsFuture::from(promise).await.ok()?;
    read.as_string()
}

/// The check line of a wrong prefix: it shakes as it appears.
#[component]
fn WrongPrefix(expected_prefix: &'static str) -> impl IntoView {
    let line = NodeRef::<Span>::new();
    use_shake(line);
    view! {
        <span
            node_ref=line
            style=SHAKE_REST
            class="text-destructive-ink inline-flex items-center gap-1.5"
        >
            <TriangleAlertIcon class="size-3.5 shrink-0" />
            <span>
                "Wrong prefix, it should start with "
                <code class="font-mono">{expected_prefix}</code>
            </span>
        </span>
    }
}

fn check_line_of(status: PrefixStatus, expected_prefix: &'static str) -> AnyView {
    match status {
        PrefixStatus::Right => view! {
            <span class="text-success-foreground inline-flex items-center gap-1.5">
                <DrawnCheck
                    tone=DrawnCheckTone::Success
                    entrance=DrawnCheckEntrance::Draw
                    class="size-4"
                />
                "Prefix is right"
            </span>
        }
        .into_any(),
        PrefixStatus::Wrong => view! { <WrongPrefix expected_prefix=expected_prefix /> }.into_any(),
        PrefixStatus::Typing => view! {
            <span class="text-muted-foreground inline-flex items-center gap-1.5">
                <CircleIcon class="size-3.5 shrink-0" />
                "Matching so far"
            </span>
        }
        .into_any(),
        PrefixStatus::Empty => view! {
            <span class="text-muted-foreground inline-flex items-center gap-1.5">
                <CircleDashedIcon class="size-3.5 shrink-0" />
                <span>
                    "Should start with " <code class="font-mono">{expected_prefix}</code>
                </span>
            </span>
        }
        .into_any(),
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
    value: Signal<String>,
    on_value_change: Callback<String>,
    phase: Signal<SecretPhase>,
    is_revealed: Signal<bool>,
    pressed: Signal<Option<SecretRequestPress>>,
    on_save: Callback<()>,
    on_toggle_reveal: Callback<()>,
    on_paste: Callback<()>,
    input_ref: NodeRef<leptos::html::Input>,
) -> impl IntoView {
    let input_id = use_id();
    let check_id = use_id();
    let status = Signal::derive(move || value.with(|key| prefix_status_of(key, EXPECTED_PREFIX)));
    let status_key = Signal::derive(move || status_key_of(status.get()).to_string());
    let is_busy = Signal::derive(move || phase.get() == SecretPhase::Saving);
    let is_savable = Signal::derive(move || {
        let is_right = status.get() == PrefixStatus::Right;
        let is_long_enough = value.with(|key| key.chars().count() >= MIN_LENGTH);
        is_right && is_long_enough
    });
    let needs_more = move || {
        let is_right = status.get() == PrefixStatus::Right;
        let is_long_enough = value.with(|key| key.chars().count() >= MIN_LENGTH);
        is_right && !is_long_enough
    };
    let is_not_savable = Signal::derive(move || !is_savable.get());
    let save_state = Signal::derive(move || save_state_of(phase.get()));
    let input_type = move || input_type_of(is_revealed.get());
    let invalid_text = move || {
        let is_wrong = status.get() == PrefixStatus::Wrong;
        is_wrong.to_string()
    };
    let input_class = Signal::derive(move || {
        let ring = field_ring_of(status.get());
        cn(&["pe-9 font-mono", ring])
    });
    let reveal_label = move || reveal_label_of(is_revealed.get());
    let revealed_text = move || is_revealed.get().to_string();
    let revealed_key = Signal::derive(move || is_revealed.get().to_string());
    let reveal_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(SecretRequestPress::Reveal);
        let pressed_class = pressed_quiet_of(is_pressed);
        cn(&[
            "text-muted-foreground absolute end-0.5 top-0.5 size-7",
            pressed_class,
        ])
    });
    let paste_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(SecretRequestPress::Paste);
        pressed_quiet_of(is_pressed).to_string()
    });
    let save_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(SecretRequestPress::Save);
        pressed_solid_of(is_pressed).to_string()
    });
    let save_from_key = move |event: ev::KeyboardEvent| {
        let is_enter = event.key() == "Enter";
        let is_composing = event.is_composing();
        if is_enter && !is_composing {
            event.prevent_default();
            on_save.run(());
        }
    };
    let toggle = Callback::new(move |_: ev::MouseEvent| on_toggle_reveal.run(()));
    let paste = Callback::new(move |_: ev::MouseEvent| on_paste.run(()));
    let save = Callback::new(move |_: ev::MouseEvent| on_save.run(()));
    let label_for = input_id.clone();
    let described_by = check_id.clone();
    view! {
        <div class="flex flex-col gap-3.5 p-4">
            <div class="flex items-start gap-3">
                <span class="keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg">
                    <KeyIcon class="size-4" />
                </span>
                <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <p class="truncate font-mono text-[13px] font-medium">{NAME}</p>
                    <p class="text-muted-foreground text-xs leading-5">{PURPOSE}</p>
                </div>
            </div>
            <p class="text-muted-foreground flex flex-wrap items-center gap-x-1.5 gap-y-1 text-xs">
                "Saved to"
                <Badge variant=BadgeVariant::Outline class="font-mono">
                    <FileIcon />
                    {DESTINATION}
                </Badge>
                "on this machine, never in the chat"
            </p>
            <div class="flex flex-col gap-1.5">
                <label for=label_for class="text-xs font-medium">
                    "Paste the key"
                </label>
                <div class="flex items-start gap-2">
                    <div class="relative min-w-0 flex-1">
                        <Input
                            node_ref=input_ref
                            id=input_id
                            value=value
                            disabled=is_busy
                            aria_describedby=described_by
                            on_value_change=on_value_change
                            class=input_class
                            attr:r#type=input_type
                            attr:autocomplete="off"
                            attr:autocapitalize="off"
                            attr:spellcheck="false"
                            attr:data-lpignore="true"
                            attr:data-hand-off=""
                            attr:aria-invalid=invalid_text
                            on:keydown={save_from_key}
                            {..custom_attribute("data-1p-ignore", "")}
                        />
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconSm
                            attr:aria-label=reveal_label
                            attr:aria-pressed=revealed_text
                            on_click=toggle
                            class=reveal_class
                        >
                            <Swap swap_key=revealed_key>
                                <Show when=move || is_revealed.get()>
                                    <EyeOffIcon />
                                </Show>
                                <Show when=move || !is_revealed.get()>
                                    <EyeIcon />
                                </Show>
                            </Swap>
                        </Button>
                    </div>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Default
                        disabled=is_busy
                        on_click=paste
                        class=paste_class
                    >
                        <FileInputIcon />
                        "Paste"
                    </Button>
                </div>
                <p id=check_id class="flex min-h-5 items-center text-xs">
                    <Swap swap_key=status_key>
                        {move || check_line_of(status.get(), EXPECTED_PREFIX)}
                    </Swap>
                </p>
            </div>
            <div class="flex flex-wrap items-center gap-x-3 gap-y-2">
                <MorphButton
                    r#type="button"
                    size=ButtonSize::Sm
                    state=save_state
                    labels=MorphLabels::new("Save", "Saving", "Saved")
                    disabled=is_not_savable
                    on_click=save
                    class=save_class
                />
                <Show when=needs_more>
                    <p class="text-muted-foreground text-xs">"The key looks short, add the rest"</p>
                </Show>
            </div>
        </div>
    }
}

/// The line a saved key leaves: where it went and how it ends.
fn saved_line_of(
    last_four: String,
    pressed: Signal<Option<SecretRequestPress>>,
    on_replace: Callback<()>,
) -> AnyView {
    let is_replace_pressed =
        Signal::derive(move || pressed.get() == Some(SecretRequestPress::Replace));
    let masked = masked_end_of(&last_four);
    view! {
        <SettledLine
            icon=|| view! { <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw /> }
            action_label="Replace"
            action_icon=|| view! { <PencilIcon /> }
            on_action=on_replace
            is_action_pressed=is_replace_pressed
        >
            <span class="text-muted-foreground">"Saved to "</span>
            <code class="font-mono font-medium">{DESTINATION}</code>
            <span class="text-muted-foreground">", ending in "</span>
            <code class="font-mono font-medium tabular-nums">{masked}</code>
        </SettledLine>
    }
    .into_any()
}

/// One face of the card, fading in or out as the other takes its place.
#[component]
fn FaceRow(presence: PresenceRow, children: Children) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            {children()}
        </div>
    }
}

/// A request for a secret key: the field checks its prefix as it is typed,
/// the key can be shown or pasted, and Save turns the card into one line
/// that keeps only the key's last four characters.
#[component]
fn SecretRequest(
    value: Signal<String>,
    on_value_change: Callback<String>,
    /// Putting the card back to its first state: change this number.
    reset_token: Signal<u32>,
    handle: SecretRequestHandle,
    pressed: Signal<Option<SecretRequestPress>>,
    /// A demonstration is not read aloud.
    is_demonstrating: Signal<bool>,
) -> impl IntoView {
    let phase = RwSignal::new(SecretPhase::Editing);
    let is_revealed = RwSignal::new(false);
    let last_four = RwSignal::new(String::new());
    let notice = RwSignal::new(String::new());
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let timeouts = use_timeouts();
    let view_name = Signal::derive(move || view_of(phase.get()).to_string());
    let hand_off = use_focus_hand_off(view_name);
    Effect::watch(
        move || reset_token.get(),
        move |_, _, _| {
            timeouts.clear_all();
            phase.set(SecretPhase::Editing);
            is_revealed.set(false);
            last_four.set(String::new());
        },
        false,
    );
    let save = Callback::new(move |_: ()| {
        let is_busy = phase.get_untracked() == SecretPhase::Saving;
        if is_busy {
            return;
        }
        let secret = value.get_untracked();
        let status = prefix_status_of(&secret, EXPECTED_PREFIX);
        let is_right = status == PrefixStatus::Right;
        let is_long_enough = secret.chars().count() >= MIN_LENGTH;
        let is_savable = is_right && is_long_enough;
        if !is_savable {
            let warning = format!("Check the key first, it should start with {EXPECTED_PREFIX}");
            notice.set(warning);
            return;
        }
        let kept = last_four_of(&secret);
        last_four.set(kept);
        is_revealed.set(false);
        phase.set(SecretPhase::Saving);
        let finish = move || {
            hand_off.mark_if_focus_inside();
            on_value_change.run(String::new());
            phase.set(SecretPhase::Saved);
            let saved = format!("Saved to {DESTINATION}");
            notice.set(saved);
        };
        timeouts.schedule(finish, SAVING_MS);
    });
    let replace = Callback::new(move |_: ()| {
        hand_off.mark_if_focus_inside();
        on_value_change.run(String::new());
        last_four.set(String::new());
        phase.set(SecretPhase::Editing);
        notice.set("Paste the new key".to_string());
    });
    let toggle_reveal = Callback::new(move |_: ()| is_revealed.update(|shown| *shown = !*shown));
    let paste = Callback::new(move |_: ()| {
        spawn_local(async move {
            let Some(text) = read_clipboard().await else {
                notice.set(PASTE_BLOCKED.to_string());
                return;
            };
            let pasted = text.trim().to_string();
            on_value_change.run(pasted);
            let Some(input) = input_ref.get_untracked() else {
                return;
            };
            let _ = input.focus();
        });
    });
    handle.actions.set_value(Some(SecretActions {
        save,
        replace,
        toggle_reveal,
    }));
    let face = Signal::derive(move || face_of(phase.get(), last_four.get()));
    let faces = use_swap(face, face_key_of);
    let spoken_status = Signal::derive(move || {
        let status = value.with(|key| prefix_status_of(key, EXPECTED_PREFIX));
        let spoken = spoken_word_of(status, EXPECTED_PREFIX);
        spoken_unless(is_demonstrating.get(), &spoken).to_string()
    });
    let spoken_notice = Signal::derive(move || {
        let current = notice.get();
        spoken_unless(is_demonstrating.get(), &current).to_string()
    });
    let content_of = move |face: SecretFace| {
        let SecretFace::Saved(kept) = face else {
            return view! {
                <SecretForm
                    value=value
                    on_value_change=on_value_change
                    phase=phase.into()
                    is_revealed=is_revealed.into()
                    pressed=pressed
                    on_save=save
                    on_toggle_reveal=toggle_reveal
                    on_paste=paste
                    input_ref=input_ref
                />
            }
            .into_any();
        };
        saved_line_of(kept, pressed, replace)
    };
    view! {
        <div node_ref=hand_off.root class="surface-raised @container overflow-hidden rounded-xl">
            <AnimatedSize>
                <For each=move || faces.rows() key=|row| row.key let:row>
                    <FaceRow presence=row.presence>{content_of(row.item.clone())}</FaceRow>
                </For>
            </AnimatedSize>
            <LiveRegion message=spoken_status />
            <LiveRegion message=spoken_notice />
        </div>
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
fn SecretDemo(is_resting: bool) -> impl IntoView {
    let value = RwSignal::new(resting_value_of(is_resting));
    let round = RwSignal::new(0_u32);
    let card = SecretRequestHandle::default();
    let (pressed, press) = use_press::<SecretRequestPress>();
    let write = Callback::new(move |text: String| value.set(text));
    let reset_demo = move || {
        value.set(String::new());
        round.update(|current| *current += 1);
    };
    let wrong_typing = TypingOptions {
        start_after: 1400.0,
        character_ms: 150.0,
    };
    let key_typing = TypingOptions {
        start_after: 500.0,
        character_ms: 85.0,
    };
    let mut steps = typing_steps(WRONG_START, write, wrong_typing);
    steps.push(AutoplayStep::new(1700.0, move || value.set(String::new())));
    steps.extend(typing_steps(FAKE_KEY, write, key_typing));
    steps.extend([
        AutoplayStep::new(900.0, move || press.run(SecretRequestPress::Reveal)),
        AutoplayStep::new(PRESS_LEAD, move || card.toggle_reveal()),
        AutoplayStep::new(1700.0, move || press.run(SecretRequestPress::Reveal)),
        AutoplayStep::new(PRESS_LEAD, move || card.toggle_reveal()),
        AutoplayStep::new(700.0, move || press.run(SecretRequestPress::Save)),
        AutoplayStep::new(PRESS_LEAD, move || card.save()),
        AutoplayStep::new(3000.0, hold),
    ]);
    let options = AutoplayOptions::new()
        .loop_after(2000.0)
        .on_reset(reset_demo);
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[16rem] w-full max-w-[28rem] flex-col">
            <SecretRequest
                value=value.into()
                on_value_change=write
                reset_token=round.into()
                handle=card
                pressed=pressed
                is_demonstrating=demo.is_autoplaying
            />
        </div>
    }
}

/// A request for a secret key whose prefix is checked as it is typed, kept
/// out of the chat and saved to a local file, then shown only by its last
/// four characters. Under reduced motion the card rests on a typed key.
#[component]
pub fn Review14() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    move || {
        let is_resting = should_reduce_motion.get();
        view! { <SecretDemo is_resting=is_resting /> }
    }
}
