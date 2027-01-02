use leptos::context::Provider;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::combobox::{
    ClosedInput, base_equal, close_reaches_focus_manager, filter_indices, input_after_close,
    toggled, without_index,
};
use ndekoui_core::dismiss::{OutsidePressEvents, PressMode};
use ndekoui_core::list_navigation::{ListClose, ListOptions, OpeningHighlight};
use ndekoui_core::popup::{InteractionType, OpenChangeReason};
use web_sys::{Element, Event, HtmlElement, HtmlInputElement};

pub use ndekoui_core::select::ItemLabel;

use crate::checkable::hidden_input_style;
use crate::dialog::closing_interaction;
use crate::dismiss::{DismissOptions, use_dismiss};
use crate::field::FieldContext;
use crate::labelable::use_labelable_id;
use crate::list_navigation::{ListNavigation, ListNavigationOptions, use_list_navigation};
use crate::menu::{holds, page_order};
use crate::motion::{TransitionPresence, use_transition_status};

mod chips;
mod input;
mod item;
mod popup;

pub use crate::menu::{MenuGroup as ComboboxGroup, MenuGroupLabel as ComboboxGroupLabel};
pub use chips::{ComboboxChip, ComboboxChipRemove, ComboboxChips};
pub use input::{ComboboxClear, ComboboxIcon, ComboboxInput, ComboboxInputGroup, ComboboxTrigger};
pub use item::{ComboboxItem, ComboboxItemIndicator};
pub use popup::{ComboboxEmpty, ComboboxList, ComboboxPopup, ComboboxPortal, ComboboxPositioner};

const TRUE: &str = "true";
const LIST_SUFFIX: &str = "-list";
const POPUP_SUFFIX: &str = "-popup";
const HIDDEN_INPUT_SUFFIX: &str = "-hidden-input";

type ElementSignal = RwSignal<Option<Element>, LocalStorage>;

#[derive(Clone)]
struct Entry {
    number: u64,
    element: Element,
    value: String,
}

#[derive(Clone, Copy)]
struct Combobox {
    open: Signal<bool>,
    own_open: RwSignal<bool>,
    on_open_change: Option<Callback<bool>>,
    values: Signal<Vec<String>>,
    own_values: RwSignal<Vec<String>>,
    on_value_change: Option<Callback<Vec<String>>>,
    multiple: bool,
    items: Signal<Vec<ItemLabel>>,
    filtered: Memo<Vec<ItemLabel>>,
    input_value: RwSignal<String>,
    on_input_value_change: Option<Callback<String>>,
    close_query: RwSignal<Option<String>>,
    query_changed: RwSignal<bool>,
    input_inside_popup: RwSignal<bool>,
    modal: bool,
    disabled: Signal<bool>,
    read_only: bool,
    required: bool,
    transition: TransitionPresence,
    open_method: RwSignal<Option<InteractionType>>,
    closed_with: RwSignal<Option<InteractionType>>,
    id: Signal<String>,
    trigger: ElementSignal,
    input: ElementSignal,
    input_group: ElementSignal,
    chips_container: ElementSignal,
    clear: ElementSignal,
    positioner: ElementSignal,
    popup: ElementSignal,
    list: ElementSignal,
    start_dismiss: ElementSignal,
    end_dismiss: ElementSignal,
    items_drawn: RwSignal<Vec<Entry>, LocalStorage>,
    item_elements: Signal<Vec<Element>, LocalStorage>,
    chips: RwSignal<Vec<Entry>, LocalStorage>,
    active: RwSignal<Option<usize>>,
    selected: Memo<Option<usize>>,
    pressed_item: StoredValue<Option<Element>, LocalStorage>,
    side: RwSignal<Option<&'static str>>,
    field: Option<FieldContext>,
}

impl Combobox {
    fn set_open(self, open: bool, reason: OpenChangeReason, event: Option<Event>, typed: bool) {
        let Some(current) = self.open.try_get_untracked() else {
            return;
        };
        if current == open {
            return;
        }
        if let Some(on_open_change) = self.on_open_change {
            on_open_change.run(open);
        }
        let interaction = closing_interaction(event.as_ref());
        let was_closing = self.close_query.get_untracked().is_some();
        let reopens = open && was_closing;
        if reopens {
            self.reopen(typed);
        }
        let closes_after_typing = !open && self.query_changed.get_untracked();
        if closes_after_typing {
            self.keep_query_while_closing();
        }
        if open {
            self.open_method.set(interaction);
        } else {
            let reaches = close_reaches_focus_manager(reason);
            let recorded = interaction.filter(|_| reaches);
            self.closed_with.set(recorded);
        }
        self.own_open.set(open);
        let leaves =
            reason == OpenChangeReason::FocusOut || reason == OpenChangeReason::OutsidePress;
        let inside_popup = self.input_inside_popup.get_untracked();
        let leaves_field = !open && leaves && inside_popup;
        if leaves_field {
            self.blur_field();
        }
    }

    fn reopen(self, typed: bool) {
        let text = self.input_value.get_untracked();
        let close_query = self.close_query.get_untracked().unwrap_or_default();
        let inside_popup = self.input_inside_popup.get_untracked();
        let has_text = !text.is_empty();
        let names_query = text.trim() == close_query;
        let names_label = text == self.selected_label();
        let names_closing = names_query || names_label;
        let clears = !typed && inside_popup && has_text && names_closing;
        let is_single_label = !self.multiple && !inside_popup && names_label;
        let forgets = clears || !has_text || is_single_label;
        if !typed && forgets {
            self.query_changed.set(false);
        }
        self.close_query.set(None);
        if clears {
            self.set_input(String::new(), false);
        }
    }

    fn keep_query_while_closing(self) {
        let text = self.input_value.get_untracked();
        let query = text.trim().to_string();
        let is_empty = query.is_empty();
        self.close_query.set(Some(query));
        if !self.multiple {
            if is_empty {
                self.query_changed.set(false);
            }
            return;
        }
        let inside_popup = self.input_inside_popup.get_untracked();
        if inside_popup {
            self.highlight(None);
            return;
        }
        self.set_input(String::new(), false);
    }

    fn set_input(self, text: String, typed: bool) {
        let current = self.input_value.get_untracked();
        if typed {
            let is_open = self.open.get_untracked();
            let was_closing = self.close_query.get_untracked().is_some();
            if is_open && was_closing {
                self.close_query.set(None);
            }
            let has_query = !text.trim().is_empty();
            if has_query {
                self.query_changed.set(true);
            }
            self.scroll_list_to_top();
        }
        if current == text {
            return;
        }
        if let Some(on_input_value_change) = self.on_input_value_change {
            on_input_value_change.run(text.clone());
        }
        self.input_value.set(text);
    }

    fn scroll_list_to_top(self) {
        let Some(popup) = self.popup.get_untracked() else {
            return;
        };
        let Some(list) = self.list.get_untracked() else {
            return;
        };
        let mut current = Some(list);
        while let Some(element) = current {
            let is_inside = popup.contains(Some(element.as_ref()));
            if !is_inside {
                return;
            }
            let scrolls = element.scroll_height() > element.client_height();
            if scrolls {
                element.set_scroll_top(0);
                return;
            }
            current = element.parent_element();
        }
    }

    fn set_values(self, values: Vec<String>) {
        let current = self.values.get_untracked();
        if current == values {
            return;
        }
        if let Some(on_value_change) = self.on_value_change {
            on_value_change.run(values.clone());
        }
        self.own_values.set(values);
        let inside_popup = self.input_inside_popup.get_untracked();
        let fills_input = !self.multiple && !inside_popup;
        if fills_input {
            let label = self.selected_label();
            self.set_input(label, false);
        }
    }

    fn pick(self, value: String, event: Option<Event>) {
        if !self.multiple {
            self.set_values(vec![value]);
            self.set_open(false, OpenChangeReason::ItemPress, event, false);
            return;
        }
        let current = self.values.get_untracked();
        let next = toggled(&current, &value);
        self.set_values(next);
        let was_filtering = self.input_text_trimmed_is_set();
        if !was_filtering {
            return;
        }
        let inside_popup = self.input_inside_popup.get_untracked();
        if inside_popup {
            self.set_input(String::new(), false);
            return;
        }
        self.set_open(false, OpenChangeReason::ItemPress, event, false);
    }

    fn input_text_trimmed_is_set(self) -> bool {
        let Some(input) = self.input_element() else {
            return false;
        };
        let text = input.value();
        !text.trim().is_empty()
    }

    fn remove_value_at(self, index: usize) {
        let current = self.values.get_untracked();
        let next = without_index(&current, index);
        self.set_values(next);
    }

    fn clear_all(self) {
        self.set_input(String::new(), false);
        self.set_values(Vec::new());
        self.highlight(None);
    }

    fn label_of(self, value: &str) -> String {
        let found = self.items.with_untracked(|items| {
            let item = items.iter().find(|item| item.value == value)?;
            Some(item.label.clone())
        });
        found.unwrap_or_else(|| value.to_string())
    }

    fn selected_label(self) -> String {
        if self.multiple {
            return String::new();
        }
        let values = self.values.get_untracked();
        let Some(value) = values.first() else {
            return String::new();
        };
        self.label_of(value)
    }

    fn blur_field(self) {
        let Some(field) = self.field else {
            return;
        };
        field.set_touched(true);
        field.set_focused(false);
        let validates = field.validates_on_blur();
        if !validates {
            return;
        }
        let values = self.values.get_untracked();
        let joined = values.join(",");
        field.commit(joined);
    }

    fn join_item(self, entry: Entry) {
        join_entry(self.items_drawn, entry);
    }

    fn leave_item(self, number: u64) {
        leave_entry(self.items_drawn, number);
    }

    fn index_of(self, number: u64) -> Option<usize> {
        self.items_drawn
            .with(|entries| entries.iter().position(|entry| entry.number == number))
    }

    fn highlight(self, index: Option<usize>) {
        let current = self.active.get_untracked();
        if current == index {
            return;
        }
        self.active.set(index);
    }

    fn press_active(self) {
        let Some(index) = self.active.get_untracked() else {
            return;
        };
        let element = self.items_drawn.with_untracked(|entries| {
            let entry = entries.get(index)?;
            Some(entry.element.clone())
        });
        let Some(element) = element else {
            return;
        };
        let Some(element) = element.dyn_ref::<HtmlElement>() else {
            return;
        };
        element.click();
    }

    fn input_element(self) -> Option<HtmlInputElement> {
        let input = self.input.get_untracked()?;
        input.dyn_into::<HtmlInputElement>().ok()
    }

    fn focus_input(self) {
        let Some(input) = self.input_element() else {
            return;
        };
        let _ = input.focus();
    }

    fn holds_part(self, element: &Element) -> bool {
        let trigger = self.trigger.get_untracked();
        let clear = self.clear.get_untracked();
        let chips = self.chips_container.get_untracked();
        let group = self.input_group.get_untracked();
        let input = self.input.get_untracked();
        let in_trigger = holds(trigger.as_ref(), element);
        let in_clear = holds(clear.as_ref(), element);
        let in_chips = holds(chips.as_ref(), element);
        let in_group = holds(group.as_ref(), element);
        let in_input = holds(input.as_ref(), element);
        in_trigger || in_clear || in_chips || in_group || in_input
    }

    fn is_mounted(self) -> bool {
        self.transition.is_mounted()
    }

    fn list_id(self) -> String {
        let id = self.id.get();
        format!("{id}{LIST_SUFFIX}")
    }

    fn popup_id(self) -> String {
        let id = self.id.get();
        format!("{id}{POPUP_SUFFIX}")
    }

    fn item_id(self, index: usize) -> String {
        let id = self.id.get();
        format!("{id}-{index}")
    }

    fn has_value(self) -> bool {
        self.values.with(|values| !values.is_empty())
    }

    fn is_list_empty(self) -> bool {
        self.filtered.with(Vec::is_empty)
    }
}

fn join_entry(entries: RwSignal<Vec<Entry>, LocalStorage>, entry: Entry) {
    entries.update(|held| {
        held.retain(|kept| kept.number != entry.number);
        held.push(entry);
        held.sort_by(|first, second| page_order(&first.element, &second.element));
    });
}

fn leave_entry(entries: RwSignal<Vec<Entry>, LocalStorage>, number: u64) {
    entries.try_update(|held| {
        held.retain(|kept| kept.number != number);
    });
}

#[derive(Clone, Copy)]
struct ComboboxContext {
    combobox: Combobox,
    navigation: ListNavigation,
}

fn use_combobox() -> ComboboxContext {
    let context = use_context::<ComboboxContext>();
    context.expect("a combobox part is drawn inside ComboboxRoot")
}

pub fn use_combobox_items() -> Signal<Vec<ItemLabel>> {
    let combobox = use_combobox().combobox;
    combobox.filtered.into()
}

#[component]
pub fn ComboboxRoot(
    #[prop(into)] items: Signal<Vec<ItemLabel>>,
    #[prop(optional)] multiple: bool,
    #[prop(into, optional)] value: MaybeProp<Vec<String>>,
    #[prop(optional)] default_value: Vec<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<Vec<String>>>,
    #[prop(into, optional)] on_input_value_change: Option<Callback<String>>,
    #[prop(into, optional)] input_value: MaybeProp<String>,
    #[prop(into, optional)] open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] name: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(optional)] read_only: bool,
    #[prop(optional)] required: bool,
    #[prop(optional)] modal: bool,
    #[prop(optional, default = true)] loop_focus: bool,
    #[prop(optional, default = true)] highlight_item_on_hover: bool,
    children: Children,
) -> impl IntoView {
    let field = FieldContext::around();
    let control_id = use_labelable_id(id);
    let own_open = RwSignal::new(default_open);
    let open = Signal::derive(move || {
        let given = open.get();
        given.unwrap_or_else(|| own_open.get())
    });
    let own_values = RwSignal::new(default_value);
    let values = Signal::derive(move || {
        let given = value.get();
        given.unwrap_or_else(|| own_values.get())
    });
    let disabled = Signal::derive(move || {
        let own = disabled.get();
        let from_field = field.is_some_and(FieldContext::is_disabled);
        own || from_field
    });
    let given_input = input_value;
    let starting = starting_label(items, values, multiple);
    let given_text = given_input.get_untracked();
    let first_label = given_text.unwrap_or(starting);
    let input_value = RwSignal::new(first_label);
    Effect::new(move |_| {
        let Some(given) = given_input.get() else {
            return;
        };
        let is_same = input_value.with_untracked(|text| *text == given);
        if is_same {
            return;
        }
        input_value.set(given);
    });
    let close_query = RwSignal::new(None);
    let query_changed = RwSignal::new(false);
    let filtered = Memo::new(move |_| {
        let is_open = open.get();
        let closing = close_query.get();
        let text = input_value.get();
        let query = query_of(is_open, closing, &text);
        let changed = query_changed.get();
        let chosen = values.get();
        let single_label = single_label_of(items, &chosen, multiple, changed);
        items.with(|all| filter_items(all, &query, single_label.as_deref()))
    });
    let transition = use_transition_status(open);
    let items_drawn: RwSignal<Vec<Entry>, LocalStorage> = RwSignal::new_local(Vec::new());
    let item_elements = Signal::derive_local(move || {
        items_drawn.with(|held| {
            let elements = held.iter().map(|entry| entry.element.clone());
            elements.collect()
        })
    });
    // While the list is open, a pick leaves the highlight where it is: only the items move it.
    let selected = Memo::new(move |_| {
        let is_open = open.get();
        let chosen = if is_open {
            values.get_untracked()
        } else {
            values.get()
        };
        items_drawn.with(|held| held.iter().position(|entry| chosen.contains(&entry.value)))
    });
    let combobox = Combobox {
        open,
        own_open,
        on_open_change,
        values,
        own_values,
        on_value_change,
        multiple,
        items,
        filtered,
        input_value,
        on_input_value_change,
        close_query,
        query_changed,
        input_inside_popup: RwSignal::new(true),
        modal,
        disabled,
        read_only,
        required,
        transition,
        open_method: RwSignal::new(None),
        closed_with: RwSignal::new(None),
        id: control_id,
        trigger: RwSignal::new_local(None),
        input: RwSignal::new_local(None),
        input_group: RwSignal::new_local(None),
        chips_container: RwSignal::new_local(None),
        clear: RwSignal::new_local(None),
        positioner: RwSignal::new_local(None),
        popup: RwSignal::new_local(None),
        list: RwSignal::new_local(None),
        start_dismiss: RwSignal::new_local(None),
        end_dismiss: RwSignal::new_local(None),
        items_drawn,
        item_elements,
        chips: RwSignal::new_local(Vec::new()),
        active: RwSignal::new(None),
        selected,
        pressed_item: StoredValue::new_local(None),
        side: RwSignal::new(None),
        field,
    };
    let settings = ListOptions {
        loops: loop_focus,
        allows_escape: loop_focus,
        virtual_focus: true,
        ..ListOptions::default()
    };
    let navigation = use_list_navigation(navigation_options(
        combobox,
        settings,
        highlight_item_on_hover,
    ));
    follow_combobox(combobox);
    let context = ComboboxContext {
        combobox,
        navigation,
    };
    view! {
        <Provider value=context>
            {children()}
            <HiddenInput combobox=combobox name=name/>
        </Provider>
    }
}

fn starting_label(
    items: Signal<Vec<ItemLabel>>,
    values: Signal<Vec<String>>,
    multiple: bool,
) -> String {
    if multiple {
        return String::new();
    }
    let chosen = values.get_untracked();
    let Some(value) = chosen.first() else {
        return String::new();
    };
    items.with_untracked(|all| {
        let found = all.iter().find(|item| &item.value == value);
        found.map_or_else(|| value.clone(), |item| item.label.clone())
    })
}

fn query_of(is_open: bool, closing: Option<String>, text: &str) -> String {
    let keeps_closing = !is_open && closing.is_some();
    if keeps_closing {
        return closing.unwrap_or_default();
    }
    text.trim().to_string()
}

fn single_label_of(
    items: Signal<Vec<ItemLabel>>,
    chosen: &[String],
    multiple: bool,
    query_changed: bool,
) -> Option<String> {
    let reads_label = !multiple && !query_changed;
    if !reads_label {
        return None;
    }
    let value = chosen.first()?;
    items.with(|all| {
        let item = all.iter().find(|item| &item.value == value)?;
        Some(item.label.clone())
    })
}

fn filter_items(items: &[ItemLabel], query: &str, selected: Option<&str>) -> Vec<ItemLabel> {
    let labels: Vec<&str> = items.iter().map(|item| item.label.as_str()).collect();
    let kept = filter_with_page_collator(&labels, query, selected);
    let mut filtered = Vec::with_capacity(kept.len());
    for index in kept {
        filtered.push(items[index].clone());
    }
    filtered
}

#[cfg(target_arch = "wasm32")]
fn filter_with_page_collator(labels: &[&str], query: &str, selected: Option<&str>) -> Vec<usize> {
    let Some(equal) = page_equal() else {
        return filter_indices(labels, query, selected, base_equal);
    };
    filter_indices(labels, query, selected, equal)
}

#[cfg(not(target_arch = "wasm32"))]
fn filter_with_page_collator(labels: &[&str], query: &str, selected: Option<&str>) -> Vec<usize> {
    filter_indices(labels, query, selected, base_equal)
}

#[cfg(target_arch = "wasm32")]
fn page_equal() -> Option<impl Fn(&str, &str) -> bool> {
    use leptos::wasm_bindgen::JsValue;
    let options = js_sys::Object::new();
    let sensitivity = js_sys::Reflect::set(&options, &"sensitivity".into(), &"base".into());
    let punctuation = js_sys::Reflect::set(&options, &"ignorePunctuation".into(), &true.into());
    let is_set = sensitivity.is_ok() && punctuation.is_ok();
    if !is_set {
        return None;
    }
    let collator = js_sys::Intl::Collator::new(&js_sys::Array::new(), &options);
    let compare = collator.compare();
    let equal = move |left: &str, right: &str| {
        let left = JsValue::from_str(left);
        let right = JsValue::from_str(right);
        let order = compare.call2(&JsValue::NULL, &left, &right);
        let order = order.ok().and_then(|order| order.as_f64());
        order == Some(0.0)
    };
    Some(equal)
}

fn navigation_options(
    combobox: Combobox,
    settings: ListOptions,
    highlights_on_hover: bool,
) -> ListNavigationOptions {
    let on_navigate = Callback::new(move |(index, event): (Option<usize>, Option<Event>)| {
        let is_open = combobox.open.get_untracked();
        let from_code = event.is_none() && !is_open;
        let ending = combobox.transition.ending_style().is_some();
        if from_code || ending {
            return;
        }
        combobox.highlight(index);
    });
    let on_open = Callback::new(move |event: Event| {
        combobox.set_open(true, OpenChangeReason::ListNavigation, Some(event), false);
    });
    let on_close = Callback::new(move |(close, event): (ListClose, Event)| {
        let reason = list_close_reason(close);
        combobox.set_open(false, reason, Some(event), false);
    });
    let settings = Signal::derive(move || {
        let changed = combobox.query_changed.get();
        let mut current = settings;
        if changed {
            current.opening_highlight = OpeningHighlight::Never;
        }
        let inside_popup = combobox.input_inside_popup.get();
        current.typeable_trigger = !inside_popup;
        current
    });
    ListNavigationOptions {
        open: combobox.open,
        popup: combobox.popup.into(),
        trigger: combobox.input.into(),
        items: combobox.item_elements,
        active: combobox.active.into(),
        selected: combobox.selected.into(),
        settings,
        highlights_on_hover: Signal::stored(highlights_on_hover),
        resets_on_pointer_leave: Signal::stored(true),
        disabled: combobox.disabled,
        on_navigate,
        on_open,
        on_close,
        return_focus: combobox.input.into(),
    }
}

fn list_close_reason(close: ListClose) -> OpenChangeReason {
    match close {
        ListClose::Navigation => OpenChangeReason::ListNavigation,
        ListClose::FocusOut => OpenChangeReason::FocusOut,
    }
}

fn follow_combobox(combobox: Combobox) {
    let listens = Signal::derive(move || {
        let is_open = combobox.open.get();
        let is_disabled = combobox.disabled.get();
        is_open && !is_disabled
    });
    let is_trigger = Callback::new(move |element: Element| combobox.holds_part(&element));
    let on_dismiss = Callback::new(move |(reason, event): (OpenChangeReason, Event)| {
        combobox.set_open(false, reason, Some(event), false);
    });
    let events = OutsidePressEvents {
        mouse: PressMode::Sloppy,
        touch: PressMode::Intentional,
    };
    use_dismiss(DismissOptions {
        open: listens,
        popup: combobox.positioner.into(),
        outside_press_events: Signal::stored(events),
        is_trigger: Some(is_trigger),
        on_dismiss: Some(on_dismiss),
        ..DismissOptions::new()
    });
    follow_field(combobox);
    Effect::new(move |_| {
        let is_open = combobox.open.get();
        if is_open {
            return;
        }
        combobox.open_method.set(None);
    });
    Effect::new(move |was_mounted: Option<bool>| {
        let is_mounted = combobox.is_mounted();
        let left = was_mounted == Some(true) && !is_mounted;
        if left {
            leave_page(combobox);
        }
        is_mounted
    });
}

fn leave_page(combobox: Combobox) {
    combobox.query_changed.set(false);
    combobox.close_query.set(None);
    combobox.highlight(None);
    let text = combobox.input_value.get_untracked();
    let selected_label = combobox.selected_label();
    let inside_popup = combobox.input_inside_popup.get_untracked();
    let closed = ClosedInput {
        multiple: combobox.multiple,
        inside_popup,
        text: &text,
        selected_label: &selected_label,
    };
    let Some(next) = input_after_close(closed) else {
        return;
    };
    combobox.set_input(next, false);
}

fn follow_field(combobox: Combobox) {
    let Some(field) = combobox.field else {
        return;
    };
    Effect::new(move |_| {
        let is_filled = combobox.has_value();
        field.set_filled(is_filled);
    });
    Effect::new(move |previous: Option<Vec<String>>| {
        let values = combobox.values.get();
        let Some(previous) = previous else {
            return values;
        };
        if previous == values {
            return values;
        }
        let text = values.join(",");
        let is_dirty = field.is_dirty_value(&text);
        field.set_dirty(is_dirty);
        field.change(text);
        values
    });
}

#[component]
pub fn ComboboxValue(
    #[prop(into, optional)] placeholder: MaybeProp<String>,
    #[prop(optional)] children: Option<Callback<Vec<String>, AnyView>>,
) -> impl IntoView {
    let combobox = use_combobox().combobox;
    move || {
        let values = combobox.values.get();
        if let Some(children) = children {
            return children.run(values);
        }
        let has_value = !values.is_empty();
        let shown = placeholder.get();
        let shows_placeholder = !has_value && shown.is_some();
        if shows_placeholder {
            return shown.unwrap_or_default().into_any();
        }
        let mut labels = Vec::with_capacity(values.len());
        for value in &values {
            labels.push(combobox.label_of(value));
        }
        labels.join(", ").into_any()
    }
}

fn focus_target_of(combobox: Combobox) -> Option<Element> {
    let inside_popup = combobox.input_inside_popup.get_untracked();
    if inside_popup {
        return combobox.trigger.get_untracked();
    }
    combobox.input.get_untracked()
}

#[component]
fn HiddenInput(combobox: Combobox, name: MaybeProp<String>) -> impl IntoView {
    let node = NodeRef::<leptos::html::Input>::new();
    let multiple = combobox.multiple;
    let field_name = move || {
        let given = name.get();
        given.filter(|_| !multiple)
    };
    let id = move || {
        let named = field_name().is_some();
        if named {
            return None;
        }
        let id = combobox.id.get();
        Some(format!("{id}{HIDDEN_INPUT_SUFFIX}"))
    };
    let style = move || {
        let named = field_name().is_some();
        hidden_input_style(named)
    };
    let value = move || {
        if multiple {
            return String::new();
        }
        let values = combobox.values.get();
        values.first().cloned().unwrap_or_default()
    };
    let required = move || {
        let has_values = combobox.has_value();
        let has_several = multiple && has_values;
        combobox.required && !has_several
    };
    let aria_invalid = move || {
        let field = combobox.field?;
        let is_disabled = combobox.disabled.get();
        let state = field.state();
        let is_invalid = state.valid == Some(false);
        let shows_invalid = is_invalid && !is_disabled;
        shows_invalid.then_some(TRUE)
    };
    let focus = move |_| {
        let target = focus_target_of(combobox);
        let Some(target) = target else {
            return;
        };
        let Some(target) = target.dyn_ref::<HtmlElement>() else {
            return;
        };
        let _ = target.focus();
    };
    let names = move || {
        let given = name.get();
        let shares = given.filter(|_| multiple);
        let Some(given) = shares else {
            return Vec::new();
        };
        let values = combobox.values.get();
        let mut inputs = Vec::with_capacity(values.len());
        for value in values {
            inputs.push(view! { <input type="hidden" name=given.clone() value=value/> });
        }
        inputs
    };
    if let Some(field) = combobox.field {
        Effect::new(move |_| {
            let Some(input) = node.get() else {
                return;
            };
            let input: HtmlInputElement = input;
            field.register_control(input);
        });
        on_cleanup(move || field.forget_control());
    }
    view! {
        <input
            node_ref=node
            id=id
            name=field_name
            value=value
            disabled=move || combobox.disabled.get()
            required=required
            readonly=combobox.read_only
            style=style
            tabindex=-1
            aria-hidden=TRUE
            aria-invalid=aria_invalid
            on:focus=focus
        />
        {names}
    }
}
