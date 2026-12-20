use std::time::Duration;

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::composite::Modifiers;
use ndekoui_core::typeahead::{SessionChange, Typeahead, TypeaheadItem, TypeaheadKey};
use web_sys::{Element, Event, FocusEvent, KeyboardEvent, Node};

use crate::list_navigation::is_element_visible;

const NATIVELY_DISABLED: &str = ":disabled";
const DISABLED: &str = "disabled";
const ARIA_DISABLED: &str = "aria-disabled";
const TRUE: &str = "true";
const GIVEN_LABEL: &str = "ndekouiLabel";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemReach {
    #[default]
    Shown,
    Enabled,
}

#[derive(Clone, Copy)]
pub struct TypeaheadOptions {
    pub open: Signal<bool>,
    pub items: Signal<Vec<Element>, LocalStorage>,
    pub active: Signal<Option<usize>>,
    pub selected: Signal<Option<usize>>,
    pub reset_ms: u32,
    pub disabled: Signal<bool>,
    pub trigger: Signal<Option<Element>, LocalStorage>,
    pub popup: Signal<Option<Element>, LocalStorage>,
    pub on_match: Callback<(usize, Event)>,
    pub on_typing: Option<Callback<bool>>,
    pub reach: ItemReach,
}

#[derive(Clone, Copy)]
pub struct TypeaheadKeys {
    options: TypeaheadOptions,
    matching: StoredValue<Typeahead>,
    timer: StoredValue<Option<TimeoutHandle>>,
}

pub fn use_typeahead(options: TypeaheadOptions) -> TypeaheadKeys {
    let selected = options.selected.get_untracked();
    let active = options.active.get_untracked();
    let matching = Typeahead::new(selected, active);
    let keys = TypeaheadKeys {
        options,
        matching: StoredValue::new(matching),
        timer: StoredValue::new(None),
    };
    Effect::new(move |_| {
        let open = options.open.get();
        let selected = options.selected.get();
        let change = keys
            .matching
            .try_update_value(|matching| matching.follow(open, selected));
        let Some(SessionChange::Cleared { typing_ended }) = change else {
            return;
        };
        keys.clear_timer();
        if typing_ended {
            keys.report_typing(false);
        }
    });
    on_cleanup(move || keys.clear_timer());
    keys
}

impl TypeaheadKeys {
    pub fn key_down(&self, event: &KeyboardEvent) {
        let disabled = self.options.disabled.try_get_untracked();
        let is_off = disabled.unwrap_or(true);
        if is_off {
            return;
        }
        let elements = self.options.items.get_untracked();
        let labels = labels_of(&elements);
        let reach = self.options.reach;
        let items = typeahead_items(&elements, &labels, reach);
        let key = event.key();
        let press = TypeaheadKey {
            key: &key,
            modifiers: modifiers_of(event),
            open: self.options.open.get_untracked(),
            selected: self.options.selected.get_untracked(),
            active: self.options.active.get_untracked(),
        };
        let response = self
            .matching
            .try_update_value(|matching| matching.key_down(press, &items));
        let Some(response) = response else {
            return;
        };
        if response.stops {
            event.prevent_default();
            event.stop_propagation();
        }
        if let Some(typing) = response.typing {
            self.report_typing(typing);
        }
        if response.restarts_timer {
            self.restart_timer();
        }
        let Some(index) = response.matched else {
            return;
        };
        let event: &Event = event.as_ref();
        let pair = (index, event.clone());
        self.options.on_match.run(pair);
    }

    pub fn focus_out(&self, event: &FocusEvent) {
        let next = event.related_target();
        let next = next.and_then(|target| target.dyn_into::<Node>().ok());
        let trigger = self.options.trigger.get_untracked();
        let popup = self.options.popup.get_untracked();
        let in_trigger = holds(trigger.as_ref(), next.as_ref());
        let in_popup = holds(popup.as_ref(), next.as_ref());
        let stays = in_trigger || in_popup;
        if stays {
            return;
        }
        self.clear_timer();
        let _ = self
            .matching
            .try_update_value(|matching| matching.end_session());
        self.report_typing(false);
    }

    fn report_typing(&self, typing: bool) {
        let Some(on_typing) = self.options.on_typing else {
            return;
        };
        on_typing.run(typing);
    }

    fn restart_timer(&self) {
        self.clear_timer();
        let keys = *self;
        let delay = Duration::from_millis(self.options.reset_ms.into());
        let started = set_timeout_with_handle(move || keys.end_string(), delay);
        let handle = started.ok();
        let _ = self.timer.try_set_value(handle);
    }

    fn clear_timer(&self) {
        let handle = self.timer.try_update_value(Option::take);
        let Some(Some(handle)) = handle else {
            return;
        };
        handle.clear();
    }

    fn end_string(&self) {
        let _ = self.timer.try_set_value(None);
        let ended = self
            .matching
            .try_update_value(|matching| matching.end_session());
        if ended.is_none() {
            return;
        }
        self.report_typing(false);
    }
}

fn modifiers_of(event: &KeyboardEvent) -> Modifiers {
    Modifiers {
        shift: event.shift_key(),
        control: event.ctrl_key(),
        alt: event.alt_key(),
        meta: event.meta_key(),
    }
}

pub(crate) fn give_label(element: &Element, label: &str) {
    let key = GIVEN_LABEL.into();
    let value = label.into();
    let _ = js_sys::Reflect::set(element, &key, &value);
}

fn given_label(element: &Element) -> Option<String> {
    let key = GIVEN_LABEL.into();
    let held = js_sys::Reflect::get(element, &key).ok()?;
    held.as_string()
}

fn labels_of(elements: &[Element]) -> Vec<Option<String>> {
    let mut labels = Vec::with_capacity(elements.len());
    for element in elements {
        let given = given_label(element);
        let label = given.or_else(|| element.text_content());
        labels.push(label);
    }
    labels
}

fn typeahead_items<'a>(
    elements: &[Element],
    labels: &'a [Option<String>],
    reach: ItemReach,
) -> Vec<TypeaheadItem<'a>> {
    let mut items = Vec::with_capacity(elements.len());
    for (element, label) in elements.iter().zip(labels) {
        let available = is_available(element, reach);
        let item = TypeaheadItem {
            label: label.as_deref(),
            available,
        };
        items.push(item);
    }
    items
}

fn is_available(element: &Element, reach: ItemReach) -> bool {
    let reads_attributes = reach == ItemReach::Enabled;
    if reads_attributes {
        return !is_element_disabled(element);
    }
    let is_shown = is_element_visible(element);
    let is_disabled = element.matches(NATIVELY_DISABLED).unwrap_or_default();
    is_shown && !is_disabled
}

fn is_element_disabled(element: &Element) -> bool {
    let has_disabled = element.has_attribute(DISABLED);
    let aria_disabled = element.get_attribute(ARIA_DISABLED);
    let is_aria_disabled = aria_disabled.as_deref() == Some(TRUE);
    has_disabled || is_aria_disabled
}

fn holds(container: Option<&Element>, node: Option<&Node>) -> bool {
    let Some(container) = container else {
        return false;
    };
    let Some(node) = node else {
        return false;
    };
    container.contains(Some(node))
}
