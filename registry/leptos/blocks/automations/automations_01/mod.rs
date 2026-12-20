pub mod data;
pub mod motion_parts;
pub mod rule_model;
pub mod rule_parts;
pub mod save_button;

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{ArrowRightIcon, FilterIcon, ZapIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
    use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::switch::Switch;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use self::data::{
    Action, ActionKind, Choice, Condition, FieldId, MATCH_MODES, MatchMode, RULE_NAME, Rule,
    TRIGGERS, Trigger, TriggerId, WORKSPACE_LINE, initial_rule,
};
use self::motion_parts::use_height_presence;
use self::rule_model::{
    ACTIONS_ERROR_KEY, RowItem, RuleErrors, action_for_kind, condition_for_field, errors_of,
    replaced_by_id, sentence_of, unused_action_kind_of, unused_field_of, without_id,
};
use self::rule_parts::{ActionRow, AddSlot, ChoiceSelect, ConditionRow, RowError, Step};
use self::save_button::{SaveButton, SaveStatus, swap_variants_of};

const CARD_SURFACE: &str = "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.03]";

const SAVING_MS: u64 = 800;

const SAVED_HOLD_MS: u64 = 1200;

const FIRST_FREE_ID: u32 = 3;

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

fn match_tab_of(mode: &'static Choice) -> impl IntoView + use<> {
    let value = mode.value;
    let text = mode.label;
    view! { <TabsTab value=value>{text}</TabsTab> }
}

/// The row of `items` whose id is `id`, if it is still in the list.
fn found_by_id<T: RowItem + Clone>(items: &[T], id: &str) -> Option<T> {
    let found = items.iter().find(|item| item.id() == id);
    found.cloned()
}

/// Puts the focus on the first control of the row `row_id` marks.
fn focus_first_control_of(row_id: &str) {
    let selector = format!("[data-rule-row=\"{row_id}\"]");
    let row = document().query_selector(&selector).ok().flatten();
    let Some(row) = row else {
        return;
    };
    let control = row.query_selector("button, input").ok().flatten();
    let control = control.and_then(|control| control.dyn_into::<HtmlElement>().ok());
    if let Some(control) = control {
        let _ = control.focus();
    }
}

fn focus_slot(slot: NodeRef<html::Button>) {
    let Some(button) = slot.get_untracked() else {
        return;
    };
    let _ = button.focus();
}

fn next_id_of(next_id: StoredValue<u32>, prefix: &str) -> String {
    let number = next_id.get_value();
    next_id.set_value(number + 1);
    format!("{prefix}-{number}")
}

#[component]
fn MatchSwitch(
    #[prop(into)] value: Signal<MatchMode>,
    #[prop(into)] on_value_change: Callback<MatchMode>,
) -> impl IntoView {
    let tab_value = Signal::derive(move || value.get().to_string());
    let change_value = move |next: String| {
        if let Some(mode) = match_mode_of(&next) {
            on_value_change.run(mode);
        }
    };
    let tabs = move || {
        let tabs = MATCH_MODES.iter().map(match_tab_of);
        tabs.collect_view()
    };
    view! {
        <Tabs value=tab_value on_value_change=change_value>
            <TabsList variant=TabsListVariant::Segmented attr:aria-label="Conditions to match">
                {tabs}
            </TabsList>
        </Tabs>
    }
}

/// One state's word, entering and leaving its place.
#[component]
fn SwapLabel(
    label: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span style=move || presence.style() node_ref=presence.node()>
            {label}
        </span>
    }
}

#[component]
fn ActiveLabel(#[prop(into)] is_active: Signal<bool>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let label = Signal::derive(move || active_label_of(is_active.get()));
    let labels = use_swap(label, |label: &&'static str| *label);
    view! {
        <span class="relative inline-flex w-12">
            <For each=move || labels.rows() key=|row| row.key let:row>
                <SwapLabel label=row.item presence=row.presence motion=variants />
            </For>
        </span>
    }
}

/// One condition of the list, opening and closing its height. It follows
/// its condition in the rule, and keeps the last one it drew while it
/// leaves.
#[component]
fn ConditionItem(
    condition: Condition,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    rule: RwSignal<Rule>,
    errors: Memo<RuleErrors>,
    on_field_change: Callback<(String, FieldId)>,
    on_change: Callback<Condition>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let id = condition.id.clone();
    let lookup_id = id.clone();
    let current = Memo::new(move |last: Option<&Condition>| {
        let found = rule.with(|rule| found_by_id(&rule.conditions, &lookup_id));
        let kept = last.cloned().unwrap_or_else(|| condition.clone());
        found.unwrap_or(kept)
    });
    let error_key = id.clone();
    let error = Signal::derive(move || errors.with(|errors| errors.get(&error_key).copied()));
    let field_row_id = id.clone();
    let change_field = Callback::new(move |field: FieldId| {
        on_field_change.run((field_row_id.clone(), field));
    });
    let remove_row_id = id.clone();
    let remove = Callback::new(move |()| on_remove.run(remove_row_id.clone()));
    view! {
        <li
            data-rule-row=id
            class="overflow-hidden"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <div class="pb-2">
                <ConditionRow
                    condition=current
                    error=error
                    on_field_change=change_field
                    on_change=on_change
                    on_remove=remove
                />
            </div>
        </li>
    }
}

/// One action of the list, opening and closing its height. It follows its
/// action in the rule, and keeps the last one it drew while it leaves.
#[component]
fn ActionItem(
    action: Action,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    rule: RwSignal<Rule>,
    on_kind_change: Callback<(String, ActionKind)>,
    on_change: Callback<Action>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let id = action.id.clone();
    let lookup_id = id.clone();
    let current = Memo::new(move |last: Option<&Action>| {
        let found = rule.with(|rule| found_by_id(&rule.actions, &lookup_id));
        let kept = last.cloned().unwrap_or_else(|| action.clone());
        found.unwrap_or(kept)
    });
    let kind_row_id = id.clone();
    let change_kind = Callback::new(move |kind: ActionKind| {
        on_kind_change.run((kind_row_id.clone(), kind));
    });
    let remove_row_id = id.clone();
    let remove = Callback::new(move |()| on_remove.run(remove_row_id.clone()));
    view! {
        <li
            data-rule-row=id
            class="overflow-hidden"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <div class="pb-2">
                <ActionRow
                    action=current
                    on_kind_change=change_kind
                    on_change=on_change
                    on_remove=remove
                />
            </div>
        </li>
    }
}

/// A rule builder for spending: when an event happens, if its conditions
/// hold, run its actions. The rule reads back as one sentence, and saving
/// shows what is missing before it confirms.
#[component]
pub fn Automations01() -> impl IntoView {
    let rule = RwSignal::new(initial_rule());
    let saved_rule = RwSignal::new(initial_rule());
    let status = RwSignal::new(SaveStatus::Idle);
    let shows_errors = RwSignal::new(false);
    let is_active = RwSignal::new(true);
    let next_id = StoredValue::new(FIRST_FREE_ID);
    let add_condition_ref = NodeRef::<html::Button>::new();
    let add_action_ref = NodeRef::<html::Button>::new();
    let height_presence = use_height_presence();
    let should_reduce_motion = use_prefers_reduced_motion();
    let switch_variants = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let errors = Memo::new(move |_| rule.with(errors_of));
    let shown_errors = Memo::new(move |_| shown_errors_of(errors.get(), shows_errors.get()));
    let is_dirty = Memo::new(move |_| rule.with(|rule| saved_rule.with(|saved| rule != saved)));
    let is_clean = Signal::derive(move || !is_dirty.get());
    let condition_count = Memo::new(move |_| rule.with(|rule| rule.conditions.len()));
    let has_several_conditions = Signal::derive(move || condition_count.get() > 1);
    let match_mode = Memo::new(move |_| rule.with(|rule| rule.match_mode));
    let conditions_hint =
        Signal::derive(move || conditions_hint_of(condition_count.get(), match_mode.get()));
    let trigger = Signal::derive(move || rule.with(|rule| rule.trigger.to_string()));
    let sentence = move || rule.with(sentence_of);
    let footer_note = move || footer_note_of(is_dirty.get(), status.get());
    let actions_error =
        Signal::derive(move || shown_errors.with(|errors| errors.get(ACTIONS_ERROR_KEY).copied()));
    let conditions = Signal::derive(move || rule.with(|rule| rule.conditions.clone()));
    let actions = Signal::derive(move || rule.with(|rule| rule.actions.clone()));
    let condition_rows = use_presence_list(
        conditions,
        |condition: &Condition| condition.id.clone(),
        PresenceMode::Sync,
    );
    let action_rows = use_presence_list(
        actions,
        |action: &Action| action.id.clone(),
        PresenceMode::Sync,
    );
    let match_presence = use_presence(has_several_conditions, switch_variants);
    let active = Signal::from(is_active);

    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let current = status.get();
        if current == SaveStatus::Idle {
            return;
        }
        let advance = move || {
            let next = status_after(current);
            status.set(next);
        };
        let delay = delay_of(current);
        let timer = start_timeout(advance, delay);
        on_cleanup(move || timer.clear());
    });

    let change_trigger = Callback::new(move |trigger: TriggerId| {
        rule.update(|rule| rule.trigger = trigger);
    });
    let change_match = Callback::new(move |match_mode: MatchMode| {
        rule.update(|rule| rule.match_mode = match_mode);
    });
    let add_condition = Callback::new(move |()| {
        let id = next_id_of(next_id, "condition");
        let field = rule.with_untracked(|rule| unused_field_of(&rule.conditions));
        let condition = condition_for_field(&id, field);
        rule.update(|rule| rule.conditions.push(condition));
        request_animation_frame(move || focus_first_control_of(&id));
    });
    let change_condition = Callback::new(move |condition: Condition| {
        rule.update(|rule| rule.conditions = replaced_by_id(&rule.conditions, &condition));
    });
    let change_condition_field = Callback::new(move |(id, field): (String, FieldId)| {
        let condition = condition_for_field(&id, field);
        change_condition.run(condition);
    });
    let remove_condition = Callback::new(move |id: String| {
        rule.update(|rule| rule.conditions = without_id(&rule.conditions, &id));
        focus_slot(add_condition_ref);
    });
    let add_action = Callback::new(move |()| {
        let id = next_id_of(next_id, "action");
        let kind = rule.with_untracked(|rule| unused_action_kind_of(&rule.actions));
        let action = action_for_kind(&id, kind);
        rule.update(|rule| rule.actions.push(action));
        request_animation_frame(move || focus_first_control_of(&id));
    });
    let change_action = Callback::new(move |action: Action| {
        rule.update(|rule| rule.actions = replaced_by_id(&rule.actions, &action));
    });
    let change_action_kind = Callback::new(move |(id, kind): (String, ActionKind)| {
        let action = action_for_kind(&id, kind);
        change_action.run(action);
    });
    let remove_action = Callback::new(move |id: String| {
        rule.update(|rule| rule.actions = without_id(&rule.actions, &id));
        focus_slot(add_action_ref);
    });
    let discard = move |_: ev::MouseEvent| {
        let saved = saved_rule.get_untracked();
        rule.set(saved);
        shows_errors.set(false);
    };
    let save = Callback::new(move |()| {
        let has_errors = errors.with_untracked(|errors| !errors.is_empty());
        if has_errors {
            shows_errors.set(true);
            return;
        }
        shows_errors.set(false);
        let current = rule.get_untracked();
        saved_rule.set(current);
        status.set(SaveStatus::Saving);
    });
    let change_active = move |checked: bool| is_active.set(checked);
    let match_value = Signal::from(match_mode);
    let match_aside = move || {
        view! {
            <Show when=move || match_presence.is_mounted()>
                <div style=move || match_presence.style() node_ref=match_presence.node()>
                    <MatchSwitch value=match_value on_value_change=change_match />
                </div>
            </Show>
        }
    };
    let card_class = format!("{CARD_SURFACE} p-4 pb-0 sm:p-6 sm:pb-0");
    let status_signal = Signal::from(status);
    view! {
        <div class="bg-background text-foreground min-h-dvh w-full">
            <div class="mx-auto flex w-full max-w-3xl flex-col gap-5 px-4 py-6 md:px-6 md:py-10">
                <header class="flex flex-col gap-1">
                    <p class="text-muted-foreground text-xs">{WORKSPACE_LINE}</p>
                    <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
                        <h1 class="text-lg font-semibold text-balance">{RULE_NAME}</h1>
                        <label class="flex cursor-pointer items-center gap-2 text-[13px]">
                            <Switch checked=active on_checked_change=change_active />
                            <ActiveLabel is_active=active />
                        </label>
                    </div>
                </header>
                <div class=card_class>
                    <Step icon=ZapIcon title="When" hint="The event that starts the rule">
                        <ChoiceSelect
                            label="Event"
                            value=trigger
                            options=trigger_choices()
                            on_value_change=change_trigger
                            class="sm:w-64"
                        />
                    </Step>
                    <Step icon=FilterIcon title="If" hint=conditions_hint aside=match_aside>
                        <div class="flex flex-col">
                            <ul aria-label="Conditions" class="flex flex-col">
                                <For
                                    each=move || condition_rows.rows()
                                    key=|row| row.key.clone()
                                    let:row
                                >
                                    <ConditionItem
                                        condition=row.item
                                        presence=row.presence
                                        motion=height_presence
                                        rule=rule
                                        errors=shown_errors
                                        on_field_change=change_condition_field
                                        on_change=change_condition
                                        on_remove=remove_condition
                                    />
                                </For>
                            </ul>
                            <AddSlot
                                node_ref=add_condition_ref
                                label="Add condition"
                                on_add=add_condition
                            />
                        </div>
                    </Step>
                    <Step
                        icon=ArrowRightIcon
                        title="Then"
                        hint="What happens, in this order"
                        is_last=true
                    >
                        <div class="flex flex-col">
                            <ol aria-label="Actions" class="flex flex-col">
                                <For
                                    each=move || action_rows.rows()
                                    key=|row| row.key.clone()
                                    let:row
                                >
                                    <ActionItem
                                        action=row.item
                                        presence=row.presence
                                        motion=height_presence
                                        rule=rule
                                        on_kind_change=change_action_kind
                                        on_change=change_action
                                        on_remove=remove_action
                                    />
                                </For>
                            </ol>
                            <AddSlot node_ref=add_action_ref label="Add action" on_add=add_action />
                            <RowError id="automations-01-actions-error" error=actions_error />
                        </div>
                    </Step>
                </div>
                <section
                    aria-labelledby="automations-01-sentence"
                    class="bg-foreground/[0.025] flex flex-col gap-1 rounded-xl px-4 py-3"
                >
                    <h2 id="automations-01-sentence" class="text-muted-foreground text-xs">
                        "The rule reads"
                    </h2>
                    <p class="text-[13px] leading-relaxed text-pretty">{sentence}</p>
                </section>
                <div class="flex flex-wrap items-center justify-end gap-2">
                    <p role="status" class="text-muted-foreground me-auto text-xs">
                        {footer_note}
                    </p>
                    <Button variant=ButtonVariant::Ghost disabled=is_clean on_click=discard>
                        "Discard"
                    </Button>
                    <SaveButton
                        status=status_signal
                        idle_label="Save rule"
                        disabled=is_clean
                        on_save=save
                    />
                </div>
            </div>
        </div>
    }
    .into_any()
}
