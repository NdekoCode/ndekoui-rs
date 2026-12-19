pub mod data;
pub mod motion_parts;
pub mod rule_model;
pub mod rule_parts;
pub mod save_button;

use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{ArrowRightIcon, FilterIcon, ZapIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
    use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::switch::Switch;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use self::data::{
    Action, ActionKind, Choice, Condition, FieldId, MATCH_MODES, MatchMode, RULE_NAME, TRIGGERS,
    Trigger, TriggerId, WORKSPACE_LINE, initial_rule,
};
use self::motion_parts::use_height_presence;
use self::rule_model::{
    ACTIONS_ERROR_KEY, RuleErrors, action_for_kind, condition_for_field, errors_of, replaced_by_id,
    sentence_of, unused_action_kind_of, unused_field_of, without_id,
};
use self::rule_parts::{ActionRow, AddSlot, ChoiceSelect, ConditionRow, RowError, Step};
use self::save_button::{SaveButton, SaveStatus, swap_variants_of};

const CARD_SURFACE: &str = "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.03]";

const SAVING_MS: u64 = 800;

const SAVED_HOLD_MS: u64 = 1200;

const FIRST_FREE_ID: u32 = 3;

/// On the next frame, once the page shows the new row, focuses the first
/// control of the row the id marks.
const FOCUS_FIRST_CONTROL: &str = r#"
const id = await dioxus.recv();
requestAnimationFrame(() => {
  const row = document.querySelector(`[data-rule-row="${id}"]`);
  row?.querySelector("button, input")?.focus();
});
"#;

fn shown_errors_of(errors: RuleErrors, shows_errors: bool) -> RuleErrors {
    if shows_errors {
        return errors;
    }
    RuleErrors::new()
}

fn delay_of(status: SaveStatus) -> u64 {
    if status == SaveStatus::Saving {
        return SAVING_MS;
    }
    SAVED_HOLD_MS
}

fn status_after(status: SaveStatus) -> SaveStatus {
    if status == SaveStatus::Saving {
        return SaveStatus::Saved;
    }
    SaveStatus::Idle
}

/// Moves a save on: Saving holds Saved, Saved goes back to idle.
fn advance(current: SaveStatus, mut status: Signal<SaveStatus>) {
    let next = status_after(current);
    status.set(next);
}

fn conditions_hint_of(count: usize, match_mode: MatchMode) -> &'static str {
    if count == 0 {
        return "No condition: the rule runs every time";
    }
    if count == 1 {
        return "The rule runs only when this is true";
    }
    if match_mode == "any" {
        return "The rule runs when any of these is true";
    }
    "The rule runs when all of these are true"
}

fn active_label_of(is_active: bool) -> &'static str {
    if is_active {
        return "Active";
    }
    "Paused"
}

fn footer_note_of(is_dirty: bool, status: SaveStatus) -> &'static str {
    if status == SaveStatus::Saved {
        return "Rule saved";
    }
    if is_dirty {
        return "Unsaved changes";
    }
    "No changes"
}

fn trigger_choice_of(trigger: &Trigger) -> Choice {
    Choice {
        value: trigger.value,
        label: trigger.label,
    }
}

fn trigger_choices() -> Vec<Choice> {
    let choices = TRIGGERS.iter().map(trigger_choice_of);
    choices.collect()
}

fn match_mode_of(value: &str) -> Option<MatchMode> {
    let found = MATCH_MODES.iter().find(|mode| mode.value == value);
    let mode = found?;
    Some(mode.value)
}

fn focus_first_control_of(row_id: &str) {
    let script = document::eval(FOCUS_FIRST_CONTROL);
    let _ = script.send(row_id.to_string());
}

fn focus_slot(slot: Option<Rc<MountedData>>) {
    let Some(node) = slot else {
        return;
    };
    spawn(async move {
        let _ = node.set_focus(true).await;
    });
}

fn next_id_of(mut next_id: CopyValue<u32>, prefix: &str) -> String {
    let number = next_id.cloned();
    next_id.set(number + 1);
    format!("{prefix}-{number}")
}

#[component]
fn MatchSwitch(value: MatchMode, on_value_change: EventHandler<MatchMode>) -> Element {
    let change_value = move |next: String| {
        if let Some(mode) = match_mode_of(&next) {
            on_value_change.call(mode);
        }
    };
    rsx! {
        Tabs { value: "{value}", on_value_change: change_value,
            TabsList {
                variant: TabsListVariant::Segmented,
                aria_label: "Conditions to match",
                for mode in MATCH_MODES.iter() {
                    TabsTab { key: "{mode.value}", value: "{mode.value}", "{mode.label}" }
                }
            }
        }
    }
}

/// One state's word, entering and leaving its place.
#[component]
fn SwapLabel(label: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{label}"
        }
    }
}

#[component]
fn ActiveLabel(is_active: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = swap_variants_of(should_reduce_motion());
    let label = active_label_of(is_active);
    let labels = use_swap(&label, |label: &&'static str| *label);
    let label_list = labels.rows();
    rsx! {
        span { class: "relative inline-flex w-12",
            for row in label_list {
                SwapLabel {
                    key: "{row.key}",
                    label: row.item,
                    presence: row.presence,
                    motion: variants,
                }
            }
        }
    }
}

/// One condition of the list, opening and closing its height.
#[component]
fn ConditionItem(
    condition: Condition,
    presence: PresenceRow,
    motion: PresenceMotion,
    error: Option<&'static str>,
    on_field_change: EventHandler<(String, FieldId)>,
    on_change: EventHandler<Condition>,
    on_remove: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let id = condition.id.clone();
    let field_row_id = id.clone();
    let remove_row_id = id.clone();
    rsx! {
        li {
            "data-rule-row": "{id}",
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "pb-2",
                ConditionRow {
                    condition,
                    error,
                    on_field_change: move |field: FieldId| on_field_change.call((field_row_id.clone(), field)),
                    on_change,
                    on_remove: move |()| on_remove.call(remove_row_id.clone()),
                }
            }
        }
    }
}

/// One action of the list, opening and closing its height.
#[component]
fn ActionItem(
    action: Action,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_kind_change: EventHandler<(String, ActionKind)>,
    on_change: EventHandler<Action>,
    on_remove: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let id = action.id.clone();
    let kind_row_id = id.clone();
    let remove_row_id = id.clone();
    rsx! {
        li {
            "data-rule-row": "{id}",
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "pb-2",
                ActionRow {
                    action,
                    on_kind_change: move |kind: ActionKind| on_kind_change.call((kind_row_id.clone(), kind)),
                    on_change,
                    on_remove: move |()| on_remove.call(remove_row_id.clone()),
                }
            }
        }
    }
}

/// A rule builder for spending: when an event happens, if its conditions
/// hold, run its actions. The rule reads back as one sentence, and saving
/// shows what is missing before it confirms.
#[component]
pub fn Automations01() -> Element {
    let mut rule = use_signal(initial_rule);
    let mut saved_rule = use_signal(initial_rule);
    let mut status = use_signal(|| SaveStatus::Idle);
    let mut shows_errors = use_signal(|| false);
    let mut is_active = use_signal(|| true);
    let next_id = use_hook(|| CopyValue::new(FIRST_FREE_ID));
    let mut add_condition_node = use_signal(|| None::<Rc<MountedData>>);
    let mut add_action_node = use_signal(|| None::<Rc<MountedData>>);
    let height_presence = use_height_presence();
    let should_reduce_motion = use_prefers_reduced_motion();
    let switch_variants = swap_variants_of(should_reduce_motion());
    let current = rule();
    let errors = errors_of(&current);
    let shown_errors = shown_errors_of(errors.clone(), shows_errors());
    let is_dirty = current != *saved_rule.read();
    let is_clean = !is_dirty;
    let condition_count = current.conditions.len();
    let has_several_conditions = condition_count > 1;
    let conditions_hint = conditions_hint_of(condition_count, current.match_mode);
    let sentence = sentence_of(&current);
    let footer_note = footer_note_of(is_dirty, status());
    let actions_error = shown_errors.get(ACTIONS_ERROR_KEY).copied();
    let match_presence = use_presence(has_several_conditions, switch_variants);
    let condition_rows = use_presence_list(
        &current.conditions,
        |condition: &Condition| condition.id.clone(),
        PresenceMode::Sync,
    );
    let condition_list = condition_rows.rows();
    let action_rows = use_presence_list(
        &current.actions,
        |action: &Action| action.id.clone(),
        PresenceMode::Sync,
    );
    let action_list = action_rows.rows();

    // Effects run once the page has the render, and never on the server.
    use_cleanup_effect(move || {
        let current = status();
        if current == SaveStatus::Idle {
            return;
        }
        let next = move || advance(current, status);
        let delay = delay_of(current);
        let timer = start_timeout(next, delay);
        on_cleanup(move || timer.clear());
    });

    let change_trigger = move |trigger: TriggerId| {
        rule.with_mut(|rule| rule.trigger = trigger);
    };
    let change_match = move |match_mode: MatchMode| {
        rule.with_mut(|rule| rule.match_mode = match_mode);
    };
    let add_condition = move |()| {
        let id = next_id_of(next_id, "condition");
        let field = unused_field_of(&rule.read().conditions);
        let condition = condition_for_field(&id, field);
        rule.with_mut(|rule| rule.conditions.push(condition));
        focus_first_control_of(&id);
    };
    let change_condition = move |condition: Condition| {
        rule.with_mut(|rule| rule.conditions = replaced_by_id(&rule.conditions, &condition));
    };
    let change_condition_field = move |(id, field): (String, FieldId)| {
        let condition = condition_for_field(&id, field);
        rule.with_mut(|rule| rule.conditions = replaced_by_id(&rule.conditions, &condition));
    };
    let remove_condition = move |id: String| {
        rule.with_mut(|rule| rule.conditions = without_id(&rule.conditions, &id));
        focus_slot(add_condition_node());
    };
    let add_action = move |()| {
        let id = next_id_of(next_id, "action");
        let kind = unused_action_kind_of(&rule.read().actions);
        let action = action_for_kind(&id, kind);
        rule.with_mut(|rule| rule.actions.push(action));
        focus_first_control_of(&id);
    };
    let change_action = move |action: Action| {
        rule.with_mut(|rule| rule.actions = replaced_by_id(&rule.actions, &action));
    };
    let change_action_kind = move |(id, kind): (String, ActionKind)| {
        let action = action_for_kind(&id, kind);
        rule.with_mut(|rule| rule.actions = replaced_by_id(&rule.actions, &action));
    };
    let remove_action = move |id: String| {
        rule.with_mut(|rule| rule.actions = without_id(&rule.actions, &id));
        focus_slot(add_action_node());
    };
    let discard = move |_: MouseEvent| {
        let saved = saved_rule();
        rule.set(saved);
        shows_errors.set(false);
    };
    let save = move |()| {
        if !errors.is_empty() {
            shows_errors.set(true);
            return;
        }
        shows_errors.set(false);
        let latest = rule();
        saved_rule.set(latest);
        status.set(SaveStatus::Saving);
    };
    let match_aside = rsx! {
        if match_presence.is_mounted() {
            div {
                style: match_presence.style(),
                "data-ndekoui-presence": match_presence.mark(),
                onmounted: move |event| match_presence.on_mounted(event),
                MatchSwitch { value: current.match_mode, on_value_change: change_match }
            }
        }
    };
    let card_class = format!("{CARD_SURFACE} p-4 pb-0 sm:p-6 sm:pb-0");
    rsx! {
        div { class: "bg-background text-foreground min-h-dvh w-full",
            div { class: "mx-auto flex w-full max-w-3xl flex-col gap-5 px-4 py-6 md:px-6 md:py-10",
                header { class: "flex flex-col gap-1",
                    p { class: "text-muted-foreground text-xs", "{WORKSPACE_LINE}" }
                    div { class: "flex flex-wrap items-center justify-between gap-x-4 gap-y-2",
                        h1 { class: "text-lg font-semibold text-balance", "{RULE_NAME}" }
                        label { class: "flex cursor-pointer items-center gap-2 text-[13px]",
                            Switch {
                                checked: is_active(),
                                on_checked_change: move |checked: bool| is_active.set(checked),
                            }
                            ActiveLabel { is_active: is_active() }
                        }
                    }
                }
                div { class: card_class,
                    Step {
                        icon: rsx! {
                            ZapIcon {}
                        },
                        title: "When",
                        hint: "The event that starts the rule",
                        ChoiceSelect {
                            label: "Event",
                            value: current.trigger,
                            options: trigger_choices(),
                            on_value_change: change_trigger,
                            class: "sm:w-64",
                        }
                    }
                    Step {
                        icon: rsx! {
                            FilterIcon {}
                        },
                        title: "If",
                        hint: conditions_hint,
                        aside: match_aside,
                        div { class: "flex flex-col",
                            ul {
                                aria_label: "Conditions",
                                class: "flex flex-col",
                                for row in condition_list {
                                    ConditionItem {
                                        key: "{row.key}",
                                        error: shown_errors.get(&row.key).copied(),
                                        condition: row.item,
                                        presence: row.presence,
                                        motion: height_presence,
                                        on_field_change: change_condition_field,
                                        on_change: change_condition,
                                        on_remove: remove_condition,
                                    }
                                }
                            }
                            AddSlot {
                                label: "Add condition",
                                on_mounted: move |event: MountedEvent| add_condition_node.set(Some(event.data())),
                                on_add: add_condition,
                            }
                        }
                    }
                    Step {
                        icon: rsx! {
                            ArrowRightIcon {}
                        },
                        title: "Then",
                        hint: "What happens, in this order",
                        is_last: true,
                        div { class: "flex flex-col",
                            ol { aria_label: "Actions", class: "flex flex-col",
                                for row in action_list {
                                    ActionItem {
                                        key: "{row.key}",
                                        action: row.item,
                                        presence: row.presence,
                                        motion: height_presence,
                                        on_kind_change: change_action_kind,
                                        on_change: change_action,
                                        on_remove: remove_action,
                                    }
                                }
                            }
                            AddSlot {
                                label: "Add action",
                                on_mounted: move |event: MountedEvent| add_action_node.set(Some(event.data())),
                                on_add: add_action,
                            }
                            RowError {
                                id: "automations-01-actions-error",
                                error: actions_error,
                            }
                        }
                    }
                }
                section {
                    aria_labelledby: "automations-01-sentence",
                    class: "bg-foreground/[0.025] flex flex-col gap-1 rounded-xl px-4 py-3",
                    h2 {
                        id: "automations-01-sentence",
                        class: "text-muted-foreground text-xs",
                        "The rule reads"
                    }
                    p { class: "text-[13px] leading-relaxed text-pretty", "{sentence}" }
                }
                div { class: "flex flex-wrap items-center justify-end gap-2",
                    p {
                        role: "status",
                        class: "text-muted-foreground me-auto text-xs",
                        "{footer_note}"
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        disabled: is_clean,
                        onclick: discard,
                        "Discard"
                    }
                    SaveButton {
                        status: status(),
                        idle_label: "Save rule",
                        disabled: is_clean,
                        on_save: save,
                    }
                }
            }
        }
    }
}
