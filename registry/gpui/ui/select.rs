#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::rc::Rc;

use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::{
    Attributes, FocusEvents, Held, name_from_label, text_of, use_focus_events, use_focus_handle,
    use_held,
};
use ndekoui_gpui::field_scope::{ControlChecks, FieldScope, Validity, mark_field};
use ndekoui_gpui::focus_trap::InitialFocusTarget;
use ndekoui_gpui::icons::ChevronsUpDownIcon;
use ndekoui_gpui::layer::{
    BareButton, Layer, LayerOptions, Row, Rows, Spot, anchor_probe, button_with_focus,
    float_beside, floating, mark_trigger, parts, typeahead_entries, use_anchor, use_focus_out,
    use_layer, use_popup_focus, use_rows, use_stage,
};
use ndekoui_gpui::look::Boxed;
use ndekoui_gpui::popup::{InteractionType, OpenChangeReason};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::select::{has_selected_value, selected_label};
use ndekoui_gpui::time::now_ms;
use ndekoui_gpui::typeahead::{TypeaheadEntry, TypeaheadKeys, TypeaheadOptions, use_typeahead};

pub use ndekoui_gpui::position::{Align, Side};
pub use ndekoui_gpui::select::ItemLabel;

use crate::components::lib::recipes::{
    ControlSize, control_recipe, menu_item, menu_label, menu_popup, menu_separator,
};
use crate::components::ui::dialog::without_reason;
use crate::components::ui::dropdown_menu::ChosenMark;
use crate::components::ui::popover::plain_part;

const EXIT_MS: u64 = 100;

/// A press that opens the list does not choose the item that comes under the pointer.
const PRESS_GRACE_MS: f64 = 200.0;

const NOTHING_CHOSEN: &str = "Please select an item in the list.";

type LabelView = Callback<String, AnyElement>;

#[derive(Clone, Copy)]
struct SelectContext {
    layer: Layer,
    rows: Rows,
    value: Held<Option<String>>,
    /// The values of the rows, in their order. They are known once the list has been drawn.
    values: CopyValue<Vec<String>>,
    items: CopyValue<Vec<ItemLabel>>,
    label_view: CopyValue<Option<LabelView>>,
    id: CopyValue<Option<SharedString>>,
    opened_at: CopyValue<f64>,
    starts: CopyValue<bool>,
    field: Option<FieldScope>,
    is_disabled: bool,
    is_read_only: bool,
    is_modal: bool,
}

impl SelectContext {
    fn open(&self, is_from_key: bool) {
        self.opened_at.set(now_ms());
        self.starts.set(true);
        self.layer.set_opened_with(is_from_key);
        self.layer.change(true, OpenChangeReason::TriggerPress);
    }

    fn is_just_open(&self) -> bool {
        let elapsed = now_ms() - self.opened_at.get();
        elapsed < PRESS_GRACE_MS
    }

    fn set_value(&self, value: &str) {
        let next = Some(value.to_string());
        let is_same = self.value.peek() == next;
        if is_same || self.is_read_only {
            return;
        }
        self.value.change(next);
        if let Some(field) = self.field {
            field.change(value);
        }
    }

    fn choose(&self, value: &str) {
        self.set_value(value);
        self.layer.change(false, OpenChangeReason::ItemPress);
    }

    fn chosen_row(&self) -> Option<usize> {
        let value = self.value.peek()?;
        let values = self.values.peek();
        values.iter().position(|known| *known == value)
    }

    /// Goes to the chosen row, or to the first one when the keys opened the list.
    fn start_on_choice(&self, rows: &[Row], is_first_draw: bool, window: &mut Window) {
        if !self.starts.get() {
            return;
        }
        if is_first_draw {
            window.request_animation_frame();
            return;
        }
        self.starts.set(false);
        let chosen = self.chosen_row();
        if chosen.is_some() {
            self.rows.reach(chosen);
            return;
        }
        let is_from_key = self.layer.opened_with() == Some(InteractionType::Keyboard);
        if is_from_key {
            self.rows.reach_edge(rows, false);
        }
    }

    fn key_down(&self, event: &KeyDownEvent) -> bool {
        let key = event.keystroke.key.as_str();
        match key {
            "enter" | "space" => {
                if !event.is_held {
                    self.rows.press();
                }
                true
            }
            _ => self.rows.step(key),
        }
    }

    fn blur(&self) {
        let Some(field) = self.field else {
            return;
        };
        if self.layer.is_open() {
            return;
        }
        let value = self.value.peek().unwrap_or_default();
        field.blur(&value);
    }
}

/// What a control that holds a choice answers to its `Field`.
pub(crate) fn choice_checks(value: &str, is_required: bool, is_editable: bool) -> ControlChecks {
    let is_missing = is_required && value.is_empty();
    let mut message = String::new();
    if is_missing {
        message = NOTHING_CHOSEN.to_string();
    }
    ControlChecks {
        validity: Validity {
            value_missing: is_missing,
            valid: Some(!is_missing),
            ..Validity::default()
        },
        message,
        will_validate: is_editable,
    }
}

/// Tells the `Field` around a control what the control holds.
#[track_caller]
pub(crate) fn use_choice_in_field(
    window: &mut Window,
    cx: &mut App,
    field: Option<FieldScope>,
    value: String,
    checks: impl Fn(&str) -> ControlChecks + 'static,
) {
    if let Some(field) = field {
        field.register(&value, checks);
    }
    use_reactive_effect(window, cx, value, move |value| {
        if let Some(field) = field {
            field.show(&value);
        }
    });
}

ndekoui_gpui::control! {
    Select as "select" {
        props {
            default_open: bool = false,
            items: Vec<ItemLabel> = Vec::new(),
            disabled: bool = false,
            read_only: bool = false,
            required: bool = false,
            modal: bool = true,
        }
        options {
            value: Option<String>,
            open: bool,
            label_view: LabelView,
        }
        texts { default_value, name }
        events {
            on_value_change(Option<String>),
            on_open_change(bool),
        }
    }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_layer(
            window,
            cx,
            LayerOptions {
                open: self.open,
                default_open: self.default_open,
                on_open_change: without_reason(self.on_open_change),
            },
        );
        let field = try_use_context::<FieldScope>(window, cx);
        let is_field_disabled = field.is_some_and(FieldScope::is_disabled);
        let default_value = self.default_value.map(String::from);
        let is_disabled = self.disabled || is_field_disabled;
        let is_required = self.required;
        let is_editable = !is_disabled && !self.read_only;
        let context = SelectContext {
            layer,
            rows: use_rows(window, cx),
            value: use_held(
                window,
                cx,
                self.value,
                || default_value,
                self.on_value_change,
            ),
            values: use_hook(window, cx, || CopyValue::new(Vec::new())),
            items: use_hook(window, cx, || CopyValue::new(Vec::new())),
            label_view: use_hook(window, cx, || CopyValue::new(None)),
            id: use_hook(window, cx, || CopyValue::new(None)),
            opened_at: use_hook(window, cx, || CopyValue::new(0.0)),
            starts: use_hook(window, cx, || CopyValue::new(true)),
            field,
            is_disabled,
            is_read_only: self.read_only,
            is_modal: self.modal,
        };
        context.items.set(self.items);
        context.label_view.set(self.label_view);
        context.id.set(self.attributes.name());
        let value = context.value.get().unwrap_or_default();
        use_choice_in_field(window, cx, field, value, move |value| {
            choice_checks(value, is_required, is_editable)
        });
        provide(layer, provide(context, parts(self.children)))
    }
}

fn select_trigger() -> Look {
    let theme = theme();
    Look::new()
        .flex()
        .cursor_pointer()
        .items_center()
        .justify_between()
        .gap_2()
        .text_left()
        .when_data("popup-open", move |look| {
            look.border_color(theme.foreground.opacity(0.3))
        })
        .when_data("placeholder", move |look| {
            look.text_color(theme.muted_foreground.opacity(0.75))
        })
        .svg_look(|look| look.flex_shrink_0())
        .svg_default(|look| look.size_4())
}

ndekoui_gpui::control! {
    SelectTrigger as "select-trigger" {
        props {
            size: ControlSize = ControlSize::default(),
            disabled: bool = false,
        }
    }
}

/// Letters typed on the closed control change its value.
#[track_caller]
fn use_closed_typing(
    window: &mut Window,
    cx: &mut App,
    context: SelectContext,
    is_disabled: bool,
) -> TypeaheadKeys {
    let choices = context.items.get();
    let values: Vec<String> = choices.iter().map(|item| item.value.clone()).collect();
    let chosen = context.value.get();
    let selected = values
        .iter()
        .position(|value| Some(value) == chosen.as_ref());
    let entries = choices.into_iter().map(|item| TypeaheadEntry {
        label: Some(item.label),
        available: true,
    });
    let entries: Vec<TypeaheadEntry> = entries.collect();
    let mut typing = TypeaheadOptions::new(Callback::new(move |index: usize| {
        if let Some(value) = values.get(index) {
            context.set_value(value);
        }
    }));
    typing.items = entries;
    typing.selected = selected;
    typing.disabled = is_disabled || context.layer.is_open();
    use_typeahead(window, cx, typing)
}

impl RenderOnce for SelectTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<SelectContext>(window, cx);
        let layer = context.layer;
        let anchor = use_anchor(window, cx, layer);
        let focus = use_focus_handle(window, cx);
        let is_disabled = self.disabled || context.is_disabled;
        let events = FocusEvents {
            on_focus: Some(Callback::new(move |()| {
                if let Some(field) = context.field {
                    field.focus();
                }
            })),
            on_blur: Some(Callback::new(move |()| context.blur())),
            on_mounted: None,
        };
        use_focus_events(window, cx, &focus, events);
        let typeahead = use_closed_typing(window, cx, context, is_disabled);
        let labelled = focus.clone();
        let label = name_from_label(
            window,
            cx,
            Rc::new(move |window, cx| labelled.focus(window, cx)),
        );
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::ComboBox);
        let name = attributes.name().or_else(|| context.id.get());
        if let Some(name) = name {
            attributes.set_name(name);
        }
        let label = attributes.label().or(label);
        if let Some(label) = label {
            attributes.set_label(label);
        }
        let look = cn([
            control_recipe(),
            self.size.look(),
            select_trigger(),
            self.look,
        ]);
        let button = BareButton {
            attributes,
            look,
            disabled: is_disabled,
            focusable_when_disabled: false,
        };
        let button = button_with_focus(window, cx, button, &focus, |_, _, _| {});
        let state = context.field.map(FieldScope::state).unwrap_or_default();
        let value = context.value.get();
        let has_value = has_selected_value(value.as_deref());
        let icon_look = Look::new().size_3p5().text_color(theme().muted_foreground);
        let button = mark_trigger(mark_field(button, state), layer.is_open())
            .data("disabled", is_disabled)
            .data("placeholder", !has_value)
            .children(self.children)
            .child(ChevronsUpDownIcon::new().look(icon_look))
            .child(anchor_probe(anchor));
        if is_disabled {
            return button;
        }
        opens_list(button, context, typeahead)
    }
}

fn opens_list(button: Boxed, context: SelectContext, typeahead: TypeaheadKeys) -> Boxed {
    let layer = context.layer;
    button
        .on_mouse_down(MouseButton::Left, move |_, _, _| {
            if layer.is_open() {
                layer.change(false, OpenChangeReason::TriggerPress);
                return;
            }
            context.open(false);
        })
        .on_key_down(move |event, window, cx| {
            let is_typed = typeahead.key_down(event, window, cx);
            if is_typed || event.is_held || layer.is_open() {
                return;
            }
            let key = event.keystroke.key.as_str();
            let opens = matches!(key, "enter" | "space" | "down" | "up");
            if !opens {
                return;
            }
            cx.stop_propagation();
            context.open(true);
        })
}

pub struct SelectValue {
    key: Key,
    look: Look,
    placeholder: Option<SharedString>,
}

component!(SelectValue);

impl SelectValue {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            placeholder: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }
}

fn shown_label(context: SelectContext, placeholder: Option<SharedString>) -> AnyElement {
    let value = context.value.get();
    let has_value = has_selected_value(value.as_deref());
    let placeholder = placeholder.filter(|_| !has_value);
    if let Some(placeholder) = placeholder {
        return placeholder.into_any_element();
    }
    let label_view = context.label_view.get().filter(|_| has_value);
    if let Some(label_view) = label_view {
        return label_view.call(value.unwrap_or_default());
    }
    let items = context.items.peek();
    let label = selected_label(value.as_deref(), &items);
    SharedString::from(label.to_string()).into_any_element()
}

impl RenderOnce for SelectValue {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<SelectContext>(window, cx);
        let label = shown_label(context, self.placeholder);
        let look = Look::new().flex_1().min_w_0().truncate();
        div().look(cn([look, self.look])).child(label)
    }
}

ndekoui_gpui::control! {
    SelectContent as "select-content" {
        props {
            side: Side = Side::Bottom,
            side_offset: f64 = 6.0,
            align: Align = Align::Start,
        }
    }
}

/// At least as wide as the control the list hangs from.
pub(crate) fn as_wide_as_anchor() -> Look {
    Look::new().using(|look, vars| look.min_w(vars.px("anchor-width")))
}

impl RenderOnce for SelectContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<SelectContext>(window, cx);
        let layer = context.layer;
        let rows = context.rows;
        let is_open = layer.is_open();
        let stage = use_stage(window, cx, is_open, EXIT_MS);
        let inside = use_focus_handle(window, cx);
        let choose = Callback::new(|_| InitialFocusTarget::Popup);
        use_popup_focus(window, cx, layer, &inside, Some(choose));
        use_focus_out(window, cx, layer, &inside, move || {
            layer.change(false, OpenChangeReason::FocusOut);
        });
        let mut last_rows = Vec::new();
        if stage.is_mounted {
            last_rows = rows.start_draw();
        }
        let mut typing = TypeaheadOptions::new(Callback::new(move |index: usize| {
            rows.reach(Some(index));
        }));
        typing.open = is_open;
        typing.items = typeahead_entries(&last_rows);
        typing.active = rows.active();
        typing.selected = context.chosen_row();
        let typeahead = use_typeahead(window, cx, typing);
        use_reactive_effect(window, cx, is_open, move |is_open| {
            if !is_open {
                rows.set_active(None);
                context.starts.set(true);
            }
        });
        if !stage.is_mounted {
            return floating(None);
        }
        context.start_on_choice(&last_rows, stage.is_first, window);
        context.values.set(Vec::new());
        let look = cn([menu_popup(), as_wide_as_anchor(), layer.origin(), self.look]);
        let popup = layer
            .described(self.attributes, Role::ListBox)
            .draw(look)
            .track_focus(&inside.tab_stop(false))
            .track_scroll(&rows.scroll())
            .when(is_open, |popup| {
                popup.on_mouse_down_out(move |event, _, _| layer.press_outside(event))
            })
            .on_key_down(move |event, window, cx| {
                layer.close_on_escape(event, cx);
                let is_typed = typeahead.key_down(event, window, cx);
                if is_typed {
                    return;
                }
                let is_handled = context.key_down(event);
                if is_handled {
                    cx.stop_propagation();
                }
            })
            .children(self.children);
        let popup = stage.mark(popup, is_open);
        let spot = Spot {
            side: self.side,
            side_offset: self.side_offset,
            align: self.align,
            is_modal: is_open && context.is_modal,
            ..Spot::default()
        };
        float_beside(layer, layer.anchor_bounds(), spot, popup, window)
    }
}

/// A row of a list of choices, in a select or a combobox.
pub(crate) struct Choice {
    pub rows: Rows,
    pub attributes: Attributes,
    pub look: Look,
    pub disabled: bool,
    pub label: Option<SharedString>,
    pub is_chosen: bool,
    /// Whether the press that opened the list may still be going on.
    pub is_just_open: Rc<dyn Fn() -> bool>,
    pub choose: Rc<dyn Fn()>,
}

pub(crate) fn choice_row(choice: Choice, children: Vec<AnyElement>) -> Boxed {
    let rows = choice.rows;
    let pressed = choice.choose.clone();
    let index = rows.join(Row {
        label: choice.label.clone(),
        disabled: choice.disabled,
        is_branch: false,
        press: Callback::new(move |_: ClickEvent| pressed()),
    });
    let is_active = rows.is_active(index);
    let is_enabled = !choice.disabled;
    let is_just_open = choice.is_just_open;
    let choose = choice.choose;
    let mut attributes = choice.attributes;
    attributes.set_default_role(Role::ListBoxOption);
    let spoken = attributes.label().or(choice.label);
    if let Some(spoken) = spoken {
        attributes.set_label(spoken);
    }
    attributes
        .draw(choice.look)
        .aria_selected(choice.is_chosen)
        .when(is_active, |row| row.aria_active_descendant())
        .data("highlighted", is_active)
        .data("selected", choice.is_chosen)
        .data("disabled", choice.disabled)
        .children(children)
        .child(ChosenMark::new(choice.is_chosen))
        .child(rows.probe(index))
        .when(is_enabled, |row| {
            row.on_mouse_move(move |_, _, _| rows.set_active(Some(index)))
                .on_mouse_up(MouseButton::Left, move |_, _, _| {
                    if is_just_open() {
                        return;
                    }
                    choose();
                })
        })
}

ndekoui_gpui::control! {
    SelectItem as "select-item" {
        props { disabled: bool = false }
        texts { value, label }
    }
}

impl RenderOnce for SelectItem {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<SelectContext>(window, cx);
        let value = self.value.map(String::from).unwrap_or_default();
        let is_chosen = context.value.get().as_ref() == Some(&value);
        let label = self.label.or_else(|| text_of(&mut self.children));
        context.values.write().push(value.clone());
        let choice = Choice {
            rows: context.rows,
            attributes: self.attributes,
            look: cn([menu_item(), Look::new().pr_8(), self.look]),
            disabled: self.disabled,
            label,
            is_chosen,
            is_just_open: Rc::new(move || context.is_just_open()),
            choose: Rc::new(move || context.choose(&value)),
        };
        let text = Look::new()
            .flex()
            .min_w_0()
            .flex_1()
            .items_center()
            .gap_2p5()
            .truncate();
        let text = div().look(text).children(self.children);
        choice_row(choice, vec![text.into_any_element()])
    }
}

ndekoui_gpui::control! { SelectGroup as "select-group" {} }

impl RenderOnce for SelectGroup {
    fn render(mut self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.attributes.set_default_role(Role::Group);
        let column = Look::new().flex().flex_col();
        let look = cn([column, self.look]);
        self.attributes.draw(look).children(self.children)
    }
}

plain_part!(SelectLabel as "select-label", menu_label());

plain_part!(SelectSeparator as "select-separator", menu_separator().flex_shrink_0());
