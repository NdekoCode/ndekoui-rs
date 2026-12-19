use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PlusIcon, XIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_id;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use super::data::{
    ACTIONS, Action, ActionDefinition, ActionKind, Choice, Condition, FIELDS, FieldDefinition,
    FieldId, OperatorId, TargetKind, ValueKind,
};
use super::motion_parts::{FADE_PRESENCE, use_height_presence};
use super::rule_model::{
    action_definition_of, action_phrase_of, condition_phrase_of, digits_of, field_of,
    target_options_of,
};

const ADD_SLOT: &str = "flex h-9 w-full cursor-pointer items-center gap-2 rounded-lg px-2.5 text-[13px] text-muted-foreground outline-none hairline-border border-dashed border-foreground/20 transition-[color,border-color,scale] duration-150 ease-(--ease-out-strong) hover:border-foreground/35 hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/25 active:scale-[0.99]";

fn field_choice_of(field: &FieldDefinition) -> Choice {
    Choice {
        value: field.id,
        label: field.label,
    }
}

fn field_options() -> Vec<Choice> {
    let options = FIELDS.iter().map(field_choice_of);
    options.collect()
}

fn action_choice_of(action: &ActionDefinition) -> Choice {
    Choice {
        value: action.kind,
        label: action.label,
    }
}

fn action_options() -> Vec<Choice> {
    let options = ACTIONS.iter().map(action_choice_of);
    options.collect()
}

fn described_by_of(error: Option<&'static str>, error_id: &str) -> Option<String> {
    error?;
    Some(error_id.to_string())
}

fn target_label_of(target: Option<TargetKind>) -> &'static str {
    if target == Some(TargetKind::Channel) {
        return "Channel";
    }
    "Approver"
}

fn item_label_of(choice: &Choice) -> ItemLabel {
    ItemLabel::new(choice.value, choice.label)
}

fn item_labels_of(options: &[Choice]) -> Vec<ItemLabel> {
    let labels = options.iter().map(item_label_of);
    labels.collect()
}

fn choice_in(options: &[Choice], value: &str) -> Option<Choice> {
    let found = options.iter().find(|candidate| candidate.value == value);
    found.copied()
}

/// The action the target slot shows: the action itself when its kind has
/// targets, none otherwise. A slot that leaves keeps the last one.
fn targets_of(action: &Action) -> Vec<Action> {
    let options = target_options_of(action.kind);
    if options.is_empty() {
        return Vec::new();
    }
    vec![action.clone()]
}

/// A select of `options` that hands back the option picked.
#[component]
pub fn ChoiceSelect(
    #[props(into)] label: String,
    #[props(into)] value: String,
    options: Vec<Choice>,
    class: &'static str,
    on_value_change: EventHandler<&'static str>,
) -> Element {
    let items = item_labels_of(&options);
    let change_options = options.clone();
    let change_value = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let found = choice_in(&change_options, &next);
        if let Some(option) = found {
            on_value_change.call(option.value);
        }
    };
    rsx! {
        Select { items, value: Some(value), on_value_change: change_value,
            SelectTrigger { class, aria_label: label, SelectValue {} }
            SelectContent {
                for choice in options {
                    SelectItem { key: "{choice.value}", value: "{choice.value}", "{choice.label}" }
                }
            }
        }
    }
}

/// One step of the rule on a rail: the tile and the line on the left, the
/// step's rows on the right.
#[component]
pub fn Step(
    icon: Element,
    title: &'static str,
    hint: &'static str,
    #[props(default)] is_last: bool,
    aside: Option<Element>,
    children: Element,
) -> Element {
    let title_id = use_id();
    let has_line = !is_last;
    rsx! {
        section {
            aria_labelledby: title_id.clone(),
            class: "grid grid-cols-[2rem_minmax(0,1fr)] gap-x-3",
            div { class: "flex flex-col items-center",
                span { class: "keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg",
                    {icon}
                }
                if has_line {
                    span {
                        aria_hidden: "true",
                        class: "hairline-l border-border my-1.5 flex-1",
                    }
                }
            }
            div { class: "flex min-w-0 flex-col gap-3 pb-6",
                div { class: "flex min-h-8 flex-wrap items-center justify-between gap-x-3 gap-y-1",
                    div { class: "flex flex-col",
                        h2 { id: title_id, class: "text-sm font-medium", "{title}" }
                        p { class: "text-muted-foreground text-xs", "{hint}" }
                    }
                    {aside}
                }
                {children}
            }
        }
    }
}

/// A dashed slot: the empty place where the next row goes.
#[component]
pub fn AddSlot(
    label: &'static str,
    on_mounted: EventHandler<MountedEvent>,
    on_add: EventHandler<()>,
) -> Element {
    rsx! {
        button {
            r#type: "button",
            onmounted: move |event| on_mounted.call(event),
            onclick: move |_| on_add.call(()),
            class: ADD_SLOT,
            PlusIcon { class: "size-4" }
            "{label}"
        }
    }
}

#[component]
pub fn RowError(#[props(into)] id: String, error: Option<&'static str>) -> Element {
    let height_presence = use_height_presence();
    let has_error = error.is_some();
    let presence = use_presence(has_error, height_presence);
    // The error folds away with the last words it showed.
    let mut kept_error = use_hook(|| CopyValue::new(""));
    if let Some(text) = error {
        kept_error.set(text);
    }
    let shown_error = kept_error.cloned();
    rsx! {
        if presence.is_mounted() {
            p {
                id: "{id}",
                class: "text-destructive-ink overflow-hidden text-xs",
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                span { class: "block pt-1.5", "{shown_error}" }
            }
        }
    }
}

/// The control of a condition's value, drawn for its field: a select of
/// the field's choices, a field of euros or a field of text.
#[component]
fn ValueControl(
    condition: Condition,
    error: Option<&'static str>,
    error_id: String,
    on_value_change: EventHandler<String>,
) -> Element {
    let field = field_of(condition.field);
    let is_invalid = error.is_some();
    let described_by = described_by_of(error, &error_id);
    if field.kind == ValueKind::Choice {
        let label = format!("{} value", field.label);
        let options = field.choices.to_vec();
        let choose = move |choice: &'static str| on_value_change.call(choice.to_string());
        return rsx! {
            ChoiceSelect {
                label,
                value: condition.value,
                options,
                on_value_change: choose,
                class: "min-w-0 flex-1 sm:w-40 sm:flex-none",
            }
        };
    }
    if field.kind == ValueKind::Amount {
        let type_amount = move |text: String| {
            let digits = digits_of(&text);
            on_value_change.call(digits);
        };
        return rsx! {
            div { class: "relative min-w-0 flex-1 sm:w-32 sm:flex-none",
                span {
                    aria_hidden: "true",
                    class: "text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 -translate-y-1/2 text-[13px]",
                    "€"
                }
                Input {
                    inputmode: "numeric",
                    aria_label: "Amount in euros",
                    aria_invalid: "{is_invalid}",
                    aria_describedby: described_by,
                    value: condition.value,
                    on_value_change: type_amount,
                    class: "ps-6 tabular-nums",
                }
            }
        };
    }
    let type_text = move |text: String| on_value_change.call(text);
    rsx! {
        Input {
            aria_label: "Part of the merchant name",
            aria_invalid: "{is_invalid}",
            aria_describedby: described_by,
            placeholder: "For example: air",
            value: condition.value,
            on_value_change: type_text,
            class: "min-w-0 flex-1 sm:w-40 sm:flex-none",
        }
    }
}

#[component]
pub fn ConditionRow(
    condition: Condition,
    error: Option<&'static str>,
    on_field_change: EventHandler<FieldId>,
    on_change: EventHandler<Condition>,
    on_remove: EventHandler<()>,
) -> Element {
    let error_id = use_id();
    let field = field_of(condition.field);
    let phrase = condition_phrase_of(&condition);
    let remove_label = format!("Remove the condition {phrase}");
    let operator_condition = condition.clone();
    let change_operator = move |operator: OperatorId| {
        let mut next = operator_condition.clone();
        next.operator = operator;
        on_change.call(next);
    };
    let value_condition = condition.clone();
    let change_value = move |value: String| {
        let mut next = value_condition.clone();
        next.value = value;
        on_change.call(next);
    };
    rsx! {
        div { class: "flex flex-col",
            div { class: "flex flex-wrap items-center gap-2",
                ChoiceSelect {
                    label: "Field",
                    value: condition.field,
                    options: field_options(),
                    on_value_change: on_field_change,
                    class: "w-[calc(50%-0.25rem)] sm:w-32",
                }
                ChoiceSelect {
                    label: "Comparison",
                    value: condition.operator,
                    options: field.operators.to_vec(),
                    on_value_change: change_operator,
                    class: "w-[calc(50%-0.25rem)] sm:w-28",
                }
                ValueControl {
                    condition: condition.clone(),
                    error,
                    error_id: error_id.clone(),
                    on_value_change: change_value,
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_label: remove_label,
                    onclick: move |_| on_remove.call(()),
                    class: "ms-auto",
                    XIcon {}
                }
            }
            RowError { id: error_id, error }
        }
    }
}

/// The select of an action's target, fading in and out with the kind it
/// belongs to.
#[component]
fn TargetSlot(action: Action, presence: PresenceRow, on_change: EventHandler<Action>) -> Element {
    let presence = use_row_presence(presence, FADE_PRESENCE);
    let definition = action_definition_of(action.kind);
    let label = target_label_of(definition.target);
    let options = target_options_of(action.kind).to_vec();
    let value = action.target.clone();
    let change_target = move |target: &'static str| {
        let mut next = action.clone();
        next.target = target.to_string();
        on_change.call(next);
    };
    rsx! {
        div {
            class: "order-last w-full sm:order-none sm:w-44",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            ChoiceSelect {
                label,
                value,
                options,
                on_value_change: change_target,
                class: "w-full",
            }
        }
    }
}

#[component]
pub fn ActionRow(
    action: Action,
    on_kind_change: EventHandler<ActionKind>,
    on_change: EventHandler<Action>,
    on_remove: EventHandler<()>,
) -> Element {
    let targets = targets_of(&action);
    let target_rows = use_presence_list(
        &targets,
        |action: &Action| action.kind,
        PresenceMode::PopLayout,
    );
    let target_list = target_rows.rows();
    let phrase = action_phrase_of(&action);
    let remove_label = format!("Remove the action {phrase}");
    rsx! {
        div { class: "flex flex-wrap items-center gap-2",
            ChoiceSelect {
                label: "Action",
                value: action.kind,
                options: action_options(),
                on_value_change: on_kind_change,
                class: "min-w-0 flex-1 sm:w-48 sm:flex-none",
            }
            for row in target_list {
                TargetSlot {
                    key: "{row.key}",
                    action: row.item,
                    presence: row.presence,
                    on_change,
                }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Icon,
                aria_label: remove_label,
                onclick: move |_| on_remove.call(()),
                class: "ms-auto",
                XIcon {}
            }
        }
    }
}
