use gpui::{Empty, FocusHandle};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{PlusIcon, XIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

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

fn add_slot_look() -> Look {
    Look::new()
        .flex()
        .h_9()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_2p5()
        .text_size(px(13.0))
        .text_color(theme().muted_foreground)
        .hairline_border()
        .border_dashed()
        .border_color(theme().foreground.opacity(0.2))
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .hover(|look| {
            look.border_color(theme().foreground.opacity(0.35))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.99))
}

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

fn targets_of(action: &Action) -> Vec<Action> {
    let options = target_options_of(action.kind);
    if options.is_empty() {
        return Vec::new();
    }
    vec![action.clone()]
}

pub struct ChoiceSelect {
    key: Key,
    row_id: Option<String>,
    label: String,
    value: String,
    options: Vec<Choice>,
    look: Look,
    on_value_change: EventHandler<&'static str>,
}

component!(ChoiceSelect);

#[allow(dead_code)]
impl ChoiceSelect {
    #[track_caller]
    pub fn new(options: Vec<Choice>) -> Self {
        Self {
            key: Key::here(),
            row_id: None,
            label: String::new(),
            value: String::new(),
            options,
            look: Look::new(),
            on_value_change: Callback::new(|_| {}),
        }
    }

    /// The first control of this row: `focus_first_control_of` finds it by that name.
    pub fn first_of(mut self, row_id: impl Into<String>) -> Self {
        self.row_id = Some(row_id.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for ChoiceSelect {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            row_id,
            label,
            value,
            options,
            look,
            on_value_change,
            ..
        } = self;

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
        Select::new()
            .items(items)
            .value(Some(value))
            .on_value_change(change_value)
            .child(
                SelectTrigger::new()
                    .look(look)
                    .aria_label(label)
                    .when_some(row_id, |trigger, row_id| {
                        trigger.data(format!("first-control={row_id}"), true)
                    })
                    .child(SelectValue::new()),
            )
            .child(
                SelectContent::new().children(options.into_iter().map(|choice| {
                    SelectItem::new()
                        .key(choice.value)
                        .value(choice.value)
                        .child(choice.label)
                })),
            )
    }
}

pub struct Step {
    key: Key,
    icon: AnyElement,
    title: &'static str,
    hint: &'static str,
    is_last: bool,
    aside: Option<AnyElement>,
    children: Vec<AnyElement>,
}

component!(Step);
ndekoui_gpui::default_new!(Step);

#[allow(dead_code)]
impl Step {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            icon: Empty.into_any_element(),
            title: "",
            hint: "",
            is_last: false,
            aside: None,
            children: Vec::new(),
        }
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = icon.into_any_element();
        self
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn hint(mut self, hint: &'static str) -> Self {
        self.hint = hint;
        self
    }

    pub fn is_last(mut self, is_last: bool) -> Self {
        self.is_last = is_last;
        self
    }

    pub fn aside(mut self, aside: impl IntoElement) -> Self {
        self.aside = Some(aside.into_any_element());
        self
    }
}

impl ParentElement for Step {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Step {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            icon,
            title,
            hint,
            is_last,
            aside,
            children,
            ..
        } = self;

        let has_line = !is_last;
        div()
            .look(
                Look::new()
                    .grid()
                    .grid_columns(&[Track::Rem(2.0), Track::Fr(1.0)])
                    .gap_x_3(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().items_center())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .keycap_3d()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .size_8()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg),
                            )
                            .child(icon),
                    )
                    .when(has_line, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .hairline_l()
                                        .border_color(theme().border)
                                        .my_1p5()
                                        .flex_1(),
                                )
                                .data("aria-hidden", true),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_3().pb_6())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h_8()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_x_3()
                                    .gap_y_1(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(hint),
                                    ),
                            )
                            .children(aside),
                    )
                    .children(children),
            )
    }
}

pub struct AddSlot {
    key: Key,
    label: &'static str,
    on_mounted: EventHandler<FocusHandle>,
    on_add: EventHandler<()>,
}

component!(AddSlot);
ndekoui_gpui::default_new!(AddSlot);

#[allow(dead_code)]
impl AddSlot {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            on_mounted: Callback::new(|_| {}),
            on_add: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn on_mounted(mut self, on_mounted: impl Fn(FocusHandle) + 'static) -> Self {
        self.on_mounted = Callback::new(on_mounted);
        self
    }

    pub fn on_add(mut self, on_add: impl Fn(()) + 'static) -> Self {
        self.on_add = Callback::new(on_add);
        self
    }
}

impl RenderOnce for AddSlot {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            on_mounted,
            on_add,
            ..
        } = self;

        html::button()
            .look(add_slot_look())
            .on_mounted(move |event| on_mounted.call(event))
            .on_click(move |_| on_add.call(()))
            .child(PlusIcon::new().look(Look::new().size_4()))
            .child(label)
    }
}

#[allow(dead_code)]
pub struct RowError {
    key: Key,
    id: String,
    error: Option<&'static str>,
}

component!(RowError);
ndekoui_gpui::default_new!(RowError);

#[allow(dead_code)]
impl RowError {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            error: None,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn error(mut self, error: &'static str) -> Self {
        self.error = Some(error);
        self
    }
}

impl RenderOnce for RowError {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { error, .. } = self;

        let height_presence = use_height_presence(window, cx);
        let has_error = error.is_some();
        let presence = use_presence(window, cx, has_error, height_presence);
        let kept_error = use_hook(window, cx, || CopyValue::new(""));
        if let Some(text) = error {
            kept_error.set(text);
        }
        let shown_error = kept_error.cloned();
        if presence.is_mounted() {
            div()
                .look(cn([
                    Look::new()
                        .text_color(theme().destructive_ink)
                        .overflow_hidden()
                        .text_xs()
                        .line_height(rems(1.0)),
                    presence.look(),
                ]))
                .child(div().look(Look::new().block().pt_1p5()).child(shown_error))
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

#[allow(dead_code)]
struct ValueControl {
    key: Key,
    condition: Condition,
    error: Option<&'static str>,
    error_id: String,
    on_value_change: EventHandler<String>,
}

component!(ValueControl);

#[allow(dead_code)]
impl ValueControl {
    #[track_caller]
    pub fn new(condition: Condition) -> Self {
        Self {
            key: Key::here(),
            condition,
            error: None,
            error_id: String::new(),
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn error(mut self, error: &'static str) -> Self {
        self.error = Some(error);
        self
    }

    pub fn error_id(mut self, error_id: impl Into<String>) -> Self {
        self.error_id = error_id.into();
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for ValueControl {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            condition,
            error,
            on_value_change,
            ..
        } = self;

        let field = field_of(condition.field);
        let is_invalid = error.is_some();
        if field.kind == ValueKind::Choice {
            let label = format!("{} value", field.label);
            let options = field.choices.to_vec();
            let choose = move |choice: &'static str| on_value_change.call(choice.to_string());
            return ChoiceSelect::new(options)
                .look(
                    Look::new()
                        .min_w_0()
                        .flex_1()
                        .sm(|look| look.w_40().flex_none()),
                )
                .label(label)
                .value(condition.value.clone())
                .on_value_change(choose)
                .into_any_element();
        }
        if field.kind == ValueKind::Amount {
            let type_amount = move |text: String| {
                let digits = digits_of(&text);
                on_value_change.call(digits);
            };
            return div()
                .look(
                    Look::new()
                        .relative()
                        .min_w_0()
                        .flex_1()
                        .sm(|look| look.w_32().flex_none()),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .pointer_events_none()
                                .absolute()
                                .left_2p5()
                                .top_1_2()
                                .translate_y(relative(-0.5))
                                .text_size(px(13.0)),
                        )
                        .data("aria-hidden", true)
                        .child("€"),
                )
                .child(
                    Input::new()
                        .look(Look::new().pl_6().tabular())
                        .aria_label("Amount in euros")
                        .aria_invalid(is_invalid)
                        .value(condition.value.clone())
                        .on_value_change(type_amount),
                )
                .into_any_element();
        }
        let type_text = move |text: String| on_value_change.call(text);
        Input::new()
            .look(
                Look::new()
                    .min_w_0()
                    .flex_1()
                    .sm(|look| look.w_40().flex_none()),
            )
            .aria_label("Part of the merchant name")
            .aria_invalid(is_invalid)
            .placeholder("For example: air")
            .value(condition.value.clone())
            .on_value_change(type_text)
            .into_any_element()
    }
}

pub struct ConditionRow {
    key: Key,
    condition: Condition,
    error: Option<&'static str>,
    on_field_change: EventHandler<FieldId>,
    on_change: EventHandler<Condition>,
    on_remove: EventHandler<()>,
}

component!(ConditionRow);

#[allow(dead_code)]
impl ConditionRow {
    #[track_caller]
    pub fn new(condition: Condition) -> Self {
        Self {
            key: Key::here(),
            condition,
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

    pub fn on_field_change(mut self, on_field_change: impl Fn(FieldId) + 'static) -> Self {
        self.on_field_change = Callback::new(on_field_change);
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(Condition) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(()) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for ConditionRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            condition,
            error,
            on_field_change,
            on_change,
            on_remove,
            ..
        } = self;

        let error_id = use_id(window, cx);
        let field = field_of(condition.field);
        let phrase = condition_phrase_of(&condition);
        let remove_label = format!("Remove the condition {phrase}");
        let operator_condition = condition.clone();
        let change_operator = {
            let on_change = on_change.clone();
            move |operator: OperatorId| {
                let mut next = operator_condition.clone();
                next.operator = operator;
                on_change.call(next);
            }
        };
        let value_condition = condition.clone();
        let change_value = move |value: String| {
            let mut next = value_condition.clone();
            next.value = value;
            on_change.call(next);
        };
        div()
            .look(Look::new().flex().flex_col())
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        ChoiceSelect::new(field_options())
                            .look(Look::new().w_calc(0.5, px(-4.0)).sm(|look| look.w_32()))
                            .first_of(condition.id.clone())
                            .label("Field")
                            .value(condition.field)
                            .on_value_change(move |event| on_field_change.call(event)),
                    )
                    .child(
                        ChoiceSelect::new(field.operators.to_vec())
                            .look(
                                Look::new()
                                    .w_calc(0.5, px(-4.0))
                                    .sm(|look| look.w(rems(7.0))),
                            )
                            .label("Comparison")
                            .value(condition.operator)
                            .on_value_change(change_operator),
                    )
                    .child(
                        ValueControl::new(condition.clone())
                            .when_some(error, |parent, error| parent.error(error))
                            .error_id(error_id.clone())
                            .on_value_change(change_value),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().ml_auto())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .aria_label(remove_label)
                            .on_click(move |_| on_remove.call(()))
                            .child(XIcon::new()),
                    ),
            )
            .child(
                RowError::new()
                    .id(error_id)
                    .when_some(error, |parent, error| parent.error(error)),
            )
    }
}

struct TargetSlot {
    key: Key,
    action: Action,
    presence: PresenceRow,
    on_change: EventHandler<Action>,
}

component!(TargetSlot);

impl TargetSlot {
    #[track_caller]
    pub fn new(action: Action, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            action,
            presence,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(Action) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for TargetSlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            action,
            presence,
            on_change,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, FADE_PRESENCE);
        let definition = action_definition_of(action.kind);
        let label = target_label_of(definition.target);
        let options = target_options_of(action.kind).to_vec();
        let value = action.target.clone();
        let change_target = move |target: &'static str| {
            let mut next = action.clone();
            next.target = target.to_string();
            on_change.call(next);
        };
        div()
            .look(cn([
                Look::new()
                    .order(9999)
                    .w_full()
                    .sm(|look| look.order(0).w(rems(11.0))),
                presence.look(),
            ]))
            .child(
                ChoiceSelect::new(options)
                    .look(Look::new().w_full())
                    .label(label)
                    .value(value)
                    .on_value_change(change_target),
            )
            .carried(presence)
    }
}

pub struct ActionRow {
    key: Key,
    action: Action,
    on_kind_change: EventHandler<ActionKind>,
    on_change: EventHandler<Action>,
    on_remove: EventHandler<()>,
}

component!(ActionRow);

#[allow(dead_code)]
impl ActionRow {
    #[track_caller]
    pub fn new(action: Action) -> Self {
        Self {
            key: Key::here(),
            action,
            on_kind_change: Callback::new(|_| {}),
            on_change: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_kind_change(mut self, on_kind_change: impl Fn(ActionKind) + 'static) -> Self {
        self.on_kind_change = Callback::new(on_kind_change);
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(Action) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(()) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for ActionRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            action,
            on_kind_change,
            on_change,
            on_remove,
            ..
        } = self;

        let targets = targets_of(&action);
        let target_rows = use_presence_list(
            window,
            cx,
            &targets,
            |action: &Action| action.kind,
            PresenceMode::PopLayout,
        );
        let target_list = target_rows.rows();
        let phrase = action_phrase_of(&action);
        let remove_label = format!("Remove the action {phrase}");
        div()
            .look(Look::new().flex().flex_wrap().items_center().gap_2())
            .child(
                ChoiceSelect::new(action_options())
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .sm(|look| look.w_48().flex_none()),
                    )
                    .first_of(action.id.clone())
                    .label("Action")
                    .value(action.kind)
                    .on_value_change(move |event| on_kind_change.call(event)),
            )
            .children(target_list.into_iter().map(|row| {
                TargetSlot::new(row.item, row.presence)
                    .key(row.key)
                    .on_change({
                        let on_change = on_change.clone();
                        move |event| on_change.call(event)
                    })
            }))
            .child(
                Button::new()
                    .look(Look::new().ml_auto())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Icon)
                    .aria_label(remove_label)
                    .on_click(move |_| on_remove.call(()))
                    .child(XIcon::new()),
            )
    }
}
