use dioxus::prelude::*;
use ndekoui_core::list_navigation::{
    FocusPlan, ListClose, ListFacts, ListKey, ListNavigator, ListOptions, ListResponse, ListState,
    OpeningHighlight, PointerLeave,
};

use crate::time::wait_ms;

const TOUCH: &str = "touch";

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

const DROP_QUEUED_FOCUS: &str = r#"
window.__ndekouiFocusQueue = (window.__ndekouiFocusQueue ?? 0) + 1;
"#;

const FOCUS_ID: &str = r#"
const id = await dioxus.recv();
const element = document.getElementById(id);
if (element) {
  element.focus();
}
"#;

const FOCUS_POPUP_HOLDING_FOCUS: &str = r#"
const id = await dioxus.recv();
const popup = document.getElementById(id);
if (popup && popup.contains(document.activeElement)) {
  popup.focus({ preventScroll: true });
}
"#;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListItem {
    pub mark: String,
    pub hidden: bool,
    pub disabled: bool,
}

#[derive(Clone, PartialEq)]
pub struct ListNavigationOptions {
    pub open: bool,
    pub mounted: bool,
    pub popup_id: Option<String>,
    pub trigger_id: Option<String>,
    pub item_attribute: &'static str,
    pub items: Vec<ListItem>,
    pub active: Option<usize>,
    pub selected: Option<usize>,
    pub settings: ListOptions,
    pub highlights_on_hover: bool,
    pub resets_on_pointer_leave: bool,
    pub disabled: bool,
    pub on_navigate: Callback<Option<usize>>,
    pub on_open: Callback<()>,
    pub on_close: Callback<ListClose>,
}

impl ListNavigationOptions {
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

#[derive(Clone, Copy, Debug, PartialEq)]
struct Watched {
    enabled: bool,
    open: bool,
    mounted: bool,
    selected: Option<usize>,
    active: Option<usize>,
    opening: OpeningHighlight,
}

#[derive(Clone, Copy, Debug, Default)]
struct Memory {
    was_open: bool,
    was_mounted: bool,
    last: Option<Watched>,
}

#[derive(Clone, Copy)]
pub struct ListNavigation {
    options: CopyValue<ListNavigationOptions>,
    navigator: CopyValue<ListNavigator>,
    memory: CopyValue<Memory>,
    item_focused: CopyValue<bool>,
    awaits_items: CopyValue<bool>,
    item_entries: CopyValue<u64>,
}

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
    let follow = use_reactive((&watched,), move |(watched,)| navigation.follow(watched));
    use_effect(follow);
    let populate = use_reactive((&length,), move |(length,)| {
        navigation.items_changed(length)
    });
    use_effect(populate);
    navigation
}

impl ListNavigation {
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

    pub fn trigger_pointer(&self, is_virtual: bool) {
        if self.is_off() {
            return;
        }
        let settings = self.settings();
        let mut navigator = self.navigator;
        navigator.write().trigger_pointer(&settings, is_virtual);
    }

    pub fn trigger_click(&self, is_virtual: bool) {
        if self.is_off() {
            return;
        }
        let settings = self.settings();
        let mut navigator = self.navigator;
        navigator.write().trigger_click(&settings, is_virtual);
    }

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

    pub fn popup_pointer_move(&self) {
        if self.is_off() {
            return;
        }
        let mut navigator = self.navigator;
        navigator.write().popup_pointer_move();
    }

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

    pub fn item_blur(&self) {
        let mut item_focused = self.item_focused;
        item_focused.set(false);
    }

    // NOTE: Safari does not focus a clicked item.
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

    pub fn item_pointer_enter(&self) {
        let mut entries = self.item_entries;
        let count = entries.cloned();
        entries.set(count + 1);
    }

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

    fn key_flags(&self) -> Vec<bool> {
        let options = self.options.read();
        let mut flags = Vec::with_capacity(options.items.len());
        for item in &options.items {
            flags.push(item.hidden);
        }
        flags
    }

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

    fn selector_of(&self, index: usize) -> Option<String> {
        let options = self.options.read();
        let item = options.items.get(index)?;
        let attribute = options.item_attribute;
        let mark = &item.mark;
        let selector = format!("[{attribute}=\"{mark}\"]");
        Some(selector)
    }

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

fn reachable_count(items: &[ListItem]) -> usize {
    let reachable = items.iter().filter(|item| is_reachable(item));
    reachable.count()
}

fn is_reachable(item: &ListItem) -> bool {
    let skipped = item.hidden || item.disabled;
    !skipped
}

fn opening_changed(last: Option<Watched>, now: Watched) -> bool {
    let Some(last) = last else {
        return true;
    };
    let open_moved = last.open != now.open;
    let setting_moved = last.opening != now.opening;
    open_moved || setting_moved
}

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

fn focus_selector(selector: String, now: bool, reveals: bool) {
    let script = document::eval(FOCUS_ELEMENT);
    let _ = script.send((selector, now, reveals));
}

fn reveal_selector(selector: String, now: bool) {
    let script = document::eval(REVEAL_ELEMENT);
    let _ = script.send((selector, now));
}

fn focus_id(id: String) {
    let script = document::eval(FOCUS_ID);
    let _ = script.send(id);
}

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
