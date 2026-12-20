use dioxus::prelude::*;
use ndekoui_core::composite::Modifiers;
use ndekoui_core::typeahead::{SessionChange, Typeahead, TypeaheadItem, TypeaheadKey};

use crate::time::wait_ms;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TypeaheadEntry {
    pub label: Option<String>,
    pub available: bool,
}

#[derive(Clone, PartialEq)]
pub struct TypeaheadOptions {
    pub open: bool,
    pub items: Vec<TypeaheadEntry>,
    pub active: Option<usize>,
    pub selected: Option<usize>,
    pub reset_ms: u32,
    pub disabled: bool,
    pub on_match: Callback<usize>,
    pub on_typing: Option<Callback<bool>>,
}

impl TypeaheadOptions {
    pub fn new(on_match: Callback<usize>) -> Self {
        Self {
            open: false,
            items: Vec::new(),
            active: None,
            selected: None,
            reset_ms: ndekoui_core::typeahead::RESET_MS,
            disabled: false,
            on_match,
            on_typing: None,
        }
    }
}

#[derive(Clone, Copy)]
pub struct TypeaheadKeys {
    options: CopyValue<TypeaheadOptions>,
    matching: CopyValue<Typeahead>,
    timer: CopyValue<u64>,
    focus_entries: CopyValue<u64>,
}

pub fn use_typeahead(options: TypeaheadOptions) -> TypeaheadKeys {
    let initial = options.clone();
    let keys = use_hook(move || {
        let matching = Typeahead::new(initial.selected, initial.active);
        TypeaheadKeys {
            options: CopyValue::new(initial),
            matching: CopyValue::new(matching),
            timer: CopyValue::new(0),
            focus_entries: CopyValue::new(0),
        }
    });
    let open = options.open;
    let selected = options.selected;
    let mut stored = keys.options;
    stored.set(options);
    let follow = use_reactive((&open, &selected), move |(open, selected)| {
        keys.follow(open, selected);
    });
    use_effect(follow);
    use_drop(move || keys.clear_timer());
    keys
}

impl TypeaheadKeys {
    pub fn key_down(&self, event: &KeyboardEvent) -> bool {
        let options = self.options.try_read();
        let Ok(options) = options else {
            return false;
        };
        if options.disabled {
            return false;
        }
        let items = typeahead_items(&options.items);
        let key = event.key().to_string();
        let press = TypeaheadKey {
            key: &key,
            modifiers: modifiers_of(event),
            open: options.open,
            selected: options.selected,
            active: options.active,
        };
        let mut matching = self.matching;
        let response = matching.write().key_down(press, &items);
        let on_match = options.on_match;
        drop(options);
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
        if let Some(index) = response.matched {
            on_match.call(index);
        }
        response.stops
    }

    pub fn focus_in(&self) {
        let mut entries = self.focus_entries;
        let count = entries.cloned();
        entries.set(count + 1);
    }

    pub fn focus_out(&self) {
        let entries_before = self.focus_entries.cloned();
        let keys = *self;
        spawn(async move {
            wait_ms(0).await;
            let entries_after = keys.focus_entries.try_peek().map(|count| *count);
            let Ok(entries_after) = entries_after else {
                return;
            };
            let stays = entries_after != entries_before;
            if stays {
                return;
            }
            keys.end_session();
        });
    }

    fn follow(&self, open: bool, selected: Option<usize>) {
        let mut matching = self.matching;
        let change = matching.write().follow(open, selected);
        let SessionChange::Cleared { typing_ended } = change else {
            return;
        };
        self.clear_timer();
        if typing_ended {
            self.report_typing(false);
        }
    }

    fn end_session(&self) {
        self.clear_timer();
        let mut matching = self.matching;
        matching.write().end_session();
        self.report_typing(false);
    }

    fn report_typing(&self, typing: bool) {
        let options = self.options.try_read();
        let Ok(options) = options else {
            return;
        };
        let Some(on_typing) = options.on_typing else {
            return;
        };
        drop(options);
        on_typing.call(typing);
    }

    fn restart_timer(&self) {
        let mut timer = self.timer;
        let run = timer.cloned() + 1;
        timer.set(run);
        let delay = self.options.read().reset_ms;
        let keys = *self;
        spawn(async move {
            wait_ms(delay.into()).await;
            let current = keys.timer.try_peek().map(|count| *count);
            let is_current = current == Ok(run);
            if !is_current {
                return;
            }
            keys.end_string();
        });
    }

    fn clear_timer(&self) {
        let mut timer = self.timer;
        let current = timer.try_peek().map(|count| *count);
        let Ok(current) = current else {
            return;
        };
        timer.set(current + 1);
    }

    fn end_string(&self) {
        let mut matching = self.matching;
        matching.write().end_session();
        self.report_typing(false);
    }
}

fn modifiers_of(event: &KeyboardEvent) -> Modifiers {
    let modifiers = event.modifiers();
    Modifiers {
        shift: modifiers.shift(),
        control: modifiers.ctrl(),
        alt: modifiers.alt(),
        meta: modifiers.meta(),
    }
}

fn typeahead_items(entries: &[TypeaheadEntry]) -> Vec<TypeaheadItem<'_>> {
    let mut items = Vec::with_capacity(entries.len());
    for entry in entries {
        let item = TypeaheadItem {
            label: entry.label.as_deref(),
            available: entry.available,
        };
        items.push(item);
    }
    items
}
