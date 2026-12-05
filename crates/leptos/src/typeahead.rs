//! Base UI's typeahead for Leptos, as `useTypeahead` drives a menu or a
//! select: the characters typed in a row highlight the next item whose
//! text starts with them. The matching is `ndekoui_core::typeahead`'s; this
//! part reads the items' text from the page, runs the timer that ends a
//! string, and reports the matches.
//!
//! ```ignore
//! let typeahead = use_typeahead(TypeaheadOptions { open, items, on_match, .. });
//! view! {
//!     <div
//!         on:keydown=move |event| typeahead.key_down(&event)
//!         on:focusout=move |event| typeahead.focus_out(&event)
//!     >"…"</div>
//! }
//! ```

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
/// The property an item's element keeps its given label in, out of its
/// markup: Base UI's composite list reads `label` before the text.
const GIVEN_LABEL: &str = "ndekouiLabel";

/// Which items the typing can reach.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemReach {
    /// The items shown and not natively disabled, as a menu's.
    #[default]
    Shown,
    /// The items without `disabled` or `aria-disabled="true"`, shown or
    /// not, as Base UI's Select reads them with `isElementDisabled`: its
    /// closed trigger types through the hidden items.
    Enabled,
}

/// What a list's typeahead follows and how it reports.
#[derive(Clone, Copy)]
pub struct TypeaheadOptions {
    /// Whether the list is open.
    pub open: Signal<bool>,
    /// The items, in page order: their text is what the typing matches.
    pub items: Signal<Vec<Element>, LocalStorage>,
    /// The highlighted item the list shows.
    pub active: Signal<Option<usize>>,
    /// The selected item, as a select has one.
    pub selected: Signal<Option<usize>>,
    /// How long a pause ends a string, in milliseconds.
    pub reset_ms: u32,
    /// Whether the typeahead is off.
    pub disabled: Signal<bool>,
    /// The trigger: the string goes on while the focus moves between it
    /// and the popup.
    pub trigger: Signal<Option<Element>, LocalStorage>,
    /// The popup's outer element.
    pub popup: Signal<Option<Element>, LocalStorage>,
    /// Takes the item the string reaches, with the key that reached it.
    pub on_match: Callback<(usize, Event)>,
    /// Learns whether the user is typing, so Space types rather than
    /// presses an item.
    pub on_typing: Option<Callback<bool>>,
    /// Which items the typing can reach.
    pub reach: ItemReach,
}

/// The typeahead of one list: hand it the key presses and the focus
/// leaving the trigger or the popup.
#[derive(Clone, Copy)]
pub struct TypeaheadKeys {
    options: TypeaheadOptions,
    matching: StoredValue<Typeahead>,
    timer: StoredValue<Option<TimeoutHandle>>,
}

/// Follows the list that `options` describe: a string ends once the list
/// opens, or closes on no selection.
pub fn use_typeahead(options: TypeaheadOptions) -> TypeaheadKeys {
    let selected = options.selected.get_untracked();
    let active = options.active.get_untracked();
    let matching = Typeahead::new(selected, active);
    let keys = TypeaheadKeys {
        options,
        matching: StoredValue::new(matching),
        timer: StoredValue::new(None),
    };
    // Effects run after mount, and never on the server.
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
    /// Takes a `keydown` on the trigger or the popup.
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

    /// Takes a `focusout` of the trigger or the popup: the string ends once
    /// the focus leaves both.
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

    /// The pause is over: the next character starts a new string.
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

/// Gives an item the label typing matches instead of its text, as Base
/// UI's `label` prop of an item does. Nothing reaches the markup.
pub(crate) fn give_label(element: &Element, label: &str) {
    let key = GIVEN_LABEL.into();
    let value = label.into();
    let _ = js_sys::Reflect::set(element, &key, &value);
}

/// The label an item was given, if any.
fn given_label(element: &Element) -> Option<String> {
    let key = GIVEN_LABEL.into();
    let held = js_sys::Reflect::get(element, &key).ok()?;
    held.as_string()
}

/// The label of each item, as Base UI's composite list reads its labels:
/// the given label, else the item's text.
fn labels_of(elements: &[Element]) -> Vec<Option<String>> {
    let mut labels = Vec::with_capacity(elements.len());
    for element in elements {
        let given = given_label(element);
        let label = given.or_else(|| element.text_content());
        labels.push(label);
    }
    labels
}

/// The items as the matching reads them: an item typing reaches is shown
/// and not natively disabled.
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

/// Base UI's `isElementDisabled`: a `disabled` attribute or
/// `aria-disabled="true"`.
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
