use std::collections::HashMap;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    LinkIcon, PencilIcon, RotateCcwIcon, TriangleAlertIcon, UndoIcon, XIcon,
};
use ndekoui_dioxus::motion::{
    PresenceMotion, PresenceRow, Target, use_presence, use_row_presence, use_swap,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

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
#[derive(Clone, Copy, PartialEq)]
pub struct StagedActionHandle {
    actions: CopyValue<Option<StagedActions>>,
}

impl StagedActionHandle {
    fn actions(&self) -> Option<StagedActions> {
        self.actions.cloned()
    }

    pub fn approve(&self) {
        let Some(actions) = self.actions() else {
            return;
        };
        actions.approve.call(());
    }

    pub fn discard(&self) {
        let Some(actions) = self.actions() else {
            return;
        };
        actions.discard.call(());
    }

    pub fn undo(&self) {
        let Some(actions) = self.actions() else {
            return;
        };
        actions.undo.call(());
    }

    pub fn restage(&self) {
        let Some(actions) = self.actions() else {
            return;
        };
        actions.restage.call(());
    }
}

/// A handle for a staged action, kept for the life of the component.
fn use_staged_action_handle() -> StagedActionHandle {
    let actions = use_hook(|| CopyValue::new(None));
    StagedActionHandle { actions }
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

/// "None edited", or the count that rolls its digits in place.
fn edited_words_of(count: usize) -> Vec<WordRollWord> {
    if count == 0 {
        return vec!["None".into(), "edited".into()];
    }
    let value = count as f64;
    let count_word = WordRollWord::node(
        "count",
        count.to_string(),
        rsx! {
            MotionNumber { value }
        },
    );
    vec![count_word, "edited".into()]
}

/// One field: its label, the Edited chip and Reset once it changed, the
/// value, what is wrong with it, and where the agent found it.
#[component]
fn FieldRow(
    field: StagedField,
    value: String,
    agent_name: &'static str,
    is_first: bool,
    is_shown: bool,
    is_locked: bool,
    on_value_change: EventHandler<(&'static str, String)>,
    on_activate: EventHandler<&'static str>,
    on_deactivate: EventHandler<&'static str>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let input_id = use_id();
    let source_id = use_id();
    let error_id = use_id();
    let is_edited = value != field.value;
    let error = error_of(&field, &value);
    let has_error = !error.is_empty();
    let shows_error = has_error && !is_shown;
    let has_suffix = field.suffix.is_some();
    let described_by = described_by_of(is_shown, shows_error, &source_id, &error_id);
    let is_open = !is_locked;
    let shows_reset = is_edited && is_open;
    let reduces = should_reduce_motion();
    let chip = use_presence(is_edited, chip_motion_of(reduces));
    let reset_presence = use_presence(shows_reset, reset_motion_of(reduces));
    let reset_from_key = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        let can_reset = is_escape && is_edited;
        if !can_reset {
            return;
        }
        event.prevent_default();
        on_value_change.call((field.id, field.value.to_string()));
    };
    let ring = edited_ring_of(is_edited);
    let room = suffix_room_of(has_suffix);
    let input_class = cn(&[
        "transition-[color,box-shadow,border-color,background-color]",
        ring,
        room,
    ]);
    let hidden = hidden_unless(shows_error);
    let error_class = cn(&[
        "text-destructive-ink flex items-center gap-1 pt-1.5 text-xs",
        hidden,
    ]);
    let invalid_text = invalid_text_of(shows_error);
    let reset_label = format!("Reset {} to {}", field.label, field.value);
    let row_class = cn(&["flex min-w-0 flex-col", wide_class_of(field.is_wide)]);
    let label_for = input_id.clone();
    rsx! {
        div { class: row_class,
            div { class: "flex h-6 items-center justify-between gap-2 pb-1.5",
                label { r#for: label_for, class: "text-xs font-medium", "{field.label}" }
                span { class: "flex items-center gap-1",
                    if chip.is_mounted() {
                        span {
                            style: chip.style(),
                            "data-ndekoui-presence": chip.mark(),
                            onmounted: move |event| chip.on_mounted(event),
                            Chip { color: "var(--primary)",
                                PencilIcon {}
                                "Edited"
                            }
                        }
                    }
                    if reset_presence.is_mounted() {
                        span {
                            style: reset_presence.style(),
                            "data-ndekoui-presence": reset_presence.mark(),
                            onmounted: move |event| reset_presence.on_mounted(event),
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                onclick: move |_| on_value_change.call((field.id, field.value.to_string())),
                                aria_label: reset_label,
                                class: "text-muted-foreground h-5 px-1.5",
                                RotateCcwIcon { class: "size-3" }
                                "Reset"
                            }
                        }
                    }
                }
            }
            div { class: "relative",
                Input {
                    id: input_id,
                    value,
                    disabled: is_locked,
                    autocomplete: "off",
                    aria_invalid: invalid_text,
                    aria_describedby: described_by,
                    "data-hand-off": hand_off_of(is_first),
                    on_value_change: move |text: String| on_value_change.call((field.id, text)),
                    onfocus: move |_| on_activate.call(field.id),
                    onblur: move |_| on_deactivate.call(field.id),
                    onkeydown: reset_from_key,
                    class: input_class,
                }
                if let Some(unit) = field.suffix {
                    span {
                        "aria-hidden": "true",
                        class: "text-muted-foreground pointer-events-none absolute inset-y-0 end-2.5 flex items-center text-xs",
                        "{unit}"
                    }
                }
            }
            p { id: error_id, class: error_class, "{error}" }
            Fold { open: is_shown, id: source_id,
                div { class: "text-muted-foreground flex flex-col gap-0.5 pt-1.5 text-xs leading-5",
                    p { class: "flex items-start gap-1.5",
                        LinkIcon { class: "mt-0.5 size-3.5 shrink-0" }
                        "{field.source}"
                    }
                    if is_edited {
                        p { class: "ps-5",
                            "{agent_name} wrote "
                            span { class: "tabular-nums", "{field.value}" }
                        }
                    }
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
    values: StagedValues,
    on_value_change: EventHandler<(&'static str, String)>,
    /// The line shown once it ran, built from the values that were
    /// approved.
    describe_result: Callback<StagedValues, String>,
    /// Shows the source of this field as if it had focus, for a
    /// demonstration that points at it.
    pointed_id: Option<&'static str>,
    /// Putting the card back to its first state: change this number.
    reset_token: u32,
    handle: StagedActionHandle,
    pressed: Option<StagedActionPress>,
    /// A demonstration is not read aloud.
    is_demonstrating: bool,
) -> Element {
    let mut phase = use_signal(|| StagedPhase::Editing);
    let mut active_id = use_signal(|| None::<&'static str>);
    let mut approved_values = use_signal(StagedValues::new);
    let mut notice = use_signal(String::new);
    let mut seen_token = use_signal(|| reset_token);
    let timeouts = use_timeouts();
    let view = view_of(phase());
    let view_key = view_key_of(&view).to_string();
    let hand_off = use_focus_hand_off(view_key);
    let shown_id = active_id().or(pointed_id);
    let is_locked = is_locked_phase(phase());
    let edited_count = edited_count_in(&fields, &values);
    let edited_words = edited_words_of(edited_count);
    let has_errors = has_errors_in(&fields, &values);
    use_effect(use_reactive!(|reset_token| {
        let seen = *seen_token.peek();
        if seen == reset_token {
            return;
        }
        seen_token.set(reset_token);
        timeouts.clear_all();
        phase.set(StagedPhase::Editing);
        active_id.set(None);
    }));
    let approved_now = values.clone();
    let approve = use_callback(move |_: ()| {
        let is_editing = *phase.peek() == StagedPhase::Editing;
        if !is_editing {
            return;
        }
        if has_errors {
            notice.set("Fix the fields marked as missing first".to_string());
            return;
        }
        let approved = approved_now.clone();
        approved_values.set(approved.clone());
        active_id.set(None);
        phase.set(StagedPhase::Approving);
        timeouts.schedule(move || phase.set(StagedPhase::Confirmed), RUNNING_MS);
        let finish = move || {
            hand_off.mark_if_focus_inside();
            phase.set(StagedPhase::Done);
            let result = describe_result.call(approved);
            notice.set(result);
        };
        timeouts.schedule(finish, RUNNING_MS + CONFIRMED_MS);
    });
    let discard = use_callback(move |_: ()| {
        let is_editing = *phase.peek() == StagedPhase::Editing;
        if !is_editing {
            return;
        }
        hand_off.mark_if_focus_inside();
        active_id.set(None);
        phase.set(StagedPhase::Discarded);
        notice.set(DISCARDED_TEXT.to_string());
    });
    let undo = use_callback(move |_: ()| {
        hand_off.mark_if_focus_inside();
        phase.set(StagedPhase::Editing);
        notice.set(STAGED_AGAIN.to_string());
    });
    let originals = fields.clone();
    let restage = use_callback(move |_: ()| {
        hand_off.mark_if_focus_inside();
        for field in &originals {
            on_value_change.call((field.id, field.value.to_string()));
        }
        phase.set(StagedPhase::Editing);
        notice.set(STAGED_AGAIN.to_string());
    });
    let activate = move |field_id: &'static str| active_id.set(Some(field_id));
    let checked_fields = fields.clone();
    let checked_values = values.clone();
    let deactivate = use_callback(move |field_id: &'static str| {
        let is_active = *active_id.peek() == Some(field_id);
        if is_active {
            active_id.set(None);
        }
        let found = checked_fields.iter().find(|entry| entry.id == field_id);
        let Some(field) = found else {
            return;
        };
        let value = value_of(field, &checked_values);
        let error = error_of(field, &value);
        if !error.is_empty() {
            notice.set(error);
        }
    });
    let mut kept = handle.actions;
    kept.set(Some(StagedActions {
        approve,
        discard,
        undo,
        restage,
    }));
    let faces = use_swap(&view, view_key_of);
    let rows = faces.rows();
    let is_restage_pressed = pressed == Some(StagedActionPress::Restage);
    let is_undo_pressed = pressed == Some(StagedActionPress::Undo);
    let is_approve_pressed = pressed == Some(StagedActionPress::Approve);
    let approve_class = pressed_solid_of(is_approve_pressed);
    let is_discard_pressed = pressed == Some(StagedActionPress::Discard);
    let discard_class = pressed_quiet_of(is_discard_pressed);
    let approve_state = approve_state_of(phase());
    let approve_labels = MorphLabels::new("Approve", "Running", "Done");
    let agent_color = series_color_of(agent.series);
    let shown_values = approved_values();
    let result = describe_result.call(shown_values);
    let current_notice = notice();
    let message = spoken_unless(is_demonstrating, &current_notice).to_string();
    let content_of = move |face: StagedView| match face {
        StagedView::Done => rsx! {
            SettledLine {
                icon: rsx! {
                    DrawnCheck { tone: DrawnCheckTone::Success, entrance: DrawnCheckEntrance::Draw }
                },
                action_label: "Stage again",
                action_icon: rsx! {
                    RotateCcwIcon {}
                },
                on_action: restage,
                is_action_pressed: is_restage_pressed,
                span { class: "font-medium", "{result}" }
            }
        },
        StagedView::Discarded => rsx! {
            SettledLine {
                icon: rsx! {
                    XIcon { class: "text-muted-foreground size-4" }
                },
                action_label: "Undo",
                action_icon: rsx! {
                    UndoIcon {}
                },
                on_action: undo,
                is_action_pressed: is_undo_pressed,
                span { class: "text-muted-foreground", "{DISCARDED_TEXT}" }
            }
        },
        StagedView::Form => rsx! {
            div { class: "flex flex-col gap-3.5 p-4",
                div { class: "flex items-center justify-between gap-3",
                    span { class: "text-muted-foreground flex min-w-0 items-center gap-2 text-xs",
                        MeshTile { seed: agent.name, color: agent_color }
                        span { class: "min-w-0 truncate",
                            span { class: "text-foreground font-medium", "{agent.name}" }
                            " staged this from the conversation"
                        }
                    }
                    span { class: "text-muted-foreground shrink-0 text-xs",
                        WordRoll { words: edited_words.clone() }
                    }
                }
                p { class: "text-sm font-medium text-balance", "{title}" }
                div { class: "grid grid-cols-1 gap-x-3 gap-y-3 @sm:grid-cols-2",
                    for (index, field) in fields.iter().copied().enumerate() {
                        FieldRow {
                            key: "{field.id}",
                            field,
                            value: value_of(&field, &values),
                            agent_name: agent.name,
                            is_first: index == 0,
                            is_shown: shown_id == Some(field.id),
                            is_locked,
                            on_value_change,
                            on_activate: activate,
                            on_deactivate: deactivate,
                        }
                    }
                }
                div { class: "flex flex-wrap items-center gap-2",
                    MorphButton {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        state: approve_state,
                        labels: approve_labels.clone(),
                        disabled: has_errors,
                        onclick: move |_| approve.call(()),
                        class: approve_class,
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        disabled: is_locked,
                        onclick: move |_| discard.call(()),
                        class: discard_class,
                        "Discard"
                    }
                    if has_errors {
                        p { class: "text-warning-foreground flex items-center gap-1.5 text-xs",
                            TriangleAlertIcon { class: "size-3.5" }
                            "Fill the empty fields to approve"
                        }
                    } else {
                        p { class: "text-muted-foreground hidden text-xs @md:block",
                            "Nothing runs until you approve"
                        }
                    }
                }
            }
        },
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
            LiveRegion { message }
        }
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
fn StagedDemo(is_resting: bool) -> Element {
    let mut values = use_signal(|| initial_values_of(is_resting));
    let mut pointed_id = use_signal(|| initial_pointed_of(is_resting));
    let mut round = use_signal(|| 0_u32);
    let card = use_staged_action_handle();
    let describe_result = use_callback(|values: StagedValues| describe_refund(&values));
    let (pressed, press) = use_press::<StagedActionPress>();
    let mut change_value = move |(field_id, value): (&'static str, String)| {
        values.with_mut(|current| {
            current.insert(field_id, value);
        });
    };
    let type_amount = move |typed: String| change_value(("amount", typed));
    let reset_demo = move || {
        values.set(original_values());
        pointed_id.set(None);
        round += 1;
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
        AutoplayStep::new(1500.0, move || press.call(StagedActionPress::Approve)),
        AutoplayStep::new(PRESS_LEAD, move || pointed_id.set(None)),
        AutoplayStep::new(0.0, move || card.approve()),
        AutoplayStep::new(3600.0, hold),
    ]);
    let options = AutoplayOptions::new()
        .loop_after(2000.0)
        .on_reset(reset_demo);
    let demo = use_autoplay(steps, options);
    let kept = use_kept_height();
    rsx! {
        div {
            class: "flex min-h-[23rem] w-full max-w-[30rem] flex-col gap-2",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            StagedAction {
                agent: PLANNER,
                title: "Create a refund",
                fields: FIELDS.to_vec(),
                values: values(),
                on_value_change: change_value,
                describe_result,
                pointed_id: pointed_id(),
                reset_token: round(),
                handle: card,
                pressed: pressed(),
                is_demonstrating: demo.is_autoplaying(),
            }
            p { class: "text-muted-foreground px-1 text-xs", "Illustrative refund on sample data" }
        }
    }
}

/// An action an agent staged from the conversation, each value with where
/// it came from, edits marked with a way back, and nothing run until a
/// person approves. Under reduced motion it rests on the edited amount.
#[component]
pub fn Review13() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_resting = should_reduce_motion();
    rsx! {
        StagedDemo { key: "{is_resting}", is_resting }
    }
}
