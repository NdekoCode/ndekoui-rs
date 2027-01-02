pub mod data;
pub mod motion_parts;
pub mod rule_model;
pub mod rule_parts;
pub mod save_button;

use gpui::{ClickEvent, Empty, FocusHandle, Role};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{ArrowRightIcon, FilterIcon, ZapIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
    use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html, page};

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

fn card_surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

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

fn advance(current: SaveStatus, status: Signal<SaveStatus>) {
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
    page::focus_on(&format!("first-control={row_id}"));
}

fn focus_slot(slot: Option<FocusHandle>) {
    let Some(node) = slot else {
        return;
    };
    spawn(async move {
        control::focus(&node);
    });
}

fn next_id_of(next_id: CopyValue<u32>, prefix: &str) -> String {
    let number = next_id.cloned();
    next_id.set(number + 1);
    format!("{prefix}-{number}")
}

struct MatchSwitch {
    key: Key,
    value: MatchMode,
    on_value_change: EventHandler<MatchMode>,
}

component!(MatchSwitch);

impl MatchSwitch {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: "",
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn value(mut self, value: MatchMode) -> Self {
        self.value = value;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(MatchMode) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for MatchSwitch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value,
            on_value_change,
            ..
        } = self;

        let change_value = move |next: String| {
            if let Some(mode) = match_mode_of(&next) {
                on_value_change.call(mode);
            }
        };
        Tabs::new()
            .value(value)
            .on_value_change(change_value)
            .child(
                TabsList::new()
                    .variant(TabsListVariant::Segmented)
                    .aria_label("Conditions to match")
                    .children(MATCH_MODES.iter().map(|mode| {
                        TabsTab::new()
                            .key(mode.value)
                            .value(mode.value)
                            .child(mode.label)
                    })),
            )
    }
}

struct SwapLabel {
    key: Key,
    label: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapLabel);

impl SwapLabel {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            label: "",
            presence,
            motion,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for SwapLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div().look(presence.look()).child(label).carried(presence)
    }
}

struct ActiveLabel {
    key: Key,
    is_active: bool,
}

component!(ActiveLabel);

impl ActiveLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_active: false,
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

impl RenderOnce for ActiveLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_active, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let variants = swap_variants_of(should_reduce_motion());
        let label = active_label_of(is_active);
        let labels = use_swap(window, cx, &label, |label: &&'static str| *label);
        let label_list = labels.rows();
        div()
            .look(Look::new().relative().flex().w_12())
            .children(label_list.into_iter().map(|row| {
                SwapLabel::new(row.presence, variants)
                    .key(row.key)
                    .label(row.item)
            }))
    }
}

struct ConditionItem {
    key: Key,
    condition: Condition,
    presence: PresenceRow,
    motion: PresenceMotion,
    error: Option<&'static str>,
    on_field_change: EventHandler<(String, FieldId)>,
    on_change: EventHandler<Condition>,
    on_remove: EventHandler<String>,
}

component!(ConditionItem);

impl ConditionItem {
    #[track_caller]
    pub fn new(condition: Condition, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            condition,
            presence,
            motion,
            error: None,
            on_field_change: Callback::new(|_| {}),
            on_change: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn error(mut self, error: &'static str) -> Self {
        self.error = Some(error);
        self
    }

    pub fn on_field_change(
        mut self,
        on_field_change: impl Fn((String, FieldId)) + 'static,
    ) -> Self {
        self.on_field_change = Callback::new(on_field_change);
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(Condition) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for ConditionItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            condition,
            presence,
            motion,
            error,
            on_field_change,
            on_change,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let id = condition.id.clone();
        let field_row_id = id.clone();
        let remove_row_id = id.clone();
        html::tag()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .data(format!("rule-row={id}"), true)
            .child(
                div().look(Look::new().pb_2()).child(
                    ConditionRow::new(condition)
                        .when_some(error, |parent, error| parent.error(error))
                        .on_field_change(move |field: FieldId| {
                            on_field_change.call((field_row_id.clone(), field))
                        })
                        .on_change(move |event| on_change.call(event))
                        .on_remove(move |()| on_remove.call(remove_row_id.clone())),
                ),
            )
            .carried(presence)
    }
}

struct ActionItem {
    key: Key,
    action: Action,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_kind_change: EventHandler<(String, ActionKind)>,
    on_change: EventHandler<Action>,
    on_remove: EventHandler<String>,
}

component!(ActionItem);

impl ActionItem {
    #[track_caller]
    pub fn new(action: Action, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            action,
            presence,
            motion,
            on_kind_change: Callback::new(|_| {}),
            on_change: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_kind_change(
        mut self,
        on_kind_change: impl Fn((String, ActionKind)) + 'static,
    ) -> Self {
        self.on_kind_change = Callback::new(on_kind_change);
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(Action) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for ActionItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            action,
            presence,
            motion,
            on_kind_change,
            on_change,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let id = action.id.clone();
        let kind_row_id = id.clone();
        let remove_row_id = id.clone();
        html::tag()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .data(format!("rule-row={id}"), true)
            .child(
                div().look(Look::new().pb_2()).child(
                    ActionRow::new(action)
                        .on_kind_change(move |kind: ActionKind| {
                            on_kind_change.call((kind_row_id.clone(), kind))
                        })
                        .on_change(move |event| on_change.call(event))
                        .on_remove(move |()| on_remove.call(remove_row_id.clone())),
                ),
            )
            .carried(presence)
    }
}

pub struct Automations01 {
    key: Key,
}

component!(Automations01);
ndekoui_gpui::default_new!(Automations01);

#[allow(dead_code)]
impl Automations01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Automations01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rule = use_signal(window, cx, initial_rule);
        let saved_rule = use_signal(window, cx, initial_rule);
        let status = use_signal(window, cx, || SaveStatus::Idle);
        let shows_errors = use_signal(window, cx, || false);
        let is_active = use_signal(window, cx, || true);
        let next_id = use_hook(window, cx, || CopyValue::new(FIRST_FREE_ID));
        let add_condition_node = use_signal(window, cx, || None::<FocusHandle>);
        let add_action_node = use_signal(window, cx, || None::<FocusHandle>);
        let height_presence = use_height_presence(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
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
        let match_presence = use_presence(window, cx, has_several_conditions, switch_variants);
        let condition_rows = use_presence_list(
            window,
            cx,
            &current.conditions,
            |condition: &Condition| condition.id.clone(),
            PresenceMode::Sync,
        );
        let condition_list = condition_rows.rows();
        let action_rows = use_presence_list(
            window,
            cx,
            &current.actions,
            |action: &Action| action.id.clone(),
            PresenceMode::Sync,
        );
        let action_list = action_rows.rows();

        use_cleanup_effect(window, cx, {
            let status = status.clone();
            move || {
                let current = status();
                if current == SaveStatus::Idle {
                    return;
                }
                let next = {
                    let current = current.clone();
                    let status = status.clone();
                    move || advance(current, status)
                };
                let delay = delay_of(current);
                let timer = start_timeout(next, delay);
                on_cleanup(move || timer.clear());
            }
        });

        let change_trigger = {
            let rule = rule.clone();
            move |trigger: TriggerId| {
                rule.with_mut(|rule| rule.trigger = trigger);
            }
        };
        let change_match = {
            let rule = rule.clone();
            move |match_mode: MatchMode| {
                rule.with_mut(|rule| rule.match_mode = match_mode);
            }
        };
        let add_condition = {
            let next_id = next_id.clone();
            let rule = rule.clone();
            move |()| {
                let id = next_id_of(next_id, "condition");
                let field = unused_field_of(&rule.read().conditions);
                let condition = condition_for_field(&id, field);
                rule.with_mut(|rule| rule.conditions.push(condition));
                focus_first_control_of(&id);
            }
        };
        let change_condition = {
            let rule = rule.clone();
            move |condition: Condition| {
                rule.with_mut(|rule| {
                    rule.conditions = replaced_by_id(&rule.conditions, &condition);
                });
            }
        };
        let change_condition_field = {
            let rule = rule.clone();
            move |(id, field): (String, FieldId)| {
                let condition = condition_for_field(&id, field);
                rule.with_mut(|rule| {
                    rule.conditions = replaced_by_id(&rule.conditions, &condition);
                });
            }
        };
        let remove_condition = {
            let add_condition_node = add_condition_node.clone();
            let rule = rule.clone();
            move |id: String| {
                rule.with_mut(|rule| {
                    rule.conditions = without_id(&rule.conditions, &id);
                });
                focus_slot(add_condition_node());
            }
        };
        let add_action = {
            let rule = rule.clone();
            move |()| {
                let id = next_id_of(next_id, "action");
                let kind = unused_action_kind_of(&rule.read().actions);
                let action = action_for_kind(&id, kind);
                rule.with_mut(|rule| rule.actions.push(action));
                focus_first_control_of(&id);
            }
        };
        let change_action = {
            let rule = rule.clone();
            move |action: Action| {
                rule.with_mut(|rule| {
                    rule.actions = replaced_by_id(&rule.actions, &action);
                });
            }
        };
        let change_action_kind = {
            let rule = rule.clone();
            move |(id, kind): (String, ActionKind)| {
                let action = action_for_kind(&id, kind);
                rule.with_mut(|rule| {
                    rule.actions = replaced_by_id(&rule.actions, &action);
                });
            }
        };
        let remove_action = {
            let add_action_node = add_action_node.clone();
            let rule = rule.clone();
            move |id: String| {
                rule.with_mut(|rule| rule.actions = without_id(&rule.actions, &id));
                focus_slot(add_action_node());
            }
        };
        let discard = {
            let rule = rule.clone();
            let saved_rule = saved_rule.clone();
            let shows_errors = shows_errors.clone();
            move |_: ClickEvent| {
                let saved = saved_rule();
                rule.set(saved);
                shows_errors.set(false);
            }
        };
        let save = {
            let status = status.clone();
            move |()| {
                if !errors.is_empty() {
                    shows_errors.set(true);
                    return;
                }
                shows_errors.set(false);
                let latest = rule();
                saved_rule.set(latest);
                status.set(SaveStatus::Saving);
            }
        };
        let match_aside = if match_presence.is_mounted() {
            div()
                .look(match_presence.look())
                .child(
                    MatchSwitch::new()
                        .value(current.match_mode)
                        .on_value_change(change_match),
                )
                .carried(match_presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        };
        let card_look = cn([
            card_surface_look(),
            Look::new().p_4().pb_0().sm(|look| look.p_6().pb_0()),
        ]);
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .min_h(vh(100.0))
                    .w_full(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .w_full()
                            .max_w(rems(48.0))
                            .flex_col()
                            .gap_5()
                            .px_4()
                            .py_6()
                            .md(|look| look.px_6().py_10()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(WORKSPACE_LINE),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .justify_between()
                                            .gap_x_4()
                                            .gap_y_2(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_lg()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance(),
                                            )
                                            .child(RULE_NAME),
                                    )
                                    .child(
                                        html::label()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .cursor_pointer()
                                                    .items_center()
                                                    .gap_2()
                                                    .text_size(px(13.0)),
                                            )
                                            .child(
                                                Switch::new()
                                                    .checked(is_active())
                                                    .on_checked_change({
                                                        let is_active = is_active.clone();
                                                        move |checked: bool| is_active.set(checked)
                                                    }),
                                            )
                                            .child(ActiveLabel::new().is_active(is_active())),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(card_look)
                            .child(
                                Step::new()
                                    .icon(ZapIcon::new().into_any_element())
                                    .title("When")
                                    .hint("The event that starts the rule")
                                    .child(
                                        ChoiceSelect::new(trigger_choices())
                                            .look(Look::new().sm(|look| look.w_64()))
                                            .label("Event")
                                            .value(current.trigger)
                                            .on_value_change(change_trigger),
                                    ),
                            )
                            .child(
                                Step::new()
                                    .icon(FilterIcon::new().into_any_element())
                                    .title("If")
                                    .hint(conditions_hint)
                                    .aside(match_aside)
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col())
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col())
                                                    .role(Role::List)
                                                    .aria_label("Conditions")
                                                    .children(condition_list.into_iter().map(
                                                        |row| {
                                                            ConditionItem::new(
                                                                row.item,
                                                                row.presence,
                                                                height_presence,
                                                            )
                                                            .key(row.key.clone())
                                                            .when_some(
                                                                shown_errors.get(&row.key).copied(),
                                                                |parent, error| parent.error(error),
                                                            )
                                                            .on_field_change(change_condition_field)
                                                            .on_change(change_condition)
                                                            .on_remove(remove_condition)
                                                        },
                                                    )),
                                            )
                                            .child(
                                                AddSlot::new()
                                                    .label("Add condition")
                                                    .on_mounted(move |event: FocusHandle| {
                                                        add_condition_node.set(Some(event))
                                                    })
                                                    .on_add(add_condition),
                                            ),
                                    ),
                            )
                            .child(
                                Step::new()
                                    .icon(ArrowRightIcon::new().into_any_element())
                                    .title("Then")
                                    .hint("What happens, in this order")
                                    .is_last(true)
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col())
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col())
                                                    .role(Role::List)
                                                    .aria_label("Actions")
                                                    .children(action_list.into_iter().map(|row| {
                                                        ActionItem::new(
                                                            row.item,
                                                            row.presence,
                                                            height_presence,
                                                        )
                                                        .key(row.key.clone())
                                                        .on_kind_change(change_action_kind)
                                                        .on_change(change_action)
                                                        .on_remove(remove_action)
                                                    })),
                                            )
                                            .child(
                                                AddSlot::new()
                                                    .label("Add action")
                                                    .on_mounted(move |event: FocusHandle| {
                                                        add_action_node.set(Some(event))
                                                    })
                                                    .on_add(add_action),
                                            )
                                            .child(
                                                RowError::new()
                                                    .id("automations-01-actions-error")
                                                    .when_some(actions_error, |parent, error| {
                                                        parent.error(error)
                                                    }),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.025))
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .rounded(theme().radius_xl)
                                    .px_4()
                                    .py_3(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("The rule reads"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .line_height(relative(1.625)),
                                    )
                                    .child(sentence),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_end()
                                    .gap_2(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .mr_auto()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .role(Role::Status)
                                    .child(footer_note),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .disabled(is_clean)
                                    .on_click(discard)
                                    .child("Discard"),
                            )
                            .child(
                                SaveButton::new(status())
                                    .idle_label("Save rule")
                                    .disabled(is_clean)
                                    .on_save(save),
                            ),
                    ),
            )
    }
}
