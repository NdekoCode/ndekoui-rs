//! Base UI's list navigation for Leptos, as `useListNavigation` drives a
//! menu or a select: the arrow keys, Home and End move the highlight
//! through the open list, the trigger's keys open it, the pointer
//! highlights the item under it, and the focus follows the highlight. The
//! decisions are `ndekoui_core::list_navigation`'s; this part reads the page
//! for them and applies their answers.
//!
//! ```ignore
//! let navigation = use_list_navigation(ListNavigationOptions { open, popup, items, .. });
//! view! {
//!     <button on:keydown=move |event| navigation.trigger_key_down(&event)>"Open"</button>
//!     <div on:keydown=move |event| navigation.popup_key_down(&event)>
//!         <div on:focus=move |_| navigation.item_focus(&item)>"Rename"</div>
//!     </div>
//! }
//! ```

use std::cell::Cell;

use js_sys::{Function, Reflect};
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::list_navigation::{
    FocusPlan, ListClose, ListFacts, ListKey, ListNavigator, ListOptions, ListResponse, ListState,
    OpeningHighlight, PointerLeave,
};
use web_sys::{
    Element, Event, FocusOptions, HtmlElement, KeyboardEvent, MouseEvent, PointerEvent,
    ScrollIntoViewOptions, ScrollLogicalPosition,
};

const COMPOSING_KEY_CODE: u32 = 229;
const NATIVELY_DISABLED: &str = ":disabled";
const DISABLED: &str = "disabled";
const ARIA_DISABLED: &str = "aria-disabled";
const TRUE: &str = "true";
const TOUCH: &str = "touch";
const MOUSE: &str = "mouse";
const POINTER_DOWN: &str = "pointerdown";
const POINTER_TYPE: &str = "pointerType";
const WIDTH: &str = "width";
const HEIGHT: &str = "height";
const CHECK_VISIBILITY: &str = "checkVisibility";
const VISIBILITY: &str = "visibility";
const DISPLAY: &str = "display";
const HIDDEN_VISIBILITIES: [&str; 2] = ["hidden", "collapse"];
const HIDDEN_DISPLAYS: [&str; 2] = ["none", "contents"];
const TYPEABLE_SELECTOR: &str = "input:not([type='hidden']):not([disabled]),[contenteditable]:not([contenteditable='false']),textarea:not([disabled])";
/// The tries a list that opens empty gets before it gives up highlighting
/// its first item: one after a microtask, one after a frame.
const POPULATE_TRIES: u32 = 2;

thread_local! {
    /// Counts the focus moves queued for the next frame: a later move, from
    /// any list, drops the earlier one, as Floating UI's `enqueueFocus`.
    static FOCUS_QUEUE: Cell<u64> = const { Cell::new(0) };
}

/// What a list's navigation follows and how it reports.
#[derive(Clone, Copy)]
pub struct ListNavigationOptions {
    /// Whether the list is open.
    pub open: Signal<bool>,
    /// The popup's element that takes the focus, which is in the page while
    /// the popup is.
    pub popup: Signal<Option<Element>, LocalStorage>,
    /// The trigger the list opens from.
    pub trigger: Signal<Option<Element>, LocalStorage>,
    /// The items, in page order.
    pub items: Signal<Vec<Element>, LocalStorage>,
    /// The highlighted item the list shows.
    pub active: Signal<Option<usize>>,
    /// The selected item, as a select has one.
    pub selected: Signal<Option<usize>>,
    /// The list's settings.
    pub settings: Signal<ListOptions>,
    /// Whether the pointer highlights the item under it, Base UI's
    /// `focusItemOnHover`.
    pub highlights_on_hover: Signal<bool>,
    /// Whether the pointer leaving the items clears the highlight, Base
    /// UI's `resetOnPointerLeave`.
    pub resets_on_pointer_leave: Signal<bool>,
    /// Whether the navigation is off.
    pub disabled: Signal<bool>,
    /// Takes the new highlight, with the event that moved it.
    pub on_navigate: Callback<(Option<usize>, Option<Event>)>,
    /// Opens the list, from a key of its trigger.
    pub on_open: Callback<Event>,
    /// Closes the list from its keys. The focus then goes to
    /// `return_focus`.
    pub on_close: Callback<(ListClose, Event)>,
    /// The element the focus goes back to as the keys close the list: its
    /// trigger.
    pub return_focus: Signal<Option<Element>, LocalStorage>,
}

/// What the navigation reads at each change, to tell which of Base UI's
/// effects run.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Watched {
    enabled: bool,
    open: bool,
    mounted: bool,
    selected: Option<usize>,
    active: Option<usize>,
    opening: OpeningHighlight,
}

/// What the navigation keeps between changes.
#[derive(Clone, Copy, Debug, Default)]
struct Memory {
    was_open: bool,
    was_mounted: bool,
    last: Option<Watched>,
}

/// The navigation of one list: hand it the events of the trigger, the
/// popup and the items.
#[derive(Clone, Copy)]
pub struct ListNavigation {
    options: ListNavigationOptions,
    navigator: StoredValue<ListNavigator>,
    memory: StoredValue<Memory>,
    /// Counts the frames that finish a focus move, so a later move drops
    /// the earlier one.
    frame: StoredValue<u64>,
}

/// Follows the list that `options` describe: the highlight goes to the
/// first item as a key opens it, and the focus follows the highlight.
pub fn use_list_navigation(options: ListNavigationOptions) -> ListNavigation {
    let settings = options.settings.get_untracked();
    let selected = options.selected.get_untracked();
    let navigator = ListNavigator::new(&settings, selected);
    let navigation = ListNavigation {
        options,
        navigator: StoredValue::new(navigator),
        memory: StoredValue::new(Memory::default()),
        frame: StoredValue::new(0),
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| navigation.follow());
    navigation
}

impl ListNavigation {
    /// Takes a `keydown` on the trigger.
    pub fn trigger_key_down(&self, event: &KeyboardEvent) {
        if self.is_off() {
            return;
        }
        let trigger = self.options.trigger.get_untracked();
        let flags = key_flags(&self.items());
        let key = event.key();
        let press = list_key(event, &key);
        let focus_off_items = self.focus_rests_off_items(trigger.as_ref());
        let typeable_target = trigger.as_ref().is_some_and(is_typeable);
        let state = ListState {
            on_popup: false,
            focus_off_items,
            from_outside_popup: false,
            typeable_target,
            ..self.state(&flags)
        };
        let settings = self.options.settings.get_untracked();
        let response = self
            .navigator
            .try_update_value(|navigator| navigator.trigger_key_down(&settings, press, state));
        self.apply(response, event.as_ref());
    }

    /// Takes the focus of the trigger itself: an open list clears its
    /// highlight.
    pub fn trigger_focus(&self, event: &Event) {
        if self.is_off() {
            return;
        }
        let settings = self.options.settings.get_untracked();
        let open = self.options.open.get_untracked();
        let cleared = self
            .navigator
            .try_update_value(|navigator| navigator.trigger_focus(&settings, open));
        let Some(Some(highlight)) = cleared else {
            return;
        };
        self.navigate(highlight, Some(event));
    }

    /// Takes a `pointerdown` or a `pointerenter` on the trigger: a screen
    /// reader's virtual pointer highlights an item as the list opens.
    pub fn trigger_pointer(&self, event: &PointerEvent) {
        if self.is_off() {
            return;
        }
        let settings = self.options.settings.get_untracked();
        let is_virtual = is_virtual_pointer(event);
        let _ = self
            .navigator
            .try_update_value(|navigator| navigator.trigger_pointer(&settings, is_virtual));
    }

    /// Takes a `mousedown` or a `click` on the trigger: a screen reader's
    /// virtual click highlights an item as the list opens.
    pub fn trigger_click(&self, event: &MouseEvent) {
        if self.is_off() {
            return;
        }
        let settings = self.options.settings.get_untracked();
        let is_virtual = is_virtual_click(event);
        let _ = self
            .navigator
            .try_update_value(|navigator| navigator.trigger_click(&settings, is_virtual));
    }

    /// Takes a `keydown` on the popup, the items' included.
    pub fn popup_key_down(&self, event: &KeyboardEvent) {
        if self.is_off() {
            return;
        }
        let popup = self.options.popup.get_untracked();
        let flags = key_flags(&self.items());
        let key = event.key();
        let press = list_key(event, &key);
        let focus_off_items = self.focus_rests_off_items(popup.as_ref());
        let from_outside_popup = !holds_target(popup.as_ref(), event.as_ref());
        let state = ListState {
            on_popup: true,
            focus_off_items,
            from_outside_popup,
            typeable_target: false,
            ..self.state(&flags)
        };
        let settings = self.options.settings.get_untracked();
        let response = self
            .navigator
            .try_update_value(|navigator| navigator.list_key_down(&settings, press, state));
        self.apply(response, event.as_ref());
    }

    /// Takes a `pointermove` on the popup: the pointer moved last.
    pub fn popup_pointer_move(&self, event: &PointerEvent) {
        if self.is_off() {
            return;
        }
        let is_stationary = is_stationary_webkit_pointer(event);
        if is_stationary {
            return;
        }
        let _ = self
            .navigator
            .try_update_value(|navigator| navigator.popup_pointer_move());
    }

    /// Takes the focus of an item: it takes the highlight.
    pub fn item_focus(&self, item: &Element, event: &Event) {
        if self.is_off() {
            return;
        }
        let Some(index) = self.index_of(item) else {
            return;
        };
        let flags = key_flags(&self.items());
        let state = self.state(&flags);
        let taken = self
            .navigator
            .try_update_value(|navigator| navigator.item_focus(index, state));
        let Some(Some(highlight)) = taken else {
            return;
        };
        self.navigate(highlight, Some(event));
    }

    /// Takes a click on an item: Safari does not focus it, so the item
    /// takes the focus here, unless the focus is virtual.
    pub fn item_click(&self, item: &Element) {
        if self.is_off() {
            return;
        }
        let settings = self.options.settings.get_untracked();
        if settings.virtual_focus {
            return;
        }
        let Some(element) = item.dyn_ref::<HtmlElement>() else {
            return;
        };
        focus_without_scroll(element);
    }

    /// Takes a `mousemove` on an item: it takes the highlight when the
    /// pointer highlights items.
    pub fn item_mouse_move(&self, item: &Element, event: &MouseEvent) {
        if self.is_off() {
            return;
        }
        let is_stationary = is_stationary_webkit_pointer(event);
        if is_stationary {
            return;
        }
        let Some(index) = self.index_of(item) else {
            return;
        };
        let flags = key_flags(&self.items());
        let state = self.state(&flags);
        let highlights = self.options.highlights_on_hover.get_untracked();
        let taken = self
            .navigator
            .try_update_value(|navigator| navigator.item_mouse_move(index, state, highlights));
        let Some(Some(highlight)) = taken else {
            return;
        };
        self.navigate(highlight, Some(event.as_ref()));
    }

    /// Takes the pointer leaving an item: leaving the items for something
    /// else clears the highlight, and the popup takes the focus back.
    pub fn item_pointer_leave(&self, event: &PointerEvent) {
        if self.is_off() {
            return;
        }
        let related = event.related_target();
        let related = related.and_then(|target| target.dyn_into::<Element>().ok());
        let to_item = related
            .as_ref()
            .is_some_and(|element| self.index_of(element).is_some());
        let leave = PointerLeave {
            open: self.options.open.get_untracked(),
            touch: event.pointer_type() == TOUCH,
            to_item,
            highlights_on_hover: self.options.highlights_on_hover.get_untracked(),
            resets: self.options.resets_on_pointer_leave.get_untracked(),
        };
        let cleared = self
            .navigator
            .try_update_value(|navigator| navigator.item_pointer_leave(leave));
        let Some(true) = cleared else {
            return;
        };
        drop_queued_focus();
        self.navigate(None, Some(event.as_ref()));
        let settings = self.options.settings.get_untracked();
        if settings.virtual_focus {
            return;
        }
        let popup = self.options.popup.get_untracked();
        let Some(popup) = popup else {
            return;
        };
        let active = document().active_element();
        let holds_focus = popup.contains(active.as_ref().map(AsRef::as_ref));
        if !holds_focus {
            return;
        }
        let Some(popup) = popup.dyn_ref::<HtmlElement>() else {
            return;
        };
        focus_without_scroll(popup);
    }

    fn is_off(&self) -> bool {
        let disabled = self.options.disabled.try_get_untracked();
        disabled.unwrap_or(true)
    }

    fn items(&self) -> Vec<Element> {
        let items = self.options.items.try_get_untracked();
        items.unwrap_or_default()
    }

    fn index_of(&self, item: &Element) -> Option<usize> {
        let items = self.items();
        items.iter().position(|element| is_same(element, item))
    }

    fn state<'a>(&self, flags: &'a [bool]) -> ListState<'a> {
        ListState {
            open: self.options.open.get_untracked(),
            active: self.options.active.get_untracked(),
            selected: self.options.selected.get_untracked(),
            disabled: flags,
            ..ListState::default()
        }
    }

    /// Whether the focus rests inside `container` but on none of the items.
    fn focus_rests_off_items(&self, container: Option<&Element>) -> bool {
        let Some(container) = container else {
            return false;
        };
        let Some(active) = document().active_element() else {
            return false;
        };
        let inside = container.contains(Some(active.as_ref()));
        if !inside {
            return false;
        }
        let items = self.items();
        let on_item = items
            .iter()
            .any(|item| item.contains(Some(active.as_ref())));
        !on_item
    }

    fn navigate(&self, highlight: Option<usize>, event: Option<&Event>) {
        let event = event.cloned();
        self.options.on_navigate.run((highlight, event));
    }

    /// Does what a key's answer asks.
    fn apply(&self, response: Option<ListResponse>, event: &Event) {
        let Some(response) = response else {
            return;
        };
        if response.stops {
            event.prevent_default();
            event.stop_propagation();
        }
        if response.opens {
            self.options.on_open.run(event.clone());
        }
        if let Some(close) = response.closes {
            self.close(close, event);
        }
        if let Some(highlight) = response.highlight {
            self.navigate(highlight, Some(event));
        }
        if response.refocuses {
            self.focus_highlighted();
        }
        if response.focuses_popup {
            self.focus_popup();
        }
    }

    /// Closes the list from its keys, and gives the focus to its trigger.
    fn close(&self, close: ListClose, event: &Event) {
        let pair = (close, event.clone());
        self.options.on_close.run(pair);
        let target = self.options.return_focus.get_untracked();
        let target = target.and_then(|element| element.dyn_into::<HtmlElement>().ok());
        let Some(target) = target else {
            return;
        };
        let _ = target.focus();
    }

    fn focus_highlighted(&self) {
        let highlighted = self
            .navigator
            .try_with_value(|navigator| navigator.highlighted());
        let Some(Some(index)) = highlighted else {
            return;
        };
        let plan = FocusPlan {
            index,
            now: true,
            reveals: true,
        };
        self.focus_item(plan);
    }

    fn focus_popup(&self) {
        let popup = self.options.popup.get_untracked();
        let popup = popup.and_then(|element| element.dyn_into::<HtmlElement>().ok());
        let Some(popup) = popup else {
            return;
        };
        let _ = popup.focus();
    }

    /// Base UI's `focusItem`: focuses the item at the plan's index, now or
    /// in the next frame, then scrolls it into view when the plan asks.
    fn focus_item(&self, plan: FocusPlan) {
        let run = self.next_frame_run();
        let settings = self.options.settings.get_untracked();
        let real_focus = !settings.virtual_focus;
        let initial = self.item_at(plan.index);
        if real_focus {
            queue_item_focus(initial.as_ref(), plan.now);
        }
        let navigation = *self;
        let finish = move || {
            let current = navigation.frame.try_get_value();
            let is_current = current == Some(run);
            if !is_current {
                return;
            }
            let waited = navigation.item_at(plan.index).or(initial.clone());
            let Some(waited) = waited else {
                return;
            };
            let had_none = initial.is_none();
            let focuses_waited = had_none && real_focus;
            if focuses_waited {
                queue_focus(&waited, plan.now);
            }
            if plan.reveals {
                scroll_into_view(&waited);
            }
        };
        if plan.now {
            finish();
            return;
        }
        request_animation_frame(finish);
    }

    fn item_at(&self, index: usize) -> Option<Element> {
        let items = self.items();
        items.get(index).cloned()
    }

    /// Starts a new focus frame, dropping the one under way.
    fn next_frame_run(&self) -> u64 {
        let current = self.frame.try_get_value().unwrap_or_default();
        let next = current + 1;
        let _ = self.frame.try_set_value(next);
        next
    }

    /// Runs Base UI's effects for the changes since the last run: the
    /// opening settings, the selection as the list shows, and the
    /// highlight the focus follows.
    fn follow(self) {
        let watched = Watched {
            enabled: !self.options.disabled.get(),
            open: self.options.open.get(),
            mounted: self.options.popup.with(Option::is_some),
            selected: self.options.selected.get(),
            active: self.options.active.get(),
            opening: self
                .options
                .settings
                .with(|settings| settings.opening_highlight),
        };
        let memory = self.memory.get_value();
        let last = memory.last;
        if opening_changed(last, watched) {
            self.navigator.update_value(|navigator| {
                navigator.follow_open(watched.open, watched.opening);
            });
        }
        let follows_shown = shown_changed(last, watched);
        if follows_shown && watched.enabled {
            self.follow_shown(watched, memory);
        }
        let follows_highlight = highlight_changed(last, watched);
        if follows_highlight && watched.enabled {
            self.follow_active(watched, memory);
        }
        self.memory.set_value(Memory {
            was_open: watched.open,
            was_mounted: watched.mounted,
            last: Some(watched),
        });
    }

    /// The list shows on the selected item, or clears its highlight once
    /// it closes.
    fn follow_shown(self, watched: Watched, memory: Memory) {
        let is_shown = watched.open && watched.mounted;
        if is_shown {
            let shown = self
                .navigator
                .try_update_value(|navigator| navigator.list_shown(watched.selected));
            let Some(Some(highlight)) = shown else {
                return;
            };
            self.navigate(highlight, None);
            return;
        }
        if !memory.was_mounted {
            return;
        }
        self.navigator
            .update_value(|navigator| navigator.list_hidden());
        self.navigate(None, None);
    }

    /// The focus follows the highlight, and a list that opens with nothing
    /// highlighted highlights its first or last item.
    fn follow_active(self, watched: Watched, memory: Memory) {
        let length = self.items().len();
        let facts = ListFacts {
            open: watched.open,
            mounted: watched.mounted,
            was_open: memory.was_open,
            was_mounted: memory.was_mounted,
            active: watched.active,
            selected: watched.selected,
            length,
        };
        let follow = self
            .navigator
            .try_update_value(|navigator| navigator.follow_highlight(facts));
        let Some(follow) = follow else {
            return;
        };
        if follow.cancels_focus {
            let _ = self.next_frame_run();
        }
        if follow.awaits_items {
            self.await_items(0);
        }
        if let Some(plan) = follow.focuses {
            self.focus_item(plan);
        }
    }

    /// Highlights the first or last item once the list holds items it can
    /// reach, waiting a microtask, then a frame, for them: the items show
    /// only once the popup does. A list whose selected item arrived with
    /// them highlights that item instead, as the list shows it, the way
    /// Base UI skips the opening highlight when an item is selected.
    fn await_items(self, tries: u32) {
        let items = self.items();
        let flags = opening_flags(&items);
        let reaches_none = flags.iter().all(|skipped| *skipped);
        if reaches_none {
            let gives_up = tries >= POPULATE_TRIES;
            if gives_up {
                return;
            }
            let next = tries + 1;
            let retry = move || self.await_items(next);
            let is_first = tries == 0;
            if is_first {
                queue_microtask(retry);
                return;
            }
            request_animation_frame(retry);
            return;
        }
        let selected = self.options.selected.try_get_untracked().flatten();
        let has_selection = selected.is_some();
        if has_selection {
            return;
        }
        let Some(settings) = self.options.settings.try_get_untracked() else {
            return;
        };
        let index = self
            .navigator
            .try_update_value(|navigator| navigator.opening_index(&settings, &flags));
        let Some(index) = index else {
            return;
        };
        self.navigate(index, None);
    }
}

/// Whether the open state or the opening setting changed, which Base UI's
/// first effect follows.
fn opening_changed(last: Option<Watched>, now: Watched) -> bool {
    let Some(last) = last else {
        return true;
    };
    let open_moved = last.open != now.open;
    let setting_moved = last.opening != now.opening;
    open_moved || setting_moved
}

/// Whether what the list shows changed, which the effect that follows the
/// selection reads.
fn shown_changed(last: Option<Watched>, now: Watched) -> bool {
    let Some(last) = last else {
        return true;
    };
    let toggled = last.enabled != now.enabled;
    let opened = last.open != now.open;
    let mounted = last.mounted != now.mounted;
    let selected = last.selected != now.selected;
    let lifecycle = toggled || opened || mounted;
    lifecycle || selected
}

/// Whether the highlight or what the list shows changed, which the effect
/// that moves the focus reads.
fn highlight_changed(last: Option<Watched>, now: Watched) -> bool {
    let Some(last) = last else {
        return true;
    };
    let toggled = last.enabled != now.enabled;
    let opened = last.open != now.open;
    let mounted = last.mounted != now.mounted;
    let moved = last.active != now.active;
    let lifecycle = toggled || opened || mounted;
    lifecycle || moved
}

fn list_key<'a>(event: &KeyboardEvent, key: &'a str) -> ListKey<'a> {
    let composing = event.key_code() == COMPOSING_KEY_CODE;
    ListKey {
        key,
        shift: event.shift_key(),
        composing,
    }
}

/// The items the keys skip: hidden or natively disabled ones. Items with
/// `aria-disabled` stay in reach, as Base UI's menus and selects keep them.
fn key_flags(items: &[Element]) -> Vec<bool> {
    let mut flags = Vec::with_capacity(items.len());
    for item in items {
        let skipped = is_unreachable(item);
        flags.push(skipped);
    }
    flags
}

/// The items a list that opens skips for its first highlight: the hidden
/// and disabled ones, `aria-disabled` included.
fn opening_flags(items: &[Element]) -> Vec<bool> {
    let mut flags = Vec::with_capacity(items.len());
    for item in items {
        let unreachable = is_unreachable(item);
        let is_disabled = item.has_attribute(DISABLED);
        let aria_disabled = item.get_attribute(ARIA_DISABLED);
        let is_aria_disabled = aria_disabled.as_deref() == Some(TRUE);
        let marked = is_disabled || is_aria_disabled;
        let skipped = unreachable || marked;
        flags.push(skipped);
    }
    flags
}

fn is_unreachable(item: &Element) -> bool {
    let is_visible = is_element_visible(item);
    if !is_visible {
        return true;
    }
    let matches = item.matches(NATIVELY_DISABLED);
    matches.unwrap_or_default()
}

/// Whether `element` shows, as Floating UI's `isElementVisible` reads it.
pub(crate) fn is_element_visible(element: &Element) -> bool {
    let is_connected = element.is_connected();
    if !is_connected {
        return false;
    }
    let style = window().get_computed_style(element).ok().flatten();
    let Some(style) = style else {
        return false;
    };
    let visibility = style.get_property_value(VISIBILITY).unwrap_or_default();
    let is_hidden = HIDDEN_VISIBILITIES.contains(&visibility.as_str());
    if is_hidden {
        return false;
    }
    let key = JsValue::from_str(CHECK_VISIBILITY);
    let check = Reflect::get(element, &key).ok();
    let check = check.and_then(|value| value.dyn_into::<Function>().ok());
    if let Some(check) = check {
        let shown = check.call0(element).ok();
        return shown.is_some_and(|value| value.is_truthy());
    }
    let display = style.get_property_value(DISPLAY).unwrap_or_default();
    let hides = HIDDEN_DISPLAYS.contains(&display.as_str());
    !hides
}

/// Whether `element` is an input the user types in, as Floating UI's
/// `isTypeableElement` reads it.
pub(crate) fn is_typeable(element: &Element) -> bool {
    let matches = element.matches(TYPEABLE_SELECTOR);
    matches.unwrap_or_default()
}

fn holds_target(container: Option<&Element>, event: &Event) -> bool {
    let Some(container) = container else {
        return false;
    };
    let target = event.target();
    let target = target.and_then(|target| target.dyn_into::<web_sys::Node>().ok());
    let Some(target) = target else {
        return false;
    };
    container.contains(Some(&target))
}

fn is_same(first: &Element, second: &Element) -> bool {
    let first: &web_sys::Node = first.as_ref();
    first.is_same_node(Some(second.as_ref()))
}

/// The `pointerType` of an event, none when the event has none, as a
/// `mousedown` has none.
pub(crate) fn pointer_type_value(event: &Event) -> Option<String> {
    let key = JsValue::from_str(POINTER_TYPE);
    let found = Reflect::get(event, &key).ok();
    found.and_then(|value| value.as_string())
}

/// Whether a click came from a key or a screen reader, as Floating UI's
/// `isVirtualClick` reads it outside Android.
pub(crate) fn is_virtual_click(event: &MouseEvent) -> bool {
    let pointer_type = pointer_type_value(event.as_ref());
    let has_empty_type = pointer_type.as_deref() == Some("");
    let is_trusted = event.is_trusted();
    let is_trusted_typeless = has_empty_type && is_trusted;
    if is_trusted_typeless {
        return true;
    }
    let has_no_count = event.detail() == 0;
    let has_no_type = pointer_type.is_none_or(|kind| kind.is_empty());
    has_no_count && has_no_type
}

/// Whether a pointer event comes from a screen reader, as Floating UI's
/// `isVirtualPointerEvent` reads it outside Android.
pub(crate) fn is_virtual_pointer(event: &PointerEvent) -> bool {
    let width = number_of(event.as_ref(), WIDTH);
    let height = number_of(event.as_ref(), HEIGHT);
    let has_no_size = width == 0.0 && height == 0.0;
    if has_no_size {
        return true;
    }
    let pointer_type = event.pointer_type();
    let has_no_pressure = event.pressure() == 0.0;
    let has_no_count = event.detail() == 0;
    let is_unpressed = has_no_pressure && has_no_count;
    let is_down = event.type_() == POINTER_DOWN;
    let is_dot = width == 1.0 && height == 1.0;
    let is_mouse = pointer_type == MOUSE;
    let has_no_button = event.buttons() == 0;
    let is_mouse_dot = is_dot && is_mouse && has_no_button;
    let is_screen_reader_mouse = is_down && is_mouse_dot && is_unpressed;
    if is_screen_reader_mouse {
        return true;
    }
    let is_fraction = width < 1.0 && height < 1.0;
    let is_touch = pointer_type == TOUCH;
    is_fraction && is_touch && is_unpressed
}

/// A number property of an event as JavaScript reads it, fractions kept.
fn number_of(event: &Event, name: &str) -> f64 {
    let key = JsValue::from_str(name);
    let found = Reflect::get(event, &key).ok();
    let number = found.and_then(|value| value.as_f64());
    number.unwrap_or_default()
}

/// Whether WebKit sent a move without movement, as it does when the list
/// scrolls under a still pointer.
fn is_stationary_webkit_pointer(event: &MouseEvent) -> bool {
    let is_still = event.movement_x() == 0 && event.movement_y() == 0;
    is_still && is_webkit()
}

fn is_webkit() -> bool {
    let supports = web_sys::css::supports_with_value("-webkit-backdrop-filter", "none");
    supports.unwrap_or_default()
}

/// Focuses `element` now, or in the next frame unless a later move came,
/// without scrolling, as Floating UI's `enqueueFocus`.
fn queue_focus(element: &Element, now: bool) {
    let Some(element) = element.dyn_ref::<HtmlElement>() else {
        return;
    };
    let run = FOCUS_QUEUE.with(|queue| {
        let next = queue.get() + 1;
        queue.set(next);
        next
    });
    if now {
        focus_without_scroll(element);
        return;
    }
    let element = element.clone();
    request_animation_frame(move || {
        let current = FOCUS_QUEUE.with(Cell::get);
        let is_current = current == run;
        if !is_current {
            return;
        }
        focus_without_scroll(&element);
    });
}

/// Queues the focus of `item`, when there is one.
fn queue_item_focus(item: Option<&Element>, now: bool) {
    let Some(item) = item else {
        return;
    };
    queue_focus(item, now);
}

/// Drops a focus move queued for the next frame.
fn drop_queued_focus() {
    FOCUS_QUEUE.with(|queue| {
        let next = queue.get() + 1;
        queue.set(next);
    });
}

fn focus_without_scroll(element: &HtmlElement) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = element.focus_with_options(&options);
}

fn scroll_into_view(element: &Element) {
    let options = ScrollIntoViewOptions::new();
    options.set_block(ScrollLogicalPosition::Nearest);
    options.set_inline(ScrollLogicalPosition::Nearest);
    element.scroll_into_view_with_scroll_into_view_options(&options);
}
