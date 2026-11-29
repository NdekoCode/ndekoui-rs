//! Base UI's list navigation for Dioxus, as `useListNavigation` drives a
//! menu or a select: the arrow keys, Home and End move the highlight
//! through the open list, the trigger's keys open it, the pointer
//! highlights the item under it, and the focus follows the highlight. The
//! decisions are `ndekoui_core::list_navigation`'s; this part hands them
//! the events and applies their answers.
//!
//! ```ignore
//! let navigation = use_list_navigation(ListNavigationOptions {
//!     open: is_open,
//!     mounted: popup_in_page,
//!     popup_id: Some(popup_id.clone()),
//!     trigger_id: trigger_id.clone(),
//!     item_attribute: "data-ndekoui-menu-item",
//!     items,
//!     ..ListNavigationOptions::new(on_navigate, on_open, on_close)
//! });
//! rsx! {
//!     button { onkeydown: move |event| navigation.trigger_key_down(&event), "Open" }
//!     div {
//!         onkeydown: move |event| { navigation.popup_key_down(&event, false); },
//!         div { onfocus: move |_| navigation.item_focus(0), "Rename" }
//!     }
//! }
//! ```
//!
//! The items carry their marks in `item_attribute`, which a script finds
//! them by to focus them, since Dioxus desktop and mobile run Rust outside
//! the webview. The caller hands over the items in page order, each time
//! its component renders.

use dioxus::prelude::*;
use ndekoui_core::list_navigation::{
    FocusPlan, ListClose, ListFacts, ListKey, ListNavigator, ListOptions, ListResponse, ListState,
    OpeningHighlight, PointerLeave,
};

use crate::time::wait_ms;

const TOUCH: &str = "touch";

/// Focuses the element a selector finds, now or in the next frame unless a
/// later move came, without scrolling, then scrolls it into view when
/// asked, as Floating UI's `enqueueFocus` and Base UI's `focusItem`.
const FOCUS_ELEMENT: &str = r#"
const [selector, now, reveals] = await dioxus.recv();
const token = (window.__ndekouiFocusQueue ?? 0) + 1;
window.__ndekouiFocusQueue = token;
const run = () => {
  if (window.__ndekouiFocusQueue !== token) {
    return;
  }
  const element = document.querySelector(selector);
  if (!element) {
    return;
  }
  element.focus({ preventScroll: true });
  if (reveals) {
    element.scrollIntoView({ block: "nearest", inline: "nearest" });
  }
};
if (now) {
  run();
} else {
  requestAnimationFrame(run);
}
"#;

/// Scrolls the element a selector finds into view, now or in the next
/// frame unless a later reveal came: under virtual focus Base UI's
/// `focusItem` moves no focus but still reveals the highlighted item.
const REVEAL_ELEMENT: &str = r#"
const [selector, now] = await dioxus.recv();
const token = (window.__ndekouiRevealQueue ?? 0) + 1;
window.__ndekouiRevealQueue = token;
const run = () => {
  if (window.__ndekouiRevealQueue !== token) {
    return;
  }
  const element = document.querySelector(selector);
  element?.scrollIntoView({ block: "nearest", inline: "nearest" });
};
if (now) {
  run();
} else {
  requestAnimationFrame(run);
}
"#;

/// Drops a focus move queued for the next frame.
const DROP_QUEUED_FOCUS: &str = r#"
window.__ndekouiFocusQueue = (window.__ndekouiFocusQueue ?? 0) + 1;
"#;

/// Focuses the element of an id.
const FOCUS_ID: &str = r#"
const id = await dioxus.recv();
const element = document.getElementById(id);
if (element) {
  element.focus();
}
"#;

/// Gives the focus back to the popup of an id when one of its elements
/// holds it.
const FOCUS_POPUP_HOLDING_FOCUS: &str = r#"
const id = await dioxus.recv();
const popup = document.getElementById(id);
if (popup && popup.contains(document.activeElement)) {
  popup.focus({ preventScroll: true });
}
"#;

/// One item of the list, as the page shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListItem {
    /// The value of the item's `item_attribute`, which the scripts find it
    /// by.
    pub mark: String,
    /// Whether the item is hidden: the keys skip it.
    pub hidden: bool,
    /// Whether the item is disabled: a list that opens skips it for its
    /// first highlight, while the keys still reach it.
    pub disabled: bool,
}

/// What a list's navigation follows and how it reports, each time its
/// component renders.
#[derive(Clone, PartialEq)]
pub struct ListNavigationOptions {
    /// Whether the list is open.
    pub open: bool,
    /// Whether the popup is in the page.
    pub mounted: bool,
    /// The id of the popup's element that takes the focus.
    pub popup_id: Option<String>,
    /// The id of the trigger, which takes the focus back as the keys close
    /// the list.
    pub trigger_id: Option<String>,
    /// The attribute that holds each item's mark.
    pub item_attribute: &'static str,
    /// The items, in page order.
    pub items: Vec<ListItem>,
    /// The highlighted item the list shows.
    pub active: Option<usize>,
    /// The selected item, as a select has one.
    pub selected: Option<usize>,
    /// The list's settings.
    pub settings: ListOptions,
    /// Whether the pointer highlights the item under it, Base UI's
    /// `focusItemOnHover`.
    pub highlights_on_hover: bool,
    /// Whether the pointer leaving the items clears the highlight, Base
    /// UI's `resetOnPointerLeave`.
    pub resets_on_pointer_leave: bool,
    /// Whether the navigation is off.
    pub disabled: bool,
    /// Takes the new highlight.
    pub on_navigate: Callback<Option<usize>>,
    /// Opens the list, from a key of its trigger.
    pub on_open: Callback<()>,
    /// Closes the list from its keys. The focus then goes to the trigger.
    pub on_close: Callback<ListClose>,
}

impl ListNavigationOptions {
    /// A closed list with Base UI's defaults, which reports through the
    /// three callbacks.
    pub fn new(
        on_navigate: Callback<Option<usize>>,
        on_open: Callback<()>,
        on_close: Callback<ListClose>,
    ) -> Self {
        Self {
            open: false,
            mounted: false,
            popup_id: None,
            trigger_id: None,
            item_attribute: "data-ndekoui-list-item",
            items: Vec::new(),
            active: None,
            selected: None,
            settings: ListOptions::default(),
            highlights_on_hover: true,
            resets_on_pointer_leave: true,
            disabled: false,
            on_navigate,
            on_open,
            on_close,
        }
    }
}

/// What the navigation reads at each render, to tell which of Base UI's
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
    options: CopyValue<ListNavigationOptions>,
    navigator: CopyValue<ListNavigator>,
    memory: CopyValue<Memory>,
    /// Whether an item holds the focus.
    item_focused: CopyValue<bool>,
    /// Whether a list that opened waits for its items to highlight one.
    awaits_items: CopyValue<bool>,
    /// Counts the pointer entering items, so leaving one for another keeps
    /// the highlight.
    item_entries: CopyValue<u64>,
}

/// Follows the list that `options` describe: the highlight goes to the
/// first item as a key opens it, and the focus follows the highlight.
pub fn use_list_navigation(options: ListNavigationOptions) -> ListNavigation {
    let initial = options.clone();
    let navigation = use_hook(move || {
        let navigator = ListNavigator::new(&initial.settings, initial.selected);
        ListNavigation {
            options: CopyValue::new(initial),
            navigator: CopyValue::new(navigator),
            memory: CopyValue::new(Memory::default()),
            item_focused: CopyValue::new(false),
            awaits_items: CopyValue::new(false),
            item_entries: CopyValue::new(0),
        }
    });
    let watched = Watched {
        enabled: !options.disabled,
        open: options.open,
        mounted: options.mounted,
        selected: options.selected,
        active: options.active,
        opening: options.settings.opening_highlight,
    };
    let length = reachable_count(&options.items);
    let mut stored = navigation.options;
    stored.set(options);
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&watched,), move |(watched,)| navigation.follow(watched));
    use_effect(follow);
    let populate = use_reactive((&length,), move |(length,)| {
        navigation.items_changed(length)
    });
    use_effect(populate);
    navigation
}

impl ListNavigation {
    /// Takes a `keydown` on the trigger.
    pub fn trigger_key_down(&self, event: &KeyboardEvent) {
        if self.is_off() {
            return;
        }
        let flags = self.key_flags();
        let key = event.key().to_string();
        let press = list_key(event, &key);
        let state = ListState {
            on_popup: false,
            focus_off_items: !self.item_focused.cloned(),
            from_outside_popup: false,
            typeable_target: false,
            ..self.state(&flags)
        };
        let settings = self.settings();
        let mut navigator = self.navigator;
        let response = navigator.write().trigger_key_down(&settings, press, state);
        self.apply(response, event);
    }

    /// Takes the focus of the trigger itself: an open list clears its
    /// highlight.
    pub fn trigger_focus(&self) {
        if self.is_off() {
            return;
        }
        let settings = self.settings();
        let open = self.options.read().open;
        let mut navigator = self.navigator;
        let cleared = navigator.write().trigger_focus(&settings, open);
        let Some(highlight) = cleared else {
            return;
        };
        self.navigate(highlight);
    }

    /// Takes a `pointerdown` or a `pointerenter` on the trigger: a screen
    /// reader's virtual pointer highlights an item as the list opens.
    pub fn trigger_pointer(&self, is_virtual: bool) {
        if self.is_off() {
            return;
        }
        let settings = self.settings();
        let mut navigator = self.navigator;
        navigator.write().trigger_pointer(&settings, is_virtual);
    }

    /// Takes a `mousedown` or a `click` on the trigger: a screen reader's
    /// virtual click highlights an item as the list opens.
    pub fn trigger_click(&self, is_virtual: bool) {
        if self.is_off() {
            return;
        }
        let settings = self.settings();
        let mut navigator = self.navigator;
        navigator.write().trigger_click(&settings, is_virtual);
    }

    /// Takes a `keydown` on the popup, the items' included, and answers
    /// whether it stopped the key there. `from_outside_popup` is true for a
    /// key that bubbled from a popup drawn inside this one's, as a
    /// submenu's.
    pub fn popup_key_down(&self, event: &KeyboardEvent, from_outside_popup: bool) -> bool {
        if self.is_off() {
            return false;
        }
        let flags = self.key_flags();
        let key = event.key().to_string();
        let press = list_key(event, &key);
        let state = ListState {
            on_popup: true,
            focus_off_items: !self.item_focused.cloned(),
            from_outside_popup,
            typeable_target: false,
            ..self.state(&flags)
        };
        let settings = self.settings();
        let mut navigator = self.navigator;
        let response = navigator.write().list_key_down(&settings, press, state);
        let stops = response.stops;
        self.apply(response, event);
        stops
    }

    /// Takes a `pointermove` on the popup: the pointer moved last.
    pub fn popup_pointer_move(&self) {
        if self.is_off() {
            return;
        }
        let mut navigator = self.navigator;
        navigator.write().popup_pointer_move();
    }

    /// Takes the focus of the item at `index`: it takes the highlight.
    pub fn item_focus(&self, index: usize) {
        let mut item_focused = self.item_focused;
        item_focused.set(true);
        if self.is_off() {
            return;
        }
        let flags = self.key_flags();
        let state = self.state(&flags);
        let mut navigator = self.navigator;
        let taken = navigator.write().item_focus(index, state);
        let Some(highlight) = taken else {
            return;
        };
        self.navigate(highlight);
    }

    /// Takes the focus leaving an item.
    pub fn item_blur(&self) {
        let mut item_focused = self.item_focused;
        item_focused.set(false);
    }

    /// Takes a click on the item at `index`: Safari does not focus it, so
    /// the item takes the focus here, unless the focus is virtual.
    pub fn item_click(&self, index: usize) {
        if self.is_off() {
            return;
        }
        let settings = self.settings();
        if settings.virtual_focus {
            return;
        }
        let Some(selector) = self.selector_of(index) else {
            return;
        };
        focus_selector(selector, true, false);
    }

    /// Takes a `mousemove` on the item at `index`: it takes the highlight
    /// when the pointer highlights items.
    pub fn item_mouse_move(&self, index: usize) {
        if self.is_off() {
            return;
        }
        let flags = self.key_flags();
        let state = self.state(&flags);
        let highlights = self.options.read().highlights_on_hover;
        let mut navigator = self.navigator;
        let taken = navigator.write().item_mouse_move(index, state, highlights);
        let Some(highlight) = taken else {
            return;
        };
        self.navigate(highlight);
    }

    /// Takes the pointer entering an item.
    pub fn item_pointer_enter(&self) {
        let mut entries = self.item_entries;
        let count = entries.cloned();
        entries.set(count + 1);
    }

    /// Takes the pointer leaving an item: leaving the items for something
    /// else clears the highlight, and the popup takes the focus back. The
    /// pointer entering another item comes in the same dispatch, so the
    /// part reads it a moment later.
    pub fn item_pointer_leave(&self, pointer_type: String) {
        if self.is_off() {
            return;
        }
        let entries_before = self.item_entries.cloned();
        let navigation = *self;
        spawn(async move {
            wait_ms(0).await;
            let entries_after = navigation.item_entries.try_peek().map(|count| *count);
            let Ok(entries_after) = entries_after else {
                return;
            };
            let to_item = entries_after != entries_before;
            navigation.pointer_left(&pointer_type, to_item);
        });
    }

    fn pointer_left(&self, pointer_type: &str, to_item: bool) {
        let options = self.options.cloned();
        let leave = PointerLeave {
            open: options.open,
            touch: pointer_type == TOUCH,
            to_item,
            highlights_on_hover: options.highlights_on_hover,
            resets: options.resets_on_pointer_leave,
        };
        let mut navigator = self.navigator;
        let cleared = navigator.write().item_pointer_leave(leave);
        if !cleared {
            return;
        }
        let _ = document::eval(DROP_QUEUED_FOCUS);
        self.navigate(None);
        if options.settings.virtual_focus {
            return;
        }
        let Some(popup_id) = options.popup_id else {
            return;
        };
        let script = document::eval(FOCUS_POPUP_HOLDING_FOCUS);
        let _ = script.send(popup_id);
    }

    fn is_off(&self) -> bool {
        let options = self.options.try_read();
        let Ok(options) = options else {
            return true;
        };
        options.disabled
    }

    fn settings(&self) -> ListOptions {
        self.options.read().settings
    }

    /// The items the keys skip: the hidden ones. Disabled items stay in
    /// reach, as Base UI's menus and selects keep them.
    fn key_flags(&self) -> Vec<bool> {
        let options = self.options.read();
        let mut flags = Vec::with_capacity(options.items.len());
        for item in &options.items {
            flags.push(item.hidden);
        }
        flags
    }

    /// The items a list that opens skips for its first highlight: the
    /// hidden and the disabled ones.
    fn opening_flags(&self) -> Vec<bool> {
        let options = self.options.read();
        let mut flags = Vec::with_capacity(options.items.len());
        for item in &options.items {
            let skipped = item.hidden || item.disabled;
            flags.push(skipped);
        }
        flags
    }

    fn state<'a>(&self, flags: &'a [bool]) -> ListState<'a> {
        let options = self.options.read();
        ListState {
            open: options.open,
            active: options.active,
            selected: options.selected,
            disabled: flags,
            ..ListState::default()
        }
    }

    fn navigate(&self, highlight: Option<usize>) {
        let on_navigate = self.options.read().on_navigate;
        on_navigate.call(highlight);
    }

    /// Does what a key's answer asks.
    fn apply(&self, response: ListResponse, event: &KeyboardEvent) {
        if response.stops {
            event.prevent_default();
            event.stop_propagation();
        }
        if response.opens {
            let on_open = self.options.read().on_open;
            on_open.call(());
        }
        if let Some(close) = response.closes {
            self.close(close);
        }
        if let Some(highlight) = response.highlight {
            self.navigate(highlight);
        }
        if response.refocuses {
            self.focus_highlighted();
        }
        if response.focuses_popup {
            self.focus_popup();
        }
    }

    /// Closes the list from its keys, and gives the focus to its trigger.
    fn close(&self, close: ListClose) {
        let options = self.options.cloned();
        options.on_close.call(close);
        let Some(trigger_id) = options.trigger_id else {
            return;
        };
        focus_id(trigger_id);
    }

    fn focus_highlighted(&self) {
        let highlighted = self.navigator.read().highlighted();
        let Some(index) = highlighted else {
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
        let popup_id = self.options.read().popup_id.clone();
        let Some(popup_id) = popup_id else {
            return;
        };
        focus_id(popup_id);
    }

    /// Base UI's `focusItem`: focuses the item at the plan's index, now or
    /// in the next frame, then scrolls it into view when the plan asks.
    fn focus_item(&self, plan: FocusPlan) {
        let settings = self.settings();
        let Some(selector) = self.selector_of(plan.index) else {
            return;
        };
        if settings.virtual_focus {
            if plan.reveals {
                reveal_selector(selector, plan.now);
            }
            return;
        }
        focus_selector(selector, plan.now, plan.reveals);
    }

    /// The selector that finds the item at `index`.
    fn selector_of(&self, index: usize) -> Option<String> {
        let options = self.options.read();
        let item = options.items.get(index)?;
        let attribute = options.item_attribute;
        let mark = &item.mark;
        let selector = format!("[{attribute}=\"{mark}\"]");
        Some(selector)
    }

    /// Runs Base UI's effects for the changes since the last render: the
    /// opening settings, the selection as the list shows, and the
    /// highlight the focus follows.
    fn follow(self, watched: Watched) {
        let memory = self.memory.cloned();
        let last = memory.last;
        if opening_changed(last, watched) {
            let mut navigator = self.navigator;
            navigator.write().follow_open(watched.open, watched.opening);
        }
        let follows_shown = shown_changed(last, watched);
        let shows = follows_shown && watched.enabled;
        if shows {
            self.follow_shown(watched, memory);
        }
        let follows_highlight = highlight_changed(last, watched);
        let highlights = follows_highlight && watched.enabled;
        if highlights {
            self.follow_active(watched, memory);
        }
        let mut stored = self.memory;
        stored.set(Memory {
            was_open: watched.open,
            was_mounted: watched.mounted,
            last: Some(watched),
        });
    }

    /// The list shows on the selected item, or clears its highlight once
    /// it closes.
    fn follow_shown(self, watched: Watched, memory: Memory) {
        let is_shown = watched.open && watched.mounted;
        let mut navigator = self.navigator;
        if is_shown {
            let shown = navigator.write().list_shown(watched.selected);
            let Some(highlight) = shown else {
                return;
            };
            self.navigate(highlight);
            return;
        }
        if !memory.was_mounted {
            return;
        }
        navigator.write().list_hidden();
        self.navigate(None);
    }

    /// The focus follows the highlight, and a list that opens with nothing
    /// highlighted highlights its first or last item.
    fn follow_active(self, watched: Watched, memory: Memory) {
        let length = self.options.read().items.len();
        let facts = ListFacts {
            open: watched.open,
            mounted: watched.mounted,
            was_open: memory.was_open,
            was_mounted: memory.was_mounted,
            active: watched.active,
            selected: watched.selected,
            length,
        };
        let mut navigator = self.navigator;
        let follow = navigator.write().follow_highlight(facts);
        if follow.cancels_focus {
            let _ = document::eval(DROP_QUEUED_FOCUS);
        }
        if follow.awaits_items {
            self.await_items();
        }
        if let Some(plan) = follow.focuses {
            self.focus_item(plan);
        }
    }

    /// Highlights the first or last item once the list holds items it can
    /// reach: the items reach the part after the popup, and show only once
    /// the popup does, so it waits for them. A list
    /// whose selected item arrived with them highlights that item instead,
    /// as the list shows it, the way Base UI skips the opening highlight
    /// when an item is selected.
    fn await_items(self) {
        let reachable = reachable_count(&self.options.read().items);
        let is_empty = reachable == 0;
        let mut awaits = self.awaits_items;
        if is_empty {
            awaits.set(true);
            return;
        }
        awaits.set(false);
        let has_selection = self.options.read().selected.is_some();
        if has_selection {
            return;
        }
        let flags = self.opening_flags();
        let settings = self.settings();
        let mut navigator = self.navigator;
        let index = navigator.write().opening_index(&settings, &flags);
        let Some(index) = index else {
            return;
        };
        self.navigate(Some(index));
    }

    /// The items it can reach changed: a list that waits for them
    /// highlights one.
    fn items_changed(self, length: usize) {
        let awaits = self.awaits_items.cloned();
        let has_items = length > 0;
        let highlights = awaits && has_items;
        if !highlights {
            return;
        }
        let open = self.options.read().open;
        if !open {
            let mut awaits = self.awaits_items;
            awaits.set(false);
            return;
        }
        self.await_items();
    }
}

/// How many items show and are enabled, which the opening highlight can
/// reach.
fn reachable_count(items: &[ListItem]) -> usize {
    let reachable = items.iter().filter(|item| is_reachable(item));
    reachable.count()
}

fn is_reachable(item: &ListItem) -> bool {
    let skipped = item.hidden || item.disabled;
    !skipped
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
    let modifiers = event.modifiers();
    ListKey {
        key,
        shift: modifiers.shift(),
        composing: event.is_composing(),
    }
}

/// Focuses the element `selector` finds, now or in the next frame.
fn focus_selector(selector: String, now: bool, reveals: bool) {
    let script = document::eval(FOCUS_ELEMENT);
    let _ = script.send((selector, now, reveals));
}

/// Scrolls the element `selector` finds into view, now or in the next
/// frame.
fn reveal_selector(selector: String, now: bool) {
    let script = document::eval(REVEAL_ELEMENT);
    let _ = script.send((selector, now));
}

/// Focuses the element of `id`.
fn focus_id(id: String) {
    let script = document::eval(FOCUS_ID);
    let _ = script.send(id);
}

/// Whether a pointer event comes from a screen reader, as Floating UI's
/// `isVirtualPointerEvent` reads it outside Android, from what Dioxus
/// reports of it.
pub fn is_virtual_pointer(event: &PointerEvent) -> bool {
    let width = event.width();
    let height = event.height();
    let has_no_size = width == 0.0 && height == 0.0;
    if has_no_size {
        return true;
    }
    let pointer_type = event.pointer_type();
    let has_no_pressure = event.pressure() == 0.0;
    let is_dot = width == 1.0 && height == 1.0;
    let is_mouse = pointer_type == "mouse";
    let has_no_button = event.held_buttons().is_empty();
    let is_mouse_dot = is_dot && is_mouse && has_no_button;
    let is_screen_reader_mouse = is_mouse_dot && has_no_pressure;
    if is_screen_reader_mouse {
        return true;
    }
    let is_fraction = width < 1.0 && height < 1.0;
    let is_touch = pointer_type == TOUCH;
    is_fraction && is_touch && has_no_pressure
}
