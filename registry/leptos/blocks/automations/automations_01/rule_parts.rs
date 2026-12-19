use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::icons::{Icon, IconProps, PlusIcon, XIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_id;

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

fn choice_item_of(choice: Choice) -> impl IntoView {
    view! { <SelectItem value=choice.value>{choice.label}</SelectItem> }
}

/// The last error a row showed, so it folds away with its words.
fn kept_error_of(current: Option<&'static str>, last: Option<&&'static str>) -> &'static str {
    let kept = last.copied();
    let shown = current.or(kept);
    shown.unwrap_or_default()
}

/// The target a slot shows: its action's while the action keeps its kind,
/// the last one once the slot leaves.
fn kept_target_of(action: &Action, kind: ActionKind, last: Option<&String>) -> String {
    if action.kind == kind {
        return action.target.clone();
    }
    let kept = last.cloned();
    kept.unwrap_or_default()
}

/// The kinds the target slot shows: the action's kind when it has targets,
/// none otherwise.
fn target_kinds_of(kind: ActionKind) -> Vec<ActionKind> {
    let options = target_options_of(kind);
    if options.is_empty() {
        return Vec::new();
    }
    vec![kind]
}

/// A select of `options` that hands back the option picked.
#[component]
pub fn ChoiceSelect(
    #[prop(into)] label: String,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] options: Signal<Vec<Choice>>,
    class: &'static str,
    #[prop(into)] on_value_change: Callback<&'static str>,
) -> impl IntoView {
    let items = Signal::derive(move || options.with(|options| item_labels_of(options)));
    let selected = Signal::derive(move || Some(value.get()));
    let change_value = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let found = options.with_untracked(|options| choice_in(options, &next));
        if let Some(option) = found {
            on_value_change.run(option.value);
        }
    };
    let entries = move || {
        let choices = options.get();
        let entries = choices.into_iter().map(choice_item_of);
        entries.collect_view()
    };
    view! {
        <Select items=items value=selected on_value_change=change_value>
            <SelectTrigger class=class attr:aria-label=label>
                <SelectValue />
            </SelectTrigger>
            <SelectContent>{entries}</SelectContent>
        </Select>
    }
}

/// One step of the rule on a rail: the tile and the line on the left, the
/// step's rows on the right.
#[component]
pub fn Step(
    icon: Icon,
    title: &'static str,
    #[prop(into)] hint: Signal<&'static str>,
    #[prop(optional)] is_last: bool,
    #[prop(optional, into)] aside: Option<ViewFn>,
    children: Children,
) -> impl IntoView {
    let title_id = use_id();
    let has_line = !is_last;
    let glyph = icon(IconProps::builder().build());
    let aside = aside.map(|aside| aside.run());
    let label_id = title_id.clone();
    view! {
        <section aria-labelledby=label_id class="grid grid-cols-[2rem_minmax(0,1fr)] gap-x-3">
            <div class="flex flex-col items-center">
                <span class="keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg">
                    {glyph}
                </span>
                <Show when=move || has_line>
                    <span aria-hidden="true" class="hairline-l border-border my-1.5 flex-1"></span>
                </Show>
            </div>
            <div class="flex min-w-0 flex-col gap-3 pb-6">
                <div class="flex min-h-8 flex-wrap items-center justify-between gap-x-3 gap-y-1">
                    <div class="flex flex-col">
                        <h2 id=title_id class="text-sm font-medium">
                            {title}
                        </h2>
                        <p class="text-muted-foreground text-xs">{move || hint.get()}</p>
                    </div>
                    {aside}
                </div>
                {children()}
            </div>
        </section>
    }
}

/// A dashed slot: the empty place where the next row goes.
#[component]
pub fn AddSlot(
    label: &'static str,
    node_ref: NodeRef<html::Button>,
    #[prop(into)] on_add: Callback<()>,
) -> impl IntoView {
    view! {
        <button node_ref=node_ref type="button" on:click=move |_| on_add.run(()) class=ADD_SLOT>
            <PlusIcon class="size-4" />
            {label}
        </button>
    }
}

#[component]
pub fn RowError(
    #[prop(into)] id: String,
    #[prop(into)] error: Signal<Option<&'static str>>,
) -> impl IntoView {
    let height_presence = use_height_presence();
    let has_error = Signal::derive(move || error.get().is_some());
    let presence = use_presence(has_error, height_presence);
    let shown_error = Memo::new(move |last: Option<&&'static str>| {
        let current = error.get();
        kept_error_of(current, last)
    });
    let id = StoredValue::new(id);
    view! {
        <Show when=move || presence.is_mounted()>
            <p
                id=id.get_value()
                class="text-destructive-ink overflow-hidden text-xs"
                style=move || presence.style()
                node_ref=presence.node()
            >
                <span class="block pt-1.5">{move || shown_error.get()}</span>
            </p>
        </Show>
    }
}

/// The control of a condition's value, drawn for its field: a select of
/// the field's choices, a field of euros or a field of text. Its row draws
/// it again when the field changes.
#[component]
fn ValueControl(
    field_id: FieldId,
    #[prop(into)] condition: Signal<Condition>,
    #[prop(into)] error: Signal<Option<&'static str>>,
    error_id: String,
    #[prop(into)] on_value_change: Callback<String>,
) -> impl IntoView {
    let field = field_of(field_id);
    let value = Signal::derive(move || condition.with(|condition| condition.value.clone()));
    let invalid_value = move || error.get().is_some().to_string();
    let described_by = Signal::derive(move || described_by_of(error.get(), &error_id));
    if field.kind == ValueKind::Choice {
        let label = format!("{} value", field.label);
        let options = field.choices.to_vec();
        let choose = Callback::new(move |choice: &'static str| {
            on_value_change.run(choice.to_string());
        });
        return view! {
            <ChoiceSelect
                label=label
                value=value
                options=options
                on_value_change=choose
                class="min-w-0 flex-1 sm:w-40 sm:flex-none"
            />
        }
        .into_any();
    }
    if field.kind == ValueKind::Amount {
        let type_amount = move |text: String| {
            let digits = digits_of(&text);
            on_value_change.run(digits);
        };
        return view! {
            <div class="relative min-w-0 flex-1 sm:w-32 sm:flex-none">
                <span
                    aria-hidden="true"
                    class="text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 -translate-y-1/2 text-[13px]"
                >
                    "€"
                </span>
                <Input
                    attr:inputmode="numeric"
                    attr:aria-label="Amount in euros"
                    attr:aria-invalid=invalid_value
                    aria_describedby=described_by
                    value=value
                    on_value_change=type_amount
                    class="ps-6 tabular-nums"
                />
            </div>
        }
        .into_any();
    }
    let type_text = move |text: String| on_value_change.run(text);
    view! {
        <Input
            attr:aria-label="Part of the merchant name"
            attr:aria-invalid=invalid_value
            aria_describedby=described_by
            attr:placeholder="For example: air"
            value=value
            on_value_change=type_text
            class="min-w-0 flex-1 sm:w-40 sm:flex-none"
        />
    }
    .into_any()
}

#[component]
pub fn ConditionRow(
    #[prop(into)] condition: Signal<Condition>,
    #[prop(into)] error: Signal<Option<&'static str>>,
    #[prop(into)] on_field_change: Callback<FieldId>,
    #[prop(into)] on_change: Callback<Condition>,
    #[prop(into)] on_remove: Callback<()>,
) -> impl IntoView {
    let error_id = use_id();
    let field_id = Memo::new(move |_| condition.with(|condition| condition.field));
    let field_value = Signal::derive(move || field_id.get().to_string());
    let operator =
        Signal::derive(move || condition.with(|condition| condition.operator.to_string()));
    let operators = Signal::derive(move || {
        let field = field_of(field_id.get());
        field.operators.to_vec()
    });
    let remove_label = move || {
        let phrase = condition.with(condition_phrase_of);
        format!("Remove the condition {phrase}")
    };
    let change_operator = Callback::new(move |operator: OperatorId| {
        let mut next = condition.get_untracked();
        next.operator = operator;
        on_change.run(next);
    });
    let change_value = Callback::new(move |value: String| {
        let mut next = condition.get_untracked();
        next.value = value;
        on_change.run(next);
    });
    let control_error_id = error_id.clone();
    let value_control = move || {
        let field = field_id.get();
        let control_id = control_error_id.clone();
        view! {
            <ValueControl
                field_id=field
                condition=condition
                error=error
                error_id=control_id
                on_value_change=change_value
            />
        }
    };
    view! {
        <div class="flex flex-col">
            <div class="flex flex-wrap items-center gap-2">
                <ChoiceSelect
                    label="Field"
                    value=field_value
                    options=field_options()
                    on_value_change=on_field_change
                    class="w-[calc(50%-0.25rem)] sm:w-32"
                />
                <ChoiceSelect
                    label="Comparison"
                    value=operator
                    options=operators
                    on_value_change=change_operator
                    class="w-[calc(50%-0.25rem)] sm:w-28"
                />
                {value_control}
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    attr:aria-label=remove_label
                    on_click=move |_| on_remove.run(())
                    class="ms-auto"
                >
                    <XIcon />
                </Button>
            </div>
            <RowError id=error_id error=error />
        </div>
    }
    .into_any()
}

/// The select of an action's target, fading in and out with the kind it
/// belongs to.
#[component]
fn TargetSlot(
    kind: ActionKind,
    presence: PresenceRow,
    #[prop(into)] action: Signal<Action>,
    #[prop(into)] on_target_change: Callback<&'static str>,
) -> impl IntoView {
    let presence = use_row_presence(presence, FADE_PRESENCE);
    let definition = action_definition_of(kind);
    let label = target_label_of(definition.target);
    let options = target_options_of(kind).to_vec();
    let value = Memo::new(move |last: Option<&String>| {
        action.with(|action| kept_target_of(action, kind, last))
    });
    view! {
        <div
            class="order-last w-full sm:order-none sm:w-44"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <ChoiceSelect
                label=label
                value=value
                options=options
                on_value_change=on_target_change
                class="w-full"
            />
        </div>
    }
}

#[component]
pub fn ActionRow(
    #[prop(into)] action: Signal<Action>,
    #[prop(into)] on_kind_change: Callback<ActionKind>,
    #[prop(into)] on_change: Callback<Action>,
    #[prop(into)] on_remove: Callback<()>,
) -> impl IntoView {
    let kind = Memo::new(move |_| action.with(|action| action.kind));
    let kind_value = Signal::derive(move || kind.get().to_string());
    let target_kinds = Signal::derive(move || target_kinds_of(kind.get()));
    let targets = use_presence_list(
        target_kinds,
        |kind: &ActionKind| *kind,
        PresenceMode::PopLayout,
    );
    let remove_label = move || {
        let phrase = action.with(action_phrase_of);
        format!("Remove the action {phrase}")
    };
    let change_target = Callback::new(move |target: &'static str| {
        let mut next = action.get_untracked();
        next.target = target.to_string();
        on_change.run(next);
    });
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <ChoiceSelect
                label="Action"
                value=kind_value
                options=action_options()
                on_value_change=on_kind_change
                class="min-w-0 flex-1 sm:w-48 sm:flex-none"
            />
            <For each=move || targets.rows() key=|row| row.key let:row>
                <TargetSlot
                    kind=row.item
                    presence=row.presence
                    action=action
                    on_target_change=change_target
                />
            </For>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                attr:aria-label=remove_label
                on_click=move |_| on_remove.run(())
                class="ms-auto"
            >
                <XIcon />
            </Button>
        </div>
    }
    .into_any()
}
