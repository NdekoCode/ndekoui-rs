//! A select without a style: the choice, the control that opens the list, and what it shows. The
//! list and its rows are the ones of the registry.

use std::rc::Rc;

use gpui::{KeyDownEvent, Role};
use ndekoui_core::popup::OpenChangeReason;
pub use ndekoui_core::select::*;

use crate::control;
use crate::control::{
    FocusEvents, Held, name_from_label, use_focus_events, use_focus_handle, use_held,
};
use crate::field_scope::{ControlChecks, FieldScope, Validity, mark_field};
use crate::focus_trap::InteractionType;
use crate::layer::{
    BareButton, Layer, LayerOptions, OpenChange, Row, Rows, anchor_probe, button_with_focus,
    mark_trigger, parts, use_anchor, use_layer, use_rows,
};
use crate::look::Boxed;
use crate::prelude::*;
use crate::time::now_ms;
use crate::typeahead::{TypeaheadEntry, TypeaheadKeys, TypeaheadOptions, use_typeahead};

/// A press that opens the list does not choose the item that comes under the pointer.
const PRESS_GRACE_MS: f64 = 200.0;

const NOTHING_CHOSEN: &str = "Please select an item in the list.";

pub type LabelView = Callback<String, AnyElement>;

/// Provided by the root to its parts.
#[derive(Clone, Copy)]
pub struct SelectContext {
    pub layer: Layer,
    pub rows: Rows,
    pub value: Held<Option<String>>,
    /// The values of the rows, in their order. They are known once the list has been drawn.
    pub values: CopyValue<Vec<String>>,
    items: CopyValue<Vec<ItemLabel>>,
    label_view: CopyValue<Option<LabelView>>,
    id: CopyValue<Option<SharedString>>,
    opened_at: CopyValue<f64>,
    pub starts: CopyValue<bool>,
    field: Option<FieldScope>,
    is_disabled: bool,
    is_read_only: bool,
    pub is_modal: bool,
}

impl SelectContext {
    fn open(&self, is_from_key: bool) {
        self.opened_at.set(now_ms());
        self.starts.set(true);
        self.layer.set_opened_with(is_from_key);
        self.layer.change(true, OpenChangeReason::TriggerPress);
    }

    pub fn is_just_open(&self) -> bool {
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

    pub fn choose(&self, value: &str) {
        self.set_value(value);
        self.layer.change(false, OpenChangeReason::ItemPress);
    }

    pub fn chosen_row(&self) -> Option<usize> {
        let value = self.value.peek()?;
        let values = self.values.peek();
        values.iter().position(|known| *known == value)
    }

    /// Goes to the chosen row, or to the first one when the keys opened the list.
    pub fn start_on_choice(&self, rows: &[Row], is_first_draw: bool, window: &mut Window) {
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

    pub fn key_down(&self, event: &KeyDownEvent) -> bool {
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
pub fn choice_checks(value: &str, is_required: bool, is_editable: bool) -> ControlChecks {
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
pub fn use_choice_in_field(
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

fn without_reason(on_open_change: Option<Callback<bool>>) -> Option<OpenChange> {
    let on_open_change = on_open_change?;
    let handler = Callback::new(move |(is_open, _): (bool, OpenChangeReason)| {
        on_open_change.call(is_open);
    });
    Some(handler)
}

control! {
    SelectRoot as "select" {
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

impl RenderOnce for SelectRoot {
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

control! {
    SelectTrigger as "select-trigger" {
        props { disabled: bool = false }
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
        let button = BareButton {
            attributes,
            look: cn([Look::new().relative(), self.look]),
            disabled: is_disabled,
            focusable_when_disabled: false,
        };
        let button = button_with_focus(window, cx, button, &focus, |_, _, _| {});
        let state = context.field.map(FieldScope::state).unwrap_or_default();
        let value = context.value.get();
        let has_value = has_selected_value(value.as_deref());
        let button = mark_trigger(mark_field(button, state), layer.is_open())
            .data("disabled", is_disabled)
            .data("placeholder", !has_value)
            .children(self.children)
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

control! {
    /// The label of the choice, or the placeholder.
    SelectValue as "select-value" {
        texts { placeholder }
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
        let value = context.value.get();
        let has_value = has_selected_value(value.as_deref());
        let label = shown_label(context, self.placeholder);
        self.attributes
            .draw(self.look)
            .data("placeholder", !has_value)
            .child(label)
    }
}
