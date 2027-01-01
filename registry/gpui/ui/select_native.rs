#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::control::{
    FocusEvents, name_from_label, use_focus_events, use_focus_handle, use_held,
};
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::select::{ItemLabel, SelectTrigger};
use ndekoui_gpui::text_field::{FormEvent, focus_act};

use crate::components::lib::recipes::control_recipe;
use crate::components::ui::label::use_labelled;
use crate::components::ui::select::{Select, SelectContent, SelectItem, SelectLabel, SelectValue};

/// What `option { .. }` becomes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SelectOption {
    value: SharedString,
    text: SharedString,
    is_disabled: bool,
    is_selected: bool,
}

impl SelectOption {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = value.into();
        self
    }

    pub fn disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    pub fn selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn child(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    pub fn key(self, _key: impl Into<ElementId>) -> Self {
        self
    }
}

/// What `optgroup { .. }` becomes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SelectOptionGroup {
    label: SharedString,
    options: Vec<SelectOption>,
}

impl SelectOptionGroup {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn child(mut self, option: SelectOption) -> Self {
        self.options.push(option);
        self
    }

    pub fn children(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
        self.options.extend(options);
        self
    }
}

impl From<SelectOption> for SelectOptionGroup {
    fn from(option: SelectOption) -> Self {
        Self::new().child(option)
    }
}

/// The line of an option, which keeps the height of its font in a browser.
const OPTION_LINE: f32 = 16.0;
const PHONE_OPTION_LINE: f32 = 18.5;

/// Four options and the edges, as a browser shows a list of several choices.
const LIST_HEIGHT: f32 = 106.0;
const PHONE_LIST_HEIGHT: f32 = 116.0;

fn select() -> Look {
    let ink = theme().foreground;
    Look::new()
        .flex()
        .cursor_pointer()
        .items_center()
        .justify_between()
        .gap_2()
        .h_8()
        .pl_2p5()
        .pr_2()
        .text_left()
        .when_data("popup-open", move |look| {
            look.border_color(ink.opacity(0.3))
        })
}

/// A list on a page is as wide as its longest option, whichever one is chosen.
fn longest_text(options: &[SelectOption]) -> SharedString {
    let texts = options.iter().map(|option| option.text.clone());
    let longest = texts.max_by_key(|text| text.chars().count());
    longest.unwrap_or_default()
}

fn list() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .cursor_pointer()
        .max_h(px(PHONE_LIST_HEIGHT))
        .md(|look| look.max_h(px(LIST_HEIGHT)))
        .overflow_y_scroll()
        .py_1()
}

fn row() -> Look {
    let ink = theme().foreground;
    Look::new()
        .flex_shrink_0()
        .px_2p5()
        .py_1()
        .line_height(px(PHONE_OPTION_LINE))
        .md(|look| look.line_height(px(OPTION_LINE)))
        .when_data("checked", move |look| look.bg(ink.opacity(0.05)))
        .disabled(|look| look.opacity(0.5))
}

pub struct SelectNative {
    key: Key,
    attributes: control::Attributes,
    look: Look,
    multiple: bool,
    disabled: bool,
    required: bool,
    value: Option<SharedString>,
    groups: Vec<SelectOptionGroup>,
    on_change: Option<EventHandler<FormEvent>>,
    on_input: Option<EventHandler<FormEvent>>,
    on_focus: Option<EventHandler>,
    on_blur: Option<EventHandler>,
    on_key_down: Option<EventHandler<KeyDownEvent>>,
    on_mounted: Option<EventHandler<FocusHandle>>,
}

component!(SelectNative);
ndekoui_gpui::default_new!(SelectNative);
ndekoui_gpui::attributes!(SelectNative);

macro_rules! handlers {
    ($($name:ident($argument:ty),)*) => {
        $(
            pub fn $name(mut self, $name: impl Fn($argument) + 'static) -> Self {
                self.$name = Some(EventHandler::new($name));
                self
            }
        )*
    };
}

impl SelectNative {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            attributes: control::Attributes::new("select-native"),
            look: Look::new(),
            multiple: false,
            disabled: false,
            required: false,
            value: None,
            groups: Vec::new(),
            on_change: None,
            on_input: None,
            on_focus: None,
            on_blur: None,
            on_key_down: None,
            on_mounted: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn child(mut self, entry: impl Into<SelectOptionGroup>) -> Self {
        self.groups.push(entry.into());
        self
    }

    pub fn children<E: Into<SelectOptionGroup>>(
        mut self,
        entries: impl IntoIterator<Item = E>,
    ) -> Self {
        self.groups.extend(entries.into_iter().map(Into::into));
        self
    }

    handlers! {
        on_change(FormEvent),
        on_input(FormEvent),
        on_focus(()),
        on_blur(()),
        on_key_down(KeyDownEvent),
        on_mounted(FocusHandle),
    }

    fn options(&self) -> Vec<SelectOption> {
        let options = self.groups.iter().flat_map(|group| &group.options);
        options.cloned().collect()
    }

    fn told(&self) -> impl Fn(String) + Clone + 'static {
        let on_change = self.on_change.clone();
        let on_input = self.on_input.clone();
        move |value: String| {
            if let Some(on_input) = &on_input {
                on_input.call(FormEvent::new(value.clone()));
            }
            if let Some(on_change) = &on_change {
                on_change.call(FormEvent::new(value.clone()));
            }
        }
    }

    fn draw_menu(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let options = self.options();
        let first = first_value(&options);
        let longest = longest_text(&options);
        let labels = options
            .iter()
            .map(|option| ItemLabel::new(option.value.to_string(), option.text.to_string()));
        let told = self.told();
        // The list opens inside this box, so the focus has not left while someone chooses.
        let around = use_focus_handle(window, cx);
        let events = FocusEvents {
            on_focus: self.on_focus,
            on_blur: self.on_blur,
            on_mounted: self.on_mounted,
        };
        use_focus_events(window, cx, &around, events);
        let rows = self.groups.into_iter().flat_map(menu_rows);
        let content = SelectContent::new().children(rows);
        let room_for_longest = div()
            .look(Look::new().h_0().overflow_hidden().whitespace_nowrap())
            .data("aria-hidden", true)
            .child(longest);
        let theme = theme();
        let chevron = Look::new()
            .flex_shrink_0()
            .size_4()
            .text_color(theme.muted_foreground);
        let trigger = SelectTrigger::new()
            .attributes(self.attributes)
            .look(cn([control_recipe(), select(), self.look]))
            .child(
                div()
                    .look(Look::new().flex().flex_col().min_w_0())
                    .child(SelectValue::new().look(Look::new().flex_none()))
                    .child(room_for_longest),
            )
            .child(ChevronDownIcon::new().look(chevron));
        let chosen = Select::new()
            .items(labels.collect())
            .disabled(self.disabled)
            .required(self.required)
            .default_value(first)
            .when_some(self.value, |select, value| {
                select.value(Some(value.to_string()))
            })
            .on_value_change(move |value| told(value.unwrap_or_default()))
            .child(trigger)
            .child(content);
        div()
            .id("select-native-box")
            .look(Look::new().relative().flex())
            .track_focus(&around)
            .when_some(self.on_key_down, |element, on_key_down| {
                element.capture_key_down(move |event, window, cx| {
                    control::handle(window, cx, || on_key_down.call(event.clone()));
                })
            })
            .child(chosen)
            .into_any_element()
    }
}

/// Without a selected option, a list shows its first one.
fn first_value(options: &[SelectOption]) -> SharedString {
    let selected = options.iter().rev().find(|option| option.is_selected);
    let enabled = options.iter().find(|option| !option.is_disabled);
    let first = selected.or(enabled);
    first.map(|option| option.value.clone()).unwrap_or_default()
}

fn menu_rows(group: SelectOptionGroup) -> Vec<AnyElement> {
    let mut rows = Vec::new();
    let has_label = !group.label.is_empty();
    if has_label {
        rows.push(SelectLabel::new().child(group.label).into_any_element());
    }
    for option in group.options {
        let row = SelectItem::new()
            .key(option.value.clone())
            .value(option.value)
            .disabled(option.is_disabled)
            .child(option.text);
        rows.push(row.into_any_element());
    }
    rows
}

fn next_enabled(options: &[SelectOption], from: Option<usize>, key: &str) -> Option<usize> {
    let is_enabled = |index: &usize| !options[*index].is_disabled;
    let start = from.map_or(0, |index| index + 1);
    let end = from.unwrap_or(options.len());
    match key {
        "down" => (start..options.len()).find(is_enabled),
        "up" => (0..end).rev().find(is_enabled),
        "home" => (0..options.len()).find(is_enabled),
        "end" => (0..options.len()).rev().find(is_enabled),
        _ => None,
    }
}

fn picked_with(chosen: &[SharedString], value: &SharedString, adds: bool) -> Vec<SharedString> {
    if !adds {
        return vec![value.clone()];
    }
    let mut next = chosen.to_vec();
    let place = next.iter().position(|held| held == value);
    match place {
        Some(place) => {
            next.remove(place);
        }
        None => next.push(value.clone()),
    }
    next
}

struct ChoiceList {
    key: Key,
    native: SelectNative,
}

component!(ChoiceList);

/// `multiple` shows every option. A press chooses one, with the command key it adds one.
impl RenderOnce for ChoiceList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = self.native.options();
        let told = self.native.told();
        let native = self.native;
        let selected = options.iter().filter(|option| option.is_selected);
        let first: Vec<_> = selected.map(|option| option.value.clone()).collect();
        let given = native.value.map(|value| vec![value]);
        let on_change = Callback::new(move |values: Vec<SharedString>| {
            let value = values.first().cloned().unwrap_or_default();
            told(value.to_string());
        });
        let chosen = use_held(window, cx, given, || first, Some(on_change));
        let active = use_hook(window, cx, || CopyValue::new(None::<usize>));
        let held_focus = use_focus_handle(window, cx);
        let is_enabled = !native.disabled;
        let focus = native
            .attributes
            .focus_of(window, cx, &held_focus, is_enabled);
        let events = FocusEvents {
            on_focus: native.on_focus,
            on_blur: native.on_blur,
            on_mounted: native.on_mounted,
        };
        use_focus_events(window, cx, &focus, events);
        let act = focus_act(&focus);
        let mut attributes = native.attributes;
        if let Some(id) = attributes.name() {
            let act = act.clone();
            use_labelled(window, cx, id, move |window, cx| act(window, cx));
        }
        let label = name_from_label(window, cx, act);
        attributes.set_default_label(label);
        attributes.set_default_role(Role::ListBox);
        let values = chosen.get();
        let rows = options.iter().enumerate().map(|(index, option)| {
            let is_chosen = values.contains(&option.value);
            let value = option.value.clone();
            let is_open = is_enabled && !option.is_disabled;
            div()
                .id(("option", index))
                .look(row())
                .role(Role::ListBoxOption)
                .aria_selected(is_chosen)
                .data("checked", is_chosen)
                .data("disabled", option.is_disabled)
                .when(is_open, |row| {
                    row.on_click(move |event, _, cx| {
                        let adds = event.modifiers().secondary(cx);
                        active.set(Some(index));
                        chosen.change(picked_with(&chosen.peek(), &value, adds));
                    })
                })
                .child(option.text.clone())
        });
        let rows: Vec<_> = rows.collect();
        let on_key_down = native.on_key_down;
        attributes
            .draw(cn([control_recipe(), list(), native.look]))
            .data("disabled", native.disabled)
            .when(is_enabled, |list| list.track_focus(&focus))
            .on_key_down(move |event, window, cx| {
                let asked = control::handle(window, cx, || {
                    if let Some(on_key_down) = &on_key_down {
                        on_key_down.call(event.clone());
                    }
                });
                let from = *active.peek();
                let next = next_enabled(&options, from, &event.keystroke.key);
                let next = next.filter(|_| !asked.prevents_default);
                if let Some(next) = next {
                    cx.stop_propagation();
                    active.set(Some(next));
                    chosen.change(vec![options[next].value.clone()]);
                }
            })
            .children(rows)
    }
}

impl RenderOnce for SelectNative {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.multiple {
            let list = ChoiceList {
                key: Key::here(),
                native: self,
            };
            return list.into_any_element();
        }
        self.draw_menu(window, cx)
    }
}
