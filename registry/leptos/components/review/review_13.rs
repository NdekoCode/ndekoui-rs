use std::collections::HashMap;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    LinkIcon, PencilIcon, RotateCcwIcon, TriangleAlertIcon, UndoIcon, XIcon,
};
use ndekoui_leptos::motion::{
    PresenceMotion, PresenceRow, Target, use_presence, use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::{fade_presence, spring_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::chip::Chip;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::parts::settled_line::SettledLine;
use super::parts::use_focus_hand_off::use_focus_hand_off;

/// How a field reads its value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldKind {
    #[default]
    Text,
    Amount,
}

/// One field the agent filled in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StagedField {
    pub id: &'static str,
    pub label: &'static str,
    /// What the agent filled in.
    pub value: &'static str,
    /// Where the agent found the value. It shows while the field is being
    /// edited.
    pub source: &'static str,
    pub kind: FieldKind,
    /// A unit shown after the value, such as a currency.
    pub suffix: Option<&'static str>,
    pub is_optional: bool,
    /// The field takes the whole row.
    pub is_wide: bool,
}

/// The values a person sees, by field id.
pub type StagedValues = HashMap<&'static str, String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StagedPhase {
    Editing,
    Approving,
    Confirmed,
    Done,
    Discarded,
}

/// The control a demonstration holds down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StagedActionPress {
    Approve,
    Discard,
    Undo,
    Restage,
}

#[derive(Clone, Copy)]
struct StagedActions {
    approve: Callback<()>,
    discard: Callback<()>,
    undo: Callback<()>,
    restage: Callback<()>,
}

/// Approves or discards from outside, for a demonstration or a shortcut of
/// the page.
#[derive(Clone, Copy)]
pub struct StagedActionHandle {
    actions: StoredValue<Option<StagedActions>>,
}

impl Default for StagedActionHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
        }
    }
}

impl StagedActionHandle {
    fn actions(&self) -> Option<StagedActions> {
        self.actions.get_value()
    }

    pub fn approve(&self) {
        let Some(actions) = self.actions() else {
            return;
        };
        actions.approve.run(());
    }

    pub fn discard(&self) {
        let Some(actions) = self.actions() else {
            return;
        };
        actions.discard.run(());
    }

    pub fn undo(&self) {
        let Some(actions) = self.actions() else {
            return;
        };
        actions.undo.run(());
    }

    pub fn restage(&self) {
        let Some(actions) = self.actions() else {
            return;
        };
        actions.restage.run(());
    }
}

const RUNNING_MS: u64 = 700;

const CONFIRMED_MS: u64 = 500;

const DISCARDED_TEXT: &str = "Discarded, nothing ran";

const STAGED_AGAIN: &str = "The action is staged again";

fn value_of(field: &StagedField, values: &StagedValues) -> String {
    let found = values.get(field.id);
    let Some(value) = found else {
        return field.value.to_string();
    };
    value.clone()
}

fn is_edited_field(field: &StagedField, values: &StagedValues) -> bool {
    let value = value_of(field, values);
    value != field.value
}

fn is_valid_amount(text: &str) -> bool {
    let parsed = text.parse::<f64>();
    let Ok(amount) = parsed else {
        return false;
    };
    amount.is_finite() && amount > 0.0
}

fn error_of(field: &StagedField, value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        if field.is_optional {
            return String::new();
        }
        return format!("{} is required", field.label);
    }
    let is_amount = field.kind == FieldKind::Amount;
    let is_bad_amount = is_amount && !is_valid_amount(trimmed);
    if is_bad_amount {
        return "Enter an amount above 0".to_string();
    }
    String::new()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StagedView {
    Form,
    Done,
    Discarded,
}

fn view_of(phase: StagedPhase) -> StagedView {
    match phase {
        StagedPhase::Done => StagedView::Done,
        StagedPhase::Discarded => StagedView::Discarded,
        _ => StagedView::Form,
    }
}

fn view_key_of(view: &StagedView) -> &'static str {
    match view {
        StagedView::Form => "form",
        StagedView::Done => "done",
        StagedView::Discarded => "discarded",
    }
}

fn approve_state_of(phase: StagedPhase) -> MorphState {
    match phase {
        StagedPhase::Approving => MorphState::Busy,
        StagedPhase::Confirmed => MorphState::Done,
        _ => MorphState::Idle,
    }
}

fn is_locked_phase(phase: StagedPhase) -> bool {
    let is_approving = phase == StagedPhase::Approving;
    let is_confirmed = phase == StagedPhase::Confirmed;
    is_approving || is_confirmed
}

/// "None edited", or the count that rolls its digits in place.
fn edited_words_of(count: usize, count_value: Signal<f64>) -> Vec<WordRollWord> {
    if count == 0 {
        return vec!["None".into(), "edited".into()];
    }
    let count_word = WordRollWord::node("count", count.to_string(), move || {
        view! { <MotionNumber value=count_value /> }
    });
    vec![count_word, "edited".into()]
}

fn edited_ring_of(is_edited: bool) -> &'static str {
    if is_edited {
        return "ring-primary/45";
    }
    ""
}

fn suffix_room_of(has_suffix: bool) -> &'static str {
    if has_suffix {
        return "pe-12";
    }
    ""
}

fn hidden_unless(is_shown: bool) -> &'static str {
    if is_shown {
        return "";
    }
    "hidden"
}

fn described_by_of(is_shown: bool, shows_error: bool, source_id: &str, error_id: &str) -> String {
    let mut ids = Vec::new();
    if is_shown {
        ids.push(source_id);
    }
    if shows_error {
        ids.push(error_id);
    }
    ids.join(" ")
}

fn hand_off_of(is_first: bool) -> Option<&'static str> {
    if is_first {
        return Some("");
    }
    None
}

fn wide_class_of(is_wide: bool) -> &'static str {
    if is_wide {
        return "@sm:col-span-2";
    }
    ""
}

const HIDDEN_CHIP: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.85),
    ..Target::NONE
};

const SHOWN_CHIP: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const HIDDEN_RESET: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const SHOWN_RESET: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

/// The Edited chip pops in and out on the spring.
fn chip_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let pop = spring_of(should_reduce_motion);
    PresenceMotion {
        initial: HIDDEN_CHIP,
        animate: SHOWN_CHIP,
        exit: HIDDEN_CHIP,
        transition: pop,
        delay: 0.0,
        exit_transition: pop,
        exit_delay: 0.0,
    }
}

/// Reset fades in and out on the spring.
fn reset_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let pop = spring_of(should_reduce_motion);
    PresenceMotion {
        initial: HIDDEN_RESET,
        animate: SHOWN_RESET,
        exit: HIDDEN_RESET,
        transition: pop,
        delay: 0.0,
        exit_transition: pop,
        exit_delay: 0.0,
    }
}

fn invalid_text_of(shows_error: bool) -> &'static str {
    if shows_error {
        return "true";
    }
    "false"
}

/// One field: its label, the Edited chip and Reset once it changed, the
/// value, what is wrong with it, and where the agent found it.
#[component]
fn FieldRow(
    field: StagedField,
    value: Signal<String>,
    agent_name: &'static str,
    is_first: bool,
    is_shown: Signal<bool>,
    is_locked: Signal<bool>,
    on_value_change: Callback<(&'static str, String)>,
    on_activate: Callback<&'static str>,
    on_deactivate: Callback<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let input_id = use_id();
    let source_id = use_id();
    let error_id = use_id();
    let is_edited = Signal::derive(move || value.with(|current| current != field.value));
    let error = Signal::derive(move || value.with(|current| error_of(&field, current)));
    let shows_error = Signal::derive(move || {
        let has_error = error.with(|text| !text.is_empty());
        has_error && !is_shown.get()
    });
    let has_suffix = field.suffix.is_some();
    let listed_source = source_id.clone();
    let listed_error = error_id.clone();
    let described_by = Signal::derive(move || {
        described_by_of(
            is_shown.get(),
            shows_error.get(),
            &listed_source,
            &listed_error,
        )
    });
    let shows_reset = Signal::derive(move || {
        let is_open = !is_locked.get();
        is_edited.get() && is_open
    });
    let chip_motion = Signal::derive(move || chip_motion_of(should_reduce_motion.get()));
    let reset_motion = Signal::derive(move || reset_motion_of(should_reduce_motion.get()));
    let chip = use_presence(is_edited, chip_motion);
    let reset_presence = use_presence(shows_reset, reset_motion);
    let change = Callback::new(move |text: String| on_value_change.run((field.id, text)));
    let reset = Callback::new(move |_: ev::MouseEvent| {
        on_value_change.run((field.id, field.value.to_string()));
    });
    let reset_from_key = move |event: ev::KeyboardEvent| {
        let is_escape = event.key() == "Escape";
        let can_reset = is_escape && is_edited.get_untracked();
        if !can_reset {
            return;
        }
        event.prevent_default();
        on_value_change.run((field.id, field.value.to_string()));
    };
    let input_class = Signal::derive(move || {
        let ring = edited_ring_of(is_edited.get());
        let room = suffix_room_of(has_suffix);
        cn(&[
            "transition-[color,box-shadow,border-color,background-color]",
            ring,
            room,
        ])
    });
    let error_class = move || {
        let hidden = hidden_unless(shows_error.get());
        cn(&[
            "text-destructive-ink flex items-center gap-1 pt-1.5 text-xs",
            hidden,
        ])
    };
    let invalid_text = move || invalid_text_of(shows_error.get());
    // React renders no text for an empty error.
    let shown_error = move || {
        let text = error.get();
        let has_text = !text.is_empty();
        has_text.then_some(text)
    };
    let reset_label = format!("Reset {} to {}", field.label, field.value);
    let row_class = cn(&["flex min-w-0 flex-col", wide_class_of(field.is_wide)]);
    let suffix = field.suffix.map(|unit| {
        view! {
            <span
                aria-hidden="true"
                class="text-muted-foreground pointer-events-none absolute inset-y-0 end-2.5 flex items-center text-xs"
            >
                {unit}
            </span>
        }
    });
    view! {
        <div class=row_class>
            <div class="flex h-6 items-center justify-between gap-2 pb-1.5">
                <label for=input_id.clone() class="text-xs font-medium">
                    {field.label}
                </label>
                <span class="flex items-center gap-1">
                    <Show when=move || chip.is_mounted()>
                        <span style=move || chip.style() node_ref=chip.node()>
                            <Chip color="var(--primary)">
                                <PencilIcon />
                                "Edited"
                            </Chip>
                        </span>
                    </Show>
                    <Show when=move || reset_presence.is_mounted()>
                        <span style=move || reset_presence.style() node_ref=reset_presence.node()>
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::Sm
                                on_click=reset
                                attr:aria-label=reset_label.clone()
                                class="text-muted-foreground h-5 px-1.5"
                            >
                                <RotateCcwIcon class="size-3" />
                                "Reset"
                            </Button>
                        </span>
                    </Show>
                </span>
            </div>
            <div class="relative">
                <Input
                    id=input_id
                    value=value
                    disabled=is_locked
                    aria_describedby=described_by
                    on_value_change=change
                    class=input_class
                    attr:autocomplete="off"
                    attr:aria-invalid=invalid_text
                    attr:data-hand-off=hand_off_of(is_first)
                    on:focus=move |_| on_activate.run(field.id)
                    on:blur=move |_| on_deactivate.run(field.id)
                    on:keydown=reset_from_key
                />
                {suffix}
            </div>
            <p id=error_id class=error_class>
                {shown_error}
            </p>
            <Fold open=is_shown id=source_id>
                <div class="text-muted-foreground flex flex-col gap-0.5 pt-1.5 text-xs leading-5">
                    <p class="flex items-start gap-1.5">
                        <LinkIcon class="mt-0.5 size-3.5 shrink-0" />
                        {field.source}
                    </p>
                    <Show when=move || is_edited.get()>
                        <p class="ps-5">
                            {agent_name} " wrote " <span class="tabular-nums">{field.value}</span>
                        </p>
                    </Show>
                </div>
            </Fold>
        </div>
    }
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

/// The agent that staged the action.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StagedAgent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

fn has_errors_in(fields: &[StagedField], values: &StagedValues) -> bool {
    fields.iter().any(|field| {
        let value = value_of(field, values);
        let error = error_of(field, &value);
        !error.is_empty()
    })
}

fn edited_count_in(fields: &[StagedField], values: &StagedValues) -> usize {
    fields
        .iter()
        .filter(|field| is_edited_field(field, values))
        .count()
}

/// An action an agent staged from the conversation: every value it filled
/// in, where it found each one, and edits marked until a person approves
/// or discards it.
#[component]
fn StagedAction(
    agent: StagedAgent,
    /// What will run once it is approved: "Create a refund".
    title: &'static str,
    fields: Vec<StagedField>,
    values: Signal<StagedValues>,
    on_value_change: Callback<(&'static str, String)>,
    /// The line shown once it ran, built from the values that were
    /// approved.
    describe_result: fn(&StagedValues) -> String,
    /// Shows the source of this field as if it had focus, for a
    /// demonstration that points at it.
    pointed_id: Signal<Option<&'static str>>,
    /// Putting the card back to its first state: change this number.
    reset_token: Signal<u32>,
    handle: StagedActionHandle,
    pressed: Signal<Option<StagedActionPress>>,
    /// A demonstration is not read aloud.
    is_demonstrating: Signal<bool>,
) -> impl IntoView {
    let fields = StoredValue::new(fields);
    let phase = RwSignal::new(StagedPhase::Editing);
    let active_id = RwSignal::new(None::<&'static str>);
    let approved_values = RwSignal::new(StagedValues::new());
    let notice = RwSignal::new(String::new());
    let timeouts = use_timeouts();
    let view = Memo::new(move |_| view_of(phase.get()));
    let view_key = Signal::derive(move || view_key_of(&view.get()).to_string());
    let hand_off = use_focus_hand_off(view_key);
    let shown_id = Signal::derive(move || active_id.get().or(pointed_id.get()));
    let is_locked = Signal::derive(move || is_locked_phase(phase.get()));
    let edited_count = Memo::new(move |_| {
        let current = values.get();
        fields.with_value(|all| edited_count_in(all, &current))
    });
    let count_value = Signal::derive(move || edited_count.get() as f64);
    let edited_words = Signal::derive(move || edited_words_of(edited_count.get(), count_value));
    let has_errors = Memo::new(move |_| {
        let current = values.get();
        fields.with_value(|all| has_errors_in(all, &current))
    });
    Effect::watch(
        move || reset_token.get(),
        move |_, _, _| {
            timeouts.clear_all();
            phase.set(StagedPhase::Editing);
            active_id.set(None);
        },
        false,
    );
    let approve = Callback::new(move |()| {
        let is_editing = phase.get_untracked() == StagedPhase::Editing;
        if !is_editing {
            return;
        }
        if has_errors.get_untracked() {
            notice.set("Fix the fields marked as missing first".to_string());
            return;
        }
        let approved = values.get_untracked();
        approved_values.set(approved.clone());
        active_id.set(None);
        phase.set(StagedPhase::Approving);
        timeouts.schedule(move || phase.set(StagedPhase::Confirmed), RUNNING_MS);
        let finish = move || {
            hand_off.mark_if_focus_inside();
            phase.set(StagedPhase::Done);
            notice.set(describe_result(&approved));
        };
        timeouts.schedule(finish, RUNNING_MS + CONFIRMED_MS);
    });
    let discard = Callback::new(move |()| {
        let is_editing = phase.get_untracked() == StagedPhase::Editing;
        if !is_editing {
            return;
        }
        hand_off.mark_if_focus_inside();
        active_id.set(None);
        phase.set(StagedPhase::Discarded);
        notice.set(DISCARDED_TEXT.to_string());
    });
    let undo = Callback::new(move |()| {
        hand_off.mark_if_focus_inside();
        phase.set(StagedPhase::Editing);
        notice.set(STAGED_AGAIN.to_string());
    });
    let restage = Callback::new(move |()| {
        hand_off.mark_if_focus_inside();
        let originals = fields.get_value();
        for field in originals {
            on_value_change.run((field.id, field.value.to_string()));
        }
        phase.set(StagedPhase::Editing);
        notice.set(STAGED_AGAIN.to_string());
    });
    let activate = Callback::new(move |field_id: &'static str| active_id.set(Some(field_id)));
    let deactivate = Callback::new(move |field_id: &'static str| {
        let is_active = active_id.get_untracked() == Some(field_id);
        if is_active {
            active_id.set(None);
        }
        let found = fields.with_value(|all| all.iter().find(|entry| entry.id == field_id).copied());
        let Some(field) = found else {
            return;
        };
        let value = values.with_untracked(|current| value_of(&field, current));
        let error = error_of(&field, &value);
        if !error.is_empty() {
            notice.set(error);
        }
    });
    handle.actions.set_value(Some(StagedActions {
        approve,
        discard,
        undo,
        restage,
    }));
    let faces = use_swap(view, view_key_of);
    let is_restage_pressed =
        Signal::derive(move || pressed.get() == Some(StagedActionPress::Restage));
    let is_undo_pressed = Signal::derive(move || pressed.get() == Some(StagedActionPress::Undo));
    let approve_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(StagedActionPress::Approve);
        pressed_solid_of(is_pressed).to_string()
    });
    let discard_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(StagedActionPress::Discard);
        pressed_quiet_of(is_pressed).to_string()
    });
    let approve_state = Signal::derive(move || approve_state_of(phase.get()));
    let press_approve = Callback::new(move |_: ev::MouseEvent| approve.run(()));
    let press_discard = Callback::new(move |_: ev::MouseEvent| discard.run(()));
    let has_errors_signal: Signal<bool> = has_errors.into();
    let agent_color = series_color_of(agent.series);
    let content_of = move |face: StagedView| match face {
        StagedView::Done => {
            let result = move || approved_values.with(describe_result);
            view! {
                <SettledLine
                    icon=|| view! { <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw /> }
                    action_label="Stage again"
                    action_icon=|| view! { <RotateCcwIcon /> }
                    on_action=restage
                    is_action_pressed=is_restage_pressed
                >
                    <span class="font-medium">{result}</span>
                </SettledLine>
            }
            .into_any()
        }
        StagedView::Discarded => view! {
            <SettledLine
                icon=|| view! { <XIcon class="text-muted-foreground size-4" /> }
                action_label="Undo"
                action_icon=|| view! { <UndoIcon /> }
                on_action=undo
                is_action_pressed=is_undo_pressed
            >
                <span class="text-muted-foreground">{DISCARDED_TEXT}</span>
            </SettledLine>
        }
        .into_any(),
        StagedView::Form => {
            let rows = fields.with_value(|all| {
                all.iter()
                    .copied()
                    .enumerate()
                    .map(|(index, field)| {
                        let value = Signal::derive(move || {
                            values.with(|current| value_of(&field, current))
                        });
                        let is_shown = Signal::derive(move || shown_id.get() == Some(field.id));
                        view! {
                            <FieldRow
                                field=field
                                value=value
                                agent_name=agent.name
                                is_first=index == 0
                                is_shown=is_shown
                                is_locked=is_locked
                                on_value_change=on_value_change
                                on_activate=activate
                                on_deactivate=deactivate
                            />
                        }
                    })
                    .collect_view()
            });
            let hint = move || {
                if has_errors.get() {
                    return view! {
                        <p class="text-warning-foreground flex items-center gap-1.5 text-xs">
                            <TriangleAlertIcon class="size-3.5" />
                            "Fill the empty fields to approve"
                        </p>
                    }
                    .into_any();
                }
                view! {
                    <p class="text-muted-foreground hidden text-xs @md:block">"Nothing runs until you approve"</p>
                }
                .into_any()
            };
            view! {
                <div class="flex flex-col gap-3.5 p-4">
                    <div class="flex items-center justify-between gap-3">
                        <span class="text-muted-foreground flex min-w-0 items-center gap-2 text-xs">
                            <MeshTile seed=agent.name color=agent_color />
                            <span class="min-w-0 truncate">
                                <span class="text-foreground font-medium">{agent.name}</span>
                                " staged this from the conversation"
                            </span>
                        </span>
                        <span class="text-muted-foreground shrink-0 text-xs">
                            <WordRoll words=edited_words />
                        </span>
                    </div>
                    <p class="text-sm font-medium text-balance">{title}</p>
                    <div class="grid grid-cols-1 gap-x-3 gap-y-3 @sm:grid-cols-2">{rows}</div>
                    <div class="flex flex-wrap items-center gap-2">
                        <MorphButton
                            r#type="button"
                            size=ButtonSize::Sm
                            state=approve_state
                            labels=MorphLabels::new("Approve", "Running", "Done")
                            disabled=has_errors_signal
                            on_click=press_approve
                            class=approve_class
                        />
                        <Button
                            r#type="button"
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Outline
                            disabled=is_locked
                            on_click=press_discard
                            class=discard_class
                        >
                            "Discard"
                        </Button>
                        {hint}
                    </div>
                </div>
            }
            .into_any()
        }
    };
    let message = Signal::derive(move || {
        let current = notice.get();
        spoken_unless(is_demonstrating.get(), &current).to_string()
    });
    view! {
        <div node_ref=hand_off.root class="surface-raised @container overflow-hidden rounded-xl">
            <AnimatedSize>
                <For each=move || faces.rows() key=|row| row.key let:row>
                    <FaceRow presence=row.presence>{content_of(row.item)}</FaceRow>
                </For>
            </AnimatedSize>
            <LiveRegion message=message />
        </div>
    }
}

const PLANNER: StagedAgent = StagedAgent {
    name: "Planner",
    series: SeriesSlot::One,
};

const fn text_field(
    id: &'static str,
    label: &'static str,
    value: &'static str,
    source: &'static str,
) -> StagedField {
    StagedField {
        id,
        label,
        value,
        source,
        kind: FieldKind::Text,
        suffix: None,
        is_optional: false,
        is_wide: false,
    }
}

const FIELDS: [StagedField; 4] = [
    text_field(
        "order",
        "Order",
        "ORD-48217",
        "Your message at 14:02 names this order",
    ),
    text_field(
        "customer",
        "Customer",
        "Grace Mbuyi",
        "The customer on order ORD-48217",
    ),
    StagedField {
        kind: FieldKind::Amount,
        suffix: Some("EUR"),
        ..text_field(
            "amount",
            "Amount",
            "48.00",
            "Price of the cracked item, line 2 of the order",
        )
    },
    text_field(
        "reason",
        "Reason",
        "Item arrived damaged",
        "Customer email of 12 November",
    ),
];

const EDITED_AMOUNT: &str = "36.00";

fn original_values() -> StagedValues {
    FIELDS
        .iter()
        .map(|field| (field.id, field.value.to_string()))
        .collect()
}

fn initial_values_of(is_resting: bool) -> StagedValues {
    let mut values = original_values();
    if is_resting {
        values.insert("amount", EDITED_AMOUNT.to_string());
    }
    values
}

fn initial_pointed_of(is_resting: bool) -> Option<&'static str> {
    if is_resting {
        return Some("amount");
    }
    None
}

fn describe_refund(values: &StagedValues) -> String {
    let amount = values.get("amount").cloned().unwrap_or_default();
    let customer = values.get("customer").cloned().unwrap_or_default();
    format!("Refund created: {amount} EUR to {customer}")
}

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

/// The card and its demonstration: the amount is pointed at, lowered to
/// 36.00, and the refund approved.
#[component]
fn StagedDemo(is_resting: bool) -> impl IntoView {
    let values = RwSignal::new(initial_values_of(is_resting));
    let pointed_id = RwSignal::new(initial_pointed_of(is_resting));
    let round = RwSignal::new(0_u32);
    let card = StagedActionHandle::default();
    let (pressed, press) = use_press::<StagedActionPress>();
    let change_value = Callback::new(move |(field_id, value): (&'static str, String)| {
        values.update(|current| {
            current.insert(field_id, value);
        });
    });
    let type_amount = Callback::new(move |typed: String| change_value.run(("amount", typed)));
    let reset_demo = move || {
        values.set(original_values());
        pointed_id.set(None);
        round.update(|current| *current += 1);
    };
    let typing = TypingOptions {
        start_after: 1100.0,
        character_ms: 130.0,
    };
    let mut steps = vec![AutoplayStep::new(1500.0, move || {
        pointed_id.set(Some("amount"))
    })];
    steps.extend(typing_steps(EDITED_AMOUNT, type_amount, typing));
    steps.extend([
        AutoplayStep::new(1500.0, move || press.run(StagedActionPress::Approve)),
        AutoplayStep::new(PRESS_LEAD, move || pointed_id.set(None)),
        AutoplayStep::new(0.0, move || card.approve()),
        AutoplayStep::new(3600.0, hold),
    ]);
    let options = AutoplayOptions::new()
        .loop_after(2000.0)
        .on_reset(reset_demo);
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[23rem] w-full max-w-[30rem] flex-col gap-2">
            <StagedAction
                agent=PLANNER
                title="Create a refund"
                fields=FIELDS.to_vec()
                values=values.into()
                on_value_change=change_value
                describe_result=describe_refund
                pointed_id=pointed_id.into()
                reset_token=round.into()
                handle=card
                pressed=pressed
                is_demonstrating=demo.is_autoplaying
            />
            <p class="text-muted-foreground px-1 text-xs">"Illustrative refund on sample data"</p>
        </div>
    }
}

/// An action an agent staged from the conversation, each value with where
/// it came from, edits marked with a way back, and nothing run until a
/// person approves. Under reduced motion it rests on the edited amount.
#[component]
pub fn Review13() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    move || {
        let is_resting = should_reduce_motion.get();
        view! { <StagedDemo is_resting=is_resting /> }
    }
}
