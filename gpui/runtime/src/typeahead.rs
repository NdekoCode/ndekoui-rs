use gpui::{App, KeyDownEvent, Keystroke, Window};
use ndekoui_core::composite::Modifiers;
use ndekoui_core::typeahead::{SessionChange, Typeahead, TypeaheadItem, TypeaheadKey};

use crate::callback::Callback;
use crate::state::{CopyValue, spawn, use_drop, use_hook, use_reactive_effect};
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

#[track_caller]
pub fn use_typeahead(
    window: &mut Window,
    cx: &mut App,
    options: TypeaheadOptions,
) -> TypeaheadKeys {
    let initial = options.clone();
    let keys = use_hook(window, cx, move || {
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
    keys.options.set(options);
    use_reactive_effect(window, cx, (open, selected), move |(open, selected)| {
        keys.follow(open, selected);
    });
    use_drop(window, cx, move || keys.clear_timer());
    keys
}

impl TypeaheadKeys {
    pub fn key_down(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
        let options = self.options.try_read();
        let Ok(options) = options else {
            return false;
        };
        if options.disabled {
            return false;
        }
        let items = typeahead_items(&options.items);
        let key = page_key_of(&event.keystroke);
        let press = TypeaheadKey {
            key: &key,
            modifiers: modifiers_of(&event.keystroke),
            open: options.open,
            selected: options.selected,
            active: options.active,
        };
        let matching = self.matching;
        let response = matching.write().key_down(press, &items);
        let on_match = options.on_match.clone();
        drop(options);
        if response.stops {
            window.prevent_default();
            cx.stop_propagation();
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
        let entries = self.focus_entries;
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
        let matching = self.matching;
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
        let matching = self.matching;
        matching.write().end_session();
        self.report_typing(false);
    }

    fn report_typing(&self, typing: bool) {
        let options = self.options.try_read();
        let Ok(options) = options else {
            return;
        };
        let Some(on_typing) = options.on_typing.clone() else {
            return;
        };
        drop(options);
        on_typing.call(typing);
    }

    fn restart_timer(&self) {
        let timer = self.timer;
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
        let timer = self.timer;
        let current = timer.try_peek().map(|count| *count);
        let Ok(current) = current else {
            return;
        };
        timer.set(current + 1);
    }

    fn end_string(&self) {
        let matching = self.matching;
        matching.write().end_session();
        self.report_typing(false);
    }
}

/// The name a web page gives to the key: the character it types, when it types one.
fn page_key_of(keystroke: &Keystroke) -> String {
    let typed = keystroke.key_char.as_ref();
    let printed = typed.filter(|typed| !typed.contains(char::is_control));
    let named = printed.unwrap_or(&keystroke.key);
    let is_space = named == "space";
    if is_space {
        return " ".to_string();
    }
    named.clone()
}

fn modifiers_of(keystroke: &Keystroke) -> Modifiers {
    let modifiers = keystroke.modifiers;
    Modifiers {
        shift: modifiers.shift,
        control: modifiers.control,
        alt: modifiers.alt,
        meta: modifiers.platform,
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
