#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::rc::Rc;

use gpui::{ClickEvent, FocusHandle, KeyDownEvent, MouseDownEvent, Role};
use gpui_base::input::InputMode;
use ndekoui_gpui::combobox::{
    ChipFocus, ChipKey, ClosedInput, ComboboxItems, base_equal, chip_key_down, filter_indices,
    input_after_close, toggled, without_index,
};
use ndekoui_gpui::control::{
    self, Attributes, FocusEvents, Held, focus, name_from_label, nothing, text_of,
    use_focus_events, use_focus_handle, use_held,
};
use ndekoui_gpui::field_scope::{FieldScope, mark_field};
use ndekoui_gpui::icons::{ChevronsUpDownIcon, XIcon};
use ndekoui_gpui::layer::{
    Anchor, BareButton, Layer, LayerOptions, Row, Rows, Spot, anchor_probe, bare_button,
    button_with_focus, float_beside, floating, mark_trigger, parts, use_anchor, use_focus_out,
    use_layer, use_popup_focus, use_rows, use_stage,
};
use ndekoui_gpui::look::Boxed;
use ndekoui_gpui::popup::OpenChangeReason;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::select::{choice_checks, use_choice_in_field};
use ndekoui_gpui::text_field::{TextSettings, focus_act, paint_text, use_text_field};

pub use ndekoui_gpui::combobox::use_combobox_items;
pub use ndekoui_gpui::position::{Align, Side};
pub use ndekoui_gpui::select::ItemLabel;

use crate::components::lib::recipes::{
    ControlSize, control_recipe, menu_item, menu_label, menu_popup, menu_separator,
};
use crate::components::ui::label::use_labelled;
use crate::components::ui::popover::plain_part;
use crate::components::ui::select::{Choice, choice_row};

const EXIT_MS: u64 = 100;

type ItemView = Callback<ItemLabel, AnyElement>;

type ValuesView = Callback<Vec<String>, AnyElement>;

/// Which row the list starts on when it opens without a choice.
#[derive(Clone, Copy, PartialEq)]
enum Start {
    Nowhere,
    First,
    Last,
}

#[derive(Clone, Copy)]
struct ComboboxContext {
    layer: Layer,
    rows: Rows,
    values: Held<Vec<String>>,
    text: Held<String>,
    labels: CopyValue<Vec<ItemLabel>>,
    filtered: CopyValue<Vec<ItemLabel>>,
    /// The values of the rows, in their order.
    row_values: CopyValue<Vec<String>>,
    /// What the list was filtered by when it began to close.
    closing_query: Signal<Option<String>>,
    has_typed: Signal<bool>,
    is_input_inside: Signal<bool>,
    start: CopyValue<Option<Start>>,
    input: CopyValue<Option<FocusHandle>>,
    chips: CopyValue<Vec<FocusHandle>>,
    has_chips: CopyValue<bool>,
    id: CopyValue<Option<SharedString>>,
    field: Option<FieldScope>,
    is_multiple: bool,
    is_disabled: bool,
    is_read_only: bool,
    is_required: bool,
    is_modal: bool,
}

/// Drawn around the popup, for the input to know where it is.
#[derive(Clone, Copy)]
struct InsidePopup;

#[derive(Clone)]
struct ChipContext {
    index: usize,
}

impl ComboboxContext {
    fn is_locked(&self) -> bool {
        self.is_disabled || self.is_read_only
    }

    fn open(&self, start: Start, is_from_key: bool, reason: OpenChangeReason) {
        let is_open = self.layer.is_open();
        if is_open {
            return;
        }
        self.start.set(Some(start));
        self.layer.set_opened_with(is_from_key);
        self.layer.change(true, reason);
    }

    fn close(&self, reason: OpenChangeReason) {
        self.layer.change(false, reason);
    }

    /// Runs each time the list opens or closes, whatever did it.
    fn follow_open(&self, is_open: bool) {
        if is_open {
            self.forget_closing_query();
            return;
        }
        let has_typed = *self.has_typed.peek();
        if has_typed {
            self.keep_query_while_closing();
        }
    }

    fn forget_closing_query(&self) {
        let closing = self.closing_query.peek().clone();
        let Some(closing) = closing else {
            return;
        };
        let text = self.text.peek();
        let is_empty = text.is_empty();
        let is_inside = *self.is_input_inside.peek();
        let names_query = text.trim() == closing;
        let names_label = text == self.chosen_label();
        let names_closing = names_query || names_label;
        let clears = is_inside && !is_empty && names_closing;
        let is_single = !self.is_multiple && !is_inside;
        let is_single_label = is_single && names_label;
        let forgets = clears || is_empty || is_single_label;
        if forgets {
            self.has_typed.set(false);
        }
        self.closing_query.set(None);
        if clears {
            self.text.change(String::new());
        }
    }

    /// The list keeps the same rows while it fades out.
    fn keep_query_while_closing(&self) {
        let text = self.text.peek();
        let query = text.trim().to_string();
        let is_empty = query.is_empty();
        self.closing_query.set(Some(query));
        if !self.is_multiple {
            if is_empty {
                self.has_typed.set(false);
            }
            return;
        }
        let is_inside = *self.is_input_inside.peek();
        if is_inside {
            self.rows.set_active(None);
            return;
        }
        self.text.change(String::new());
    }

    /// Runs once the list has left the page.
    fn leave_page(&self) {
        self.has_typed.set(false);
        self.closing_query.set(None);
        self.rows.set_active(None);
        let text = self.text.peek();
        let chosen_label = self.chosen_label();
        let next = input_after_close(ClosedInput {
            multiple: self.is_multiple,
            inside_popup: *self.is_input_inside.peek(),
            text: &text,
            selected_label: &chosen_label,
        });
        if let Some(next) = next {
            self.text.change(next);
        }
    }

    fn type_text(&self, text: String) {
        let has_query = !text.trim().is_empty();
        let is_empty = text.is_empty();
        if has_query {
            self.has_typed.set(true);
        }
        self.closing_query.set(None);
        self.text.change(text);
        let is_inside = *self.is_input_inside.peek();
        let clears_choice = is_empty && !is_inside && !self.is_multiple;
        if clears_choice {
            self.set_values(Vec::new());
        }
        self.rows.set_active(None);
        if has_query && !self.is_locked() {
            self.open(Start::Nowhere, true, OpenChangeReason::None);
            self.start.set(None);
        }
    }

    fn set_values(&self, values: Vec<String>) {
        let is_same = self.values.peek() == values;
        if is_same {
            return;
        }
        self.values.change(values.clone());
        if let Some(field) = self.field {
            field.change(&values.join(","));
        }
        let is_inside = *self.is_input_inside.peek();
        let fills_input = !self.is_multiple && !is_inside;
        if fills_input {
            let label = self.label_of_first(&values);
            self.text.change(label);
        }
    }

    fn pick(&self, value: String) {
        if self.is_locked() {
            return;
        }
        if !self.is_multiple {
            self.set_values(vec![value]);
            self.close(OpenChangeReason::ItemPress);
            return;
        }
        let was_filtering = !self.text.peek().trim().is_empty();
        let next = toggled(&self.values.peek(), &value);
        self.set_values(next);
        if !was_filtering {
            return;
        }
        let is_inside = *self.is_input_inside.peek();
        if is_inside {
            self.text.change(String::new());
            return;
        }
        self.close(OpenChangeReason::ItemPress);
    }

    fn remove_at(&self, index: usize) {
        let next = without_index(&self.values.peek(), index);
        self.set_values(next);
    }

    fn clear_all(&self) {
        self.text.change(String::new());
        self.set_values(Vec::new());
        self.rows.set_active(None);
    }

    fn label_of(&self, value: &str) -> String {
        let labels = self.labels.peek();
        let found = labels.iter().find(|item| item.value == value);
        found.map_or_else(|| value.to_string(), |item| item.label.clone())
    }

    fn label_of_first(&self, values: &[String]) -> String {
        let first = values.first();
        first.map(|value| self.label_of(value)).unwrap_or_default()
    }

    fn chosen_label(&self) -> String {
        if self.is_multiple {
            return String::new();
        }
        self.label_of_first(&self.values.peek())
    }

    fn focus_input(&self) {
        if let Some(input) = self.input.get() {
            focus(&input);
        }
    }

    /// What a press on the space around the input does.
    fn press_input_area(&self, window: &mut Window) {
        window.prevent_default();
        if self.is_disabled {
            return;
        }
        self.focus_input();
        self.open(Start::Nowhere, false, OpenChangeReason::None);
    }

    fn blur_field(&self) {
        if let Some(field) = self.field {
            field.blur(&self.values.peek().join(","));
        }
    }

    fn chosen_row(&self) -> Option<usize> {
        let chosen = self.values.peek();
        let row_values = self.row_values.peek();
        row_values.iter().position(|value| chosen.contains(value))
    }

    /// Goes to the chosen row, once the rows are known.
    fn start_on_choice(&self, rows: &[Row], is_first_draw: bool, window: &mut Window) {
        let Some(start) = self.start.get() else {
            return;
        };
        if is_first_draw {
            window.request_animation_frame();
            return;
        }
        self.start.set(None);
        let has_typed = *self.has_typed.peek();
        if has_typed {
            return;
        }
        let chosen = self.chosen_row();
        if chosen.is_some() {
            self.rows.reach(chosen);
            return;
        }
        match start {
            Start::Nowhere => {}
            Start::First => self.rows.reach_edge(rows, false),
            Start::Last => self.rows.reach_edge(rows, true),
        }
    }

    /// The arrows go back to the text, without a row, between the last row and the first one.
    fn step(&self, key: &str) {
        let active = self.rows.active();
        let is_first = key == "up" && active == Some(0);
        let is_last = key == "down" && active.is_some() && active == self.rows.last_index();
        if is_first || is_last {
            self.rows.set_active(None);
            return;
        }
        self.rows.step(key);
    }

    /// Reads a key before the text does. Tells whether the text must not have it.
    fn input_key_down(&self, event: &KeyDownEvent) -> bool {
        let has_modifier = event.keystroke.modifiers.modified();
        if has_modifier || self.is_locked() {
            return false;
        }
        let key = event.keystroke.key.as_str();
        let is_open = self.layer.is_open();
        match key {
            "down" | "up" if is_open => {
                self.step(key);
                true
            }
            "down" => {
                self.open(Start::First, true, OpenChangeReason::ListNavigation);
                true
            }
            "up" => {
                self.open(Start::Last, true, OpenChangeReason::ListNavigation);
                true
            }
            "home" | "end" => {
                let is_inside = *self.is_input_inside.peek();
                if is_inside && is_open {
                    self.rows.step(key);
                }
                false
            }
            "enter" if is_open => {
                self.press_active_or_close();
                true
            }
            "escape" if is_open => {
                self.close(OpenChangeReason::EscapeKey);
                true
            }
            "escape" => self.clear_with_escape(),
            "backspace" => self.remove_last_chip(),
            "left" => self.go_to_last_chip(),
            _ => false,
        }
    }

    fn press_active_or_close(&self) {
        let has_active = self.rows.active().is_some();
        if has_active {
            self.rows.press();
            return;
        }
        self.close(OpenChangeReason::None);
    }

    fn clear_with_escape(&self) -> bool {
        let has_values = !self.values.peek().is_empty();
        self.text.change(String::new());
        self.set_values(Vec::new());
        has_values
    }

    fn remove_last_chip(&self) -> bool {
        let has_text = !self.text.peek().is_empty();
        let value_count = self.values.peek().len();
        let removes = self.has_chips.get() && !has_text && value_count > 0;
        if !removes {
            return false;
        }
        let drawn_last = self.chips.peek().len().checked_sub(1);
        self.rows.set_active(None);
        self.remove_at(drawn_last.unwrap_or(value_count - 1));
        true
    }

    fn go_to_last_chip(&self) -> bool {
        let has_text = !self.text.peek().is_empty();
        if has_text {
            return false;
        }
        let last = self.chips.peek().last().cloned();
        let Some(last) = last else {
            return false;
        };
        focus(&last);
        true
    }
}

fn starting_text(items: &[ItemLabel], values: &[String], is_multiple: bool) -> String {
    if is_multiple {
        return String::new();
    }
    let Some(value) = values.first() else {
        return String::new();
    };
    let found = items.iter().find(|item| item.value == *value);
    found.map_or_else(|| value.clone(), |item| item.label.clone())
}

fn filtered_items(context: ComboboxContext) -> Vec<ItemLabel> {
    let is_open = context.layer.is_open();
    let text = context.text.get();
    let closing = context.closing_query.get().filter(|_| !is_open);
    let query = closing.unwrap_or_else(|| text.trim().to_string());
    let reads_label = !context.is_multiple && !context.has_typed.get();
    let labels = context.labels.peek();
    let chosen = context.values.get();
    let first = chosen.first().filter(|_| reads_label);
    let chosen_item = first.and_then(|value| labels.iter().find(|item| item.value == *value));
    let chosen_label = chosen_item.map(|item| item.label.as_str());
    let names: Vec<&str> = labels.iter().map(|item| item.label.as_str()).collect();
    let kept = filter_indices(&names, &query, chosen_label, base_equal);
    kept.into_iter()
        .map(|index| labels[index].clone())
        .collect()
}

ndekoui_gpui::control! {
    Combobox as "combobox" {
        props {
            items: Vec<ItemLabel> = Vec::new(),
            multiple: bool = false,
            default_value: Vec<String> = Vec::new(),
            default_open: bool = false,
            disabled: bool = false,
            read_only: bool = false,
            required: bool = false,
            modal: bool = false,
        }
        options {
            value: Vec<String>,
            open: bool,
        }
        texts { input_value, name }
        events {
            on_value_change(Vec<String>),
            on_input_value_change(String),
            on_open_change(bool),
        }
    }
}

impl RenderOnce for Combobox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let layer = use_layer(
            window,
            cx,
            LayerOptions {
                open: self.open,
                default_open: self.default_open,
                on_open_change: None,
            },
        );
        let field = try_use_context::<FieldScope>(window, cx);
        let is_field_disabled = field.is_some_and(FieldScope::is_disabled);
        let first_values = self.value.clone().unwrap_or(self.default_value);
        let first_text = starting_text(&self.items, &first_values, self.multiple);
        let context = ComboboxContext {
            layer,
            rows: use_rows(window, cx),
            values: use_held(
                window,
                cx,
                self.value,
                || first_values,
                self.on_value_change,
            ),
            text: use_held(
                window,
                cx,
                self.input_value.map(String::from),
                || first_text,
                self.on_input_value_change,
            ),
            labels: use_hook(window, cx, || CopyValue::new(Vec::new())),
            filtered: use_hook(window, cx, || CopyValue::new(Vec::new())),
            row_values: use_hook(window, cx, || CopyValue::new(Vec::new())),
            closing_query: use_signal(window, cx, || None),
            has_typed: use_signal(window, cx, || false),
            is_input_inside: use_signal(window, cx, || true),
            start: use_hook(window, cx, || CopyValue::new(None)),
            input: use_hook(window, cx, || CopyValue::new(None)),
            chips: use_hook(window, cx, || CopyValue::new(Vec::new())),
            has_chips: use_hook(window, cx, || CopyValue::new(false)),
            id: use_hook(window, cx, || CopyValue::new(None)),
            field,
            is_multiple: self.multiple,
            is_disabled: self.disabled || is_field_disabled,
            is_read_only: self.read_only,
            is_required: self.required,
            is_modal: self.modal,
        };
        let on_open_change = self.on_open_change;
        let follow = Callback::new(move |(is_open, _): (bool, OpenChangeReason)| {
            if let Some(on_open_change) = &on_open_change {
                on_open_change.call(is_open);
            }
            context.follow_open(is_open);
        });
        layer.follow(self.open, Some(follow));
        context.labels.set(self.items);
        context.id.set(self.attributes.name());
        context.chips.set(Vec::new());
        context.has_chips.set(false);
        context.filtered.set(filtered_items(context));
        let joined = context.values.get().join(",");
        let is_required = self.required;
        let is_editable = !context.is_locked();
        use_choice_in_field(window, cx, field, joined, move |value| {
            choice_checks(value, is_required, is_editable)
        });
        let items = ComboboxItems(context.filtered);
        let children = provide(items, parts(self.children));
        provide(layer, provide(context, children))
    }
}

fn mark_part(part: Boxed, context: ComboboxContext) -> Boxed {
    let state = context.field.map(FieldScope::state).unwrap_or_default();
    mark_field(part, state)
        .data("popup-open", context.layer.is_open())
        .data("disabled", context.is_disabled)
        .data("readonly", context.is_read_only)
        .data("list-empty", context.filtered.peek().is_empty())
        .data("placeholder", context.values.get().is_empty())
}

fn input_group() -> Look {
    let theme = theme();
    let ring = theme.ring.opacity(0.25);
    Look::new()
        .flex()
        .min_h_8()
        .cursor_text()
        .flex_wrap()
        .items_center()
        .gap_1()
        .px_1p5()
        .py_1()
        .focus_within(move |look| {
            look.border_color(theme.foreground.opacity(0.3))
                .ring(px(3.0), ring)
        })
}

ndekoui_gpui::control! { ComboboxInputGroup as "combobox-input-group" {} }

impl RenderOnce for ComboboxInputGroup {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<ComboboxContext>(window, cx);
        let anchor = use_anchor(window, cx, context.layer);
        self.attributes.set_default_role(Role::Group);
        let look = cn([control_recipe(), input_group(), self.look]);
        mark_part(self.attributes.draw(look), context)
            .on_mouse_down(MouseButton::Left, move |_, window, _| {
                context.press_input_area(window);
            })
            .children(self.children)
            .child(anchor_probe(anchor))
    }
}

fn input_text() -> Look {
    let theme = theme();
    Look::new()
        .flex()
        .h_6()
        .min_w_12()
        .flex_1()
        .cursor_text()
        .items_center()
        .px_1()
        .text_size(rems(1.0))
        .text_color(theme.foreground)
        .placeholder(move |look| look.text_color(theme.muted_foreground.opacity(0.75)))
        .md(|look| look.text_size(px(13.0)))
}

ndekoui_gpui::control! {
    ComboboxInput as "combobox-input" {
        props { disabled: bool = false }
        options {
            on_key_down: Callback<KeyDownEvent, bool>,
        }
        texts { placeholder }
    }
}

/// What the input tells the rest of the combobox, and the field around it.
fn input_settings(
    context: ComboboxContext,
    is_inside: bool,
    on_key_down: Option<Callback<KeyDownEvent, bool>>,
) -> TextSettings {
    let field = context.field.filter(|_| !is_inside);
    TextSettings {
        value: Some(SharedString::from(context.text.get())),
        role: Some(Role::EditableComboBox),
        is_readonly: context.is_read_only,
        is_required: context.is_required,
        is_outside_field: true,
        on_value_change: Some(Callback::new(move |text: String| context.type_text(text))),
        on_focus: Some(Callback::new(move |()| {
            if let Some(field) = field {
                field.focus();
            }
        })),
        on_blur: Some(Callback::new(move |()| {
            if !is_inside {
                context.blur_field();
            }
        })),
        on_key_down: Some(Callback::new(move |event: KeyDownEvent| {
            let asks_first = on_key_down.as_ref();
            let is_taken = asks_first.is_some_and(|ask| ask.call(event.clone()));
            if is_taken {
                return;
            }
            let is_handled = context.input_key_down(&event);
            if is_handled {
                control::prevent_default();
            }
        })),
        ..TextSettings::default()
    }
}

impl RenderOnce for ComboboxInput {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<ComboboxContext>(window, cx);
        let layer = context.layer;
        let is_inside = try_use_context::<InsidePopup>(window, cx).is_some();
        let has_moved = *context.is_input_inside.peek() != is_inside;
        if has_moved {
            context.is_input_inside.set(is_inside);
        }
        use_reactive_effect(window, cx, is_inside, move |is_inside| {
            if is_inside {
                context.text.change(String::new());
            }
        });
        let is_disabled = self.disabled || context.is_disabled;
        let name = self.attributes.name().or_else(|| {
            let root_name = context.id.get();
            root_name.filter(|_| !is_inside)
        });
        let settings = TextSettings {
            placeholder: self.placeholder.unwrap_or_default(),
            label: self.attributes.label(),
            name: name.clone(),
            is_disabled,
            ..input_settings(context, is_inside, self.on_key_down)
        };
        let text = use_text_field::<InputMode>(window, cx, settings);
        let input = text.focus.clone();
        context.input.set(Some(input.clone()));
        let take_focus = focus_act(&input);
        if let Some(name) = name {
            use_labelled(window, cx, name, move |window, cx| take_focus(window, cx));
        }
        if !is_inside {
            use_focus_out(window, cx, layer, &input, move || {
                context.close(OpenChangeReason::FocusOut);
            });
        }
        let look = cn([input_text(), self.look]);
        paint_text(&text.state, &look, cx);
        let editor = div().flex_1().min_w_0().child(text.state);
        self.attributes = self.attributes.silent();
        let is_focused = input.is_focused(window);
        let element = mark_part(self.attributes.draw(look), context)
            .data("focus-visible", is_focused)
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                let is_taken = window.default_prevented();
                if is_disabled {
                    return;
                }
                if !is_taken {
                    window.prevent_default();
                    input.focus(window, cx);
                }
                context.open(Start::Nowhere, false, OpenChangeReason::None);
            })
            .child(editor);
        if is_inside {
            return element;
        }
        let anchor = use_anchor(window, cx, layer);
        element.child(anchor_probe(anchor))
    }
}

fn small_button() -> Look {
    let theme = theme();
    let ring = theme.ring.opacity(0.25);
    Look::new()
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme.radius_md)
        .text_color(theme.muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.bg(theme.foreground.opacity(0.05)))
        .focus_visible(move |look| look.ring(px(3.0), ring))
}

fn chevrons() -> impl IntoElement {
    ChevronsUpDownIcon::new().look(Look::new().size_3p5())
}

struct TriggerButton {
    attributes: Attributes,
    look: Look,
    disabled: bool,
}

/// Opens and closes the list. With the input in the popup, it is also the control itself.
#[track_caller]
fn combobox_button(
    window: &mut Window,
    cx: &mut App,
    context: ComboboxContext,
    button: TriggerButton,
) -> (Boxed, Anchor) {
    let layer = context.layer;
    let anchor = use_anchor(window, cx, layer);
    let held_focus = use_focus_handle(window, cx);
    let is_control = context.is_input_inside.get();
    let is_disabled = button.disabled || context.is_disabled;
    let field = context.field.filter(|_| is_control);
    let events = FocusEvents {
        on_focus: Some(Callback::new(move |()| {
            if let Some(field) = field {
                field.focus();
            }
        })),
        on_blur: Some(Callback::new(move |()| {
            let is_open = layer.is_open();
            if is_control && !is_open {
                context.blur_field();
            }
        })),
        on_mounted: None,
    };
    use_focus_events(window, cx, &held_focus, events);
    let mut attributes = button.attributes;
    if is_control {
        let labelled = held_focus.clone();
        let label = name_from_label(
            window,
            cx,
            Rc::new(move |window, cx| labelled.focus(window, cx)),
        );
        attributes.set_default_role(Role::ComboBox);
        let name = attributes.name().or_else(|| context.id.get());
        if let Some(name) = name {
            attributes.set_name(name);
        }
        let label = attributes.label().or(label);
        if let Some(label) = label {
            attributes.set_label(label);
        }
    } else {
        attributes.set_tab_index(-1);
    }
    let bare = BareButton {
        attributes,
        look: button.look,
        disabled: is_disabled,
        focusable_when_disabled: false,
    };
    let toggle = move |is_from_key: bool| {
        let is_open = layer.is_open();
        if is_open {
            context.close(OpenChangeReason::TriggerPress);
            return;
        }
        context.open(Start::Nowhere, is_from_key, OpenChangeReason::TriggerPress);
    };
    let element = button_with_focus(
        window,
        cx,
        bare,
        &held_focus,
        move |event: &ClickEvent, _, _| {
            if event.is_keyboard() {
                toggle(true);
            }
        },
    );
    let element = mark_part(mark_trigger(element, layer.is_open()), context);
    if is_disabled {
        return (element, anchor);
    }
    let pressed_focus = held_focus.clone();
    let element = element
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            window.prevent_default();
            if is_control {
                // The list gives the focus back to what had it when it opened.
                pressed_focus.focus(window, cx);
            } else {
                context.focus_input();
            }
            toggle(false);
        })
        .on_key_down(move |event, _, cx| {
            let key = event.keystroke.key.as_str();
            let is_arrow = matches!(key, "down" | "up");
            if !is_arrow {
                return;
            }
            cx.stop_propagation();
            context.open(Start::First, true, OpenChangeReason::ListNavigation);
            if !is_control {
                context.focus_input();
            }
        });
    (element, anchor)
}

ndekoui_gpui::control! {
    ComboboxTrigger as "combobox-trigger" {
        props { disabled: bool = false }
    }
}

impl RenderOnce for ComboboxTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<ComboboxContext>(window, cx);
        let button = TriggerButton {
            attributes: self.attributes,
            look: cn([small_button(), Look::new().ml_auto(), self.look]),
            disabled: self.disabled,
        };
        let (button, anchor) = combobox_button(window, cx, context, button);
        let has_children = !self.children.is_empty();
        button
            .children(self.children)
            .when(!has_children, |button| button.child(chevrons()))
            .child(anchor_probe(anchor))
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
    ComboboxSelectTrigger as "combobox-select-trigger" {
        props {
            size: ControlSize = ControlSize::default(),
            disabled: bool = false,
        }
        texts { placeholder }
    }
}

impl RenderOnce for ComboboxSelectTrigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<ComboboxContext>(window, cx);
        let look = cn([
            control_recipe(),
            self.size.look(),
            select_trigger(),
            self.look,
        ]);
        let button = TriggerButton {
            attributes: self.attributes,
            look,
            disabled: self.disabled,
        };
        let (button, anchor) = combobox_button(window, cx, context, button);
        let has_children = !self.children.is_empty();
        let value_look = Look::new().flex_1().min_w_0().truncate();
        let value = div()
            .look(value_look)
            .children(self.children)
            .when(!has_children, |value| {
                value.child(shown_labels(context, self.placeholder))
            });
        let icon_look = Look::new().flex().text_color(theme().muted_foreground);
        button
            .child(value)
            .child(div().look(icon_look).child(chevrons()))
            .child(anchor_probe(anchor))
    }
}

fn shown_labels(context: ComboboxContext, placeholder: Option<SharedString>) -> SharedString {
    let values = context.values.get();
    let is_empty = values.is_empty();
    let placeholder = placeholder.filter(|_| is_empty);
    if let Some(placeholder) = placeholder {
        return placeholder;
    }
    let labels: Vec<String> = values.iter().map(|value| context.label_of(value)).collect();
    SharedString::from(labels.join(", "))
}

ndekoui_gpui::control! {
    ComboboxValue as "combobox-value" {
        options { view: ValuesView }
        texts { placeholder }
    }
}

impl ComboboxValue {
    pub fn render(self, render: impl Fn(Vec<String>) -> AnyElement + 'static) -> Self {
        self.view(Callback::new(render))
    }
}

impl RenderOnce for ComboboxValue {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<ComboboxContext>(window, cx);
        if let Some(view) = self.view {
            return view.call(context.values.get());
        }
        shown_labels(context, self.placeholder).into_any_element()
    }
}

ndekoui_gpui::control! {
    ComboboxClear as "combobox-clear" {
        props { disabled: bool = false }
        texts { label }
    }
}

impl RenderOnce for ComboboxClear {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<ComboboxContext>(window, cx);
        let has_values = !context.values.get().is_empty();
        let label = self.label.unwrap_or(SharedString::from("Clear"));
        self.attributes.set_label(label);
        self.attributes.set_tab_index(-1);
        let hover = Look::new().hover(|look| look.text_color(theme().foreground));
        let button = BareButton {
            attributes: self.attributes,
            look: cn([small_button(), hover, self.look]),
            disabled: self.disabled || context.is_disabled,
            focusable_when_disabled: false,
        };
        let button = bare_button(window, cx, button, move |_, _, _| {
            if context.is_read_only {
                return;
            }
            context.clear_all();
            context.focus_input();
        });
        if !has_values {
            return nothing();
        }
        button
            .on_mouse_down(MouseButton::Left, keep_focus)
            .child(XIcon::new().look(Look::new().size_3p5()))
            .into_any_element()
    }
}

/// A press on a small button beside the input leaves the focus where it is.
fn keep_focus(_: &MouseDownEvent, window: &mut Window, cx: &mut App) {
    window.prevent_default();
    cx.stop_propagation();
}

ndekoui_gpui::control! { ComboboxChips as "combobox-chips" {} }

impl RenderOnce for ComboboxChips {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<ComboboxContext>(window, cx);
        context.has_chips.set(true);
        let has_values = !context.values.get().is_empty();
        if has_values {
            self.attributes.set_default_role(Role::Toolbar);
        }
        let row = Look::new()
            .flex()
            .w_full()
            .flex_wrap()
            .items_center()
            .gap_1();
        self.attributes
            .draw(cn([row, self.look]))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                context.press_input_area(window);
            })
            .children(self.children)
    }
}

fn chip_look() -> Look {
    let theme = theme();
    let foreground = theme.foreground;
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(1.0));
    let ring = theme.ring.opacity(0.5);
    Look::new()
        .flex()
        .h_6()
        .cursor_default()
        .items_center()
        .gap_1()
        .rounded(theme.radius_md)
        .pl_2()
        .pr_0p5()
        .bg(theme.card)
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(foreground)
        .shadow_css(&[shade])
        .ring(theme.hairline, foreground.opacity(0.12))
        .focus_within(move |look| look.ring_color(ring))
}

ndekoui_gpui::control! { ComboboxChip as "combobox-chip" {} }

fn move_from_chip(context: ComboboxContext, target: ChipFocus) {
    match target {
        ChipFocus::Stay => {}
        ChipFocus::Input => context.focus_input(),
        ChipFocus::Chip(index) => {
            let chip = context.chips.peek().get(index).cloned();
            match chip {
                Some(chip) => focus(&chip),
                None => context.focus_input(),
            }
        }
    }
}

/// The names of the keys in the shared rules are the ones of the web.
fn web_key(key: &str) -> &str {
    match key {
        "left" => "ArrowLeft",
        "right" => "ArrowRight",
        "up" => "ArrowUp",
        "down" => "ArrowDown",
        "backspace" => "Backspace",
        "delete" => "Delete",
        "enter" => "Enter",
        "space" => " ",
        _ => key,
    }
}

fn chip_key(context: ComboboxContext, index: usize, event: &KeyDownEvent, cx: &mut App) {
    if context.is_locked() {
        return;
    }
    let modifiers = event.keystroke.modifiers;
    let action = chip_key_down(ChipKey {
        key: web_key(&event.keystroke.key),
        has_command_modifier: modifiers.control || modifiers.platform || modifiers.alt,
        index,
        chip_count: context.chips.peek().len(),
        value_count: context.values.peek().len(),
        is_rtl: false,
    });
    if action.stops || action.prevents_default {
        cx.stop_propagation();
    }
    if action.removes {
        context.rows.set_active(None);
        context.remove_at(index);
    }
    if action.opens {
        context.open(Start::First, true, OpenChangeReason::ListNavigation);
    }
    move_from_chip(context, action.focus);
}

impl RenderOnce for ComboboxChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<ComboboxContext>(window, cx);
        let held_focus = use_focus_handle(window, cx);
        let index = context.chips.peek().len();
        context.chips.write().push(held_focus.clone());
        let chip = self
            .attributes
            .draw(cn([chip_look(), self.look]))
            .data("disabled", context.is_disabled)
            .track_focus(&held_focus.tab_stop(false))
            .on_key_down(move |event, _, cx| chip_key(context, index, event, cx))
            .children(self.children);
        provide(ChipContext { index }, chip)
    }
}

fn chip_remove() -> Look {
    let theme = theme();
    Look::new()
        .flex()
        .size_5()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .text_color(theme.muted_foreground)
        .hover(move |look| {
            look.bg(theme.foreground.opacity(0.05))
                .text_color(theme.foreground)
        })
}

ndekoui_gpui::control! {
    ComboboxChipRemove as "combobox-chip-remove" {
        props { disabled: bool = false }
    }
}

fn remove_chip(context: ComboboxContext, index: usize) {
    let removed = context.values.peek().get(index).cloned();
    let active = context.rows.active();
    let active_value = active.and_then(|active| context.row_values.peek().get(active).cloned());
    let clears_active = removed.is_some() && removed == active_value;
    if clears_active {
        context.rows.set_active(None);
    }
    context.remove_at(index);
    context.focus_input();
}

impl RenderOnce for ComboboxChipRemove {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<ComboboxContext>(window, cx);
        let index = use_context::<ChipContext>(window, cx).index;
        self.attributes.set_tab_index(-1);
        let button = BareButton {
            attributes: self.attributes,
            look: cn([chip_remove(), self.look]),
            disabled: self.disabled || context.is_locked(),
            focusable_when_disabled: true,
        };
        bare_button(window, cx, button, move |_, _, cx| {
            cx.stop_propagation();
            remove_chip(context, index);
        })
        .on_mouse_down(MouseButton::Left, keep_focus)
        .child(XIcon::new().look(Look::new().size_3()))
    }
}

ndekoui_gpui::control! {
    ComboboxContent as "combobox-content" {
        props {
            side: Side = Side::Bottom,
            side_offset: f64 = 6.0,
            align: Align = Align::Start,
            align_offset: f64 = 0.0,
        }
    }
}

/// As wide as the control the list hangs from.
fn anchor_width() -> Look {
    Look::new().using(|look, vars| {
        look.w(vars.px("anchor-width"))
            .max_w(vars.px("available-width"))
    })
}

impl RenderOnce for ComboboxContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<ComboboxContext>(window, cx);
        let layer = context.layer;
        let rows = context.rows;
        let is_open = layer.is_open();
        let stage = use_stage(window, cx, is_open, EXIT_MS);
        let inside = use_focus_handle(window, cx);
        let is_inside = context.is_input_inside.get();
        if is_inside {
            use_popup_focus(window, cx, layer, &inside, None);
            use_focus_out(window, cx, layer, &inside, move || {
                context.close(OpenChangeReason::FocusOut);
                context.blur_field();
            });
        }
        let was_mounted = use_hook(window, cx, || CopyValue::new(false));
        use_reactive_effect(window, cx, stage.is_mounted, move |is_mounted| {
            let has_left = was_mounted.get() && !is_mounted;
            was_mounted.set(is_mounted);
            if has_left {
                context.leave_page();
            }
        });
        if !stage.is_mounted {
            return floating(None);
        }
        let last_rows = rows.start_draw();
        context.start_on_choice(&last_rows, stage.is_first, window);
        context.row_values.set(Vec::new());
        let mut role = Role::Group;
        if is_inside {
            role = Role::Dialog;
        }
        let look = cn([menu_popup(), anchor_width(), layer.origin(), self.look]);
        let popup = layer
            .described(self.attributes, role)
            .draw(look)
            .data("empty", context.filtered.peek().is_empty())
            .track_scroll(&rows.outer_scroll())
            .when(is_inside, |popup| {
                popup.track_focus(&inside.tab_stop(false))
            })
            .when(is_open, |popup| {
                popup.on_mouse_down_out(move |event, _, _| layer.press_outside(event))
            })
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_key_down(move |event, _, cx| layer.close_on_escape(event, cx))
            .children(self.children);
        let popup = stage.mark(popup, is_open);
        let spot = Spot {
            side: self.side,
            side_offset: self.side_offset,
            align: self.align,
            align_offset: self.align_offset,
            is_modal: is_open && context.is_modal,
            ..Spot::default()
        };
        let popup = provide(InsidePopup, popup);
        float_beside(layer, layer.anchor_bounds(), spot, popup, window)
    }
}

ndekoui_gpui::control! { ComboboxEmpty as "combobox-empty" {} }

impl RenderOnce for ComboboxEmpty {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<ComboboxContext>(window, cx);
        let is_empty = context.filtered.peek().is_empty();
        if !is_empty {
            return nothing();
        }
        self.attributes.set_default_role(Role::Status);
        let spoken = text_of(&mut self.children);
        self.attributes.set_default_label(spoken);
        let message = Look::new()
            .px_2()
            .py_6()
            .text_center()
            .text_size(px(13.0))
            .text_color(theme().muted_foreground);
        let look = cn([message, self.look]);
        let message = self.attributes.draw(look).children(self.children);
        message.into_any_element()
    }
}

ndekoui_gpui::control! {
    ComboboxList as "combobox-list" {
        options { each: ItemView }
    }
}

impl RenderOnce for ComboboxList {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<ComboboxContext>(window, cx);
        self.attributes.set_default_role(Role::ListBox);
        let filtered = context.filtered.get();
        let mut drawn = Vec::new();
        if let Some(each) = self.each {
            drawn = filtered
                .iter()
                .map(|item| each.call(item.clone()))
                .collect();
        }
        let column = Look::new().flex().flex_col();
        self.attributes
            .draw(cn([column, self.look]))
            .data("empty", filtered.is_empty())
            .track_scroll(&context.rows.scroll())
            .children(drawn)
            .children(self.children)
    }
}

ndekoui_gpui::control! {
    ComboboxItem as "combobox-item" {
        props { disabled: bool = false }
        texts { value }
    }
}

impl RenderOnce for ComboboxItem {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<ComboboxContext>(window, cx);
        let value = self.value.map(String::from).unwrap_or_default();
        let is_chosen = context.values.get().contains(&value);
        let label = text_of(&mut self.children);
        context.row_values.write().push(value.clone());
        let choice = Choice {
            rows: context.rows,
            attributes: self.attributes,
            look: cn([menu_item(), Look::new().flex_shrink_0().pr_8(), self.look]),
            disabled: self.disabled || context.is_disabled,
            label,
            is_chosen,
            is_just_open: Rc::new(|| false),
            choose: Rc::new(move || context.pick(value.clone())),
        };
        choice_row(choice, self.children)
    }
}

ndekoui_gpui::control! { ComboboxGroup as "combobox-group" {} }

impl RenderOnce for ComboboxGroup {
    fn render(mut self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.attributes.set_default_role(Role::Group);
        let column = Look::new().flex().flex_col();
        let look = cn([column, self.look]);
        self.attributes.draw(look).children(self.children)
    }
}

plain_part!(ComboboxGroupLabel as "combobox-group-label", menu_label());

plain_part!(ComboboxSeparator as "combobox-separator", menu_separator().flex_shrink_0());
