use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_core::composite::{
    CompositeItem as ItemState, CompositeOptions, Modifiers, composite_key_down,
    highlight_after_change, initial_highlight, item_tab_index,
};

const ROOT_SLOT: &str = "__ROOT__";

const READ_ORDER: &str = r#"
const items = document.querySelectorAll(`[data-ndekoui-composite^="__ROOT__-"]`);
const marks = Array.from(items, (item) => item.getAttribute("data-ndekoui-composite"));
dioxus.send(marks);
"#;

static NEXT_COMPOSITE: AtomicU64 = AtomicU64::new(0);
static NEXT_ITEM: AtomicU64 = AtomicU64::new(0);

#[derive(Clone)]
struct Entry {
    number: u64,
    element: Rc<MountedData>,
    state: ItemState,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Composite {
    number: u64,
    options: CopyValue<CompositeOptions>,
    entries: Signal<Vec<Entry>>,
    changes: Signal<u64>,
    highlighted: Signal<usize>,
    highlighted_number: CopyValue<Option<u64>>,
    has_first_place: CopyValue<bool>,
}

impl Composite {
    pub fn key_down(self, event: KeyboardEvent) {
        let options = self.options.cloned();
        let key = event.key();
        let key_text = key.to_string();
        let modifiers = modifiers_of(&event);
        let highlighted = self.highlighted_now();
        let items = self.item_states();
        let target = composite_key_down(options, &key_text, modifiers, highlighted, &items);
        let Some(target) = target else {
            return;
        };
        event.stop_propagation();
        event.prevent_default();
        self.highlight(target);
        let element = self.element_at(target);
        let Some(element) = element else {
            return;
        };
        spawn(async move {
            let _ = element.set_focus(true).await;
        });
    }

    fn highlighted_now(self) -> usize {
        let highlighted = self.highlighted.peek();
        *highlighted
    }

    fn position_of(self, number: u64) -> Option<usize> {
        let entries = self.entries.read();
        entries.iter().position(|entry| entry.number == number)
    }

    fn position_of_now(self, number: u64) -> Option<usize> {
        let entries = self.entries.peek();
        entries.iter().position(|entry| entry.number == number)
    }

    fn item_states(self) -> Vec<ItemState> {
        let entries = self.entries.peek();
        entries.iter().map(|entry| entry.state).collect()
    }

    fn element_at(self, position: usize) -> Option<Rc<MountedData>> {
        let entries = self.entries.peek();
        let entry = entries.get(position)?;
        Some(entry.element.clone())
    }

    fn number_at(self, position: usize) -> Option<u64> {
        let entries = self.entries.peek();
        let entry = entries.get(position)?;
        Some(entry.number)
    }

    fn highlight(self, position: usize) {
        let number = self.number_at(position);
        let mut highlighted_number = self.highlighted_number;
        highlighted_number.set(number);
        let current = self.highlighted_now();
        let has_moved = current != position;
        if has_moved {
            let mut highlighted = self.highlighted;
            highlighted.set(position);
        }
    }

    fn join(self, number: u64, element: Rc<MountedData>, state: ItemState) {
        let entry = Entry {
            number,
            element,
            state,
        };
        let mut entries = self.entries;
        entries.with_mut(|entries| {
            entries.retain(|held| held.number != number);
            entries.push(entry);
        });
        self.note_change();
    }

    fn leave(self, number: u64) {
        let mut entries = self.entries;
        let written = entries.try_write();
        let Ok(mut written) = written else {
            return;
        };
        written.retain(|held| held.number != number);
        drop(written);
        self.note_change();
    }

    fn set_state(self, number: u64, state: ItemState) {
        let position = self.position_of_now(number);
        let Some(position) = position else {
            return;
        };
        let entries = self.entries.peek();
        let is_same = entries[position].state == state;
        drop(entries);
        if is_same {
            return;
        }
        let mut entries = self.entries;
        entries.with_mut(|entries| {
            entries[position].state = state;
        });
    }

    fn note_change(self) {
        let mut changes = self.changes;
        let written = changes.try_write();
        let Ok(mut count) = written else {
            return;
        };
        *count += 1;
    }

    async fn sort_by_page(self) {
        let root = self.number.to_string();
        let script = READ_ORDER.replace(ROOT_SLOT, &root);
        let mut order_script = document::eval(&script);
        let received = order_script.recv::<Vec<String>>().await;
        let Ok(order) = received else {
            return;
        };
        let entries = self.entries.peek();
        let mut sorted = entries.clone();
        drop(entries);
        sorted.sort_by_key(|entry| {
            let mark = mark_of(self.number, entry.number);
            page_position(&order, &mark)
        });
        let has_reordered = self.differs_from(&sorted);
        if !has_reordered {
            return;
        }
        let mut entries = self.entries;
        entries.set(sorted);
    }

    fn differs_from(self, sorted: &[Entry]) -> bool {
        let entries = self.entries.peek();
        let held = entries.iter().map(|entry| entry.number);
        let wanted = sorted.iter().map(|entry| entry.number);
        !held.eq(wanted)
    }

    fn follow_items(self) {
        let items = self.item_states();
        let has_no_item = items.is_empty();
        if has_no_item {
            return;
        }
        let highlighted = self.highlighted_now();
        let has_first_place = self.has_first_place.cloned();
        if !has_first_place {
            let mut first_place = self.has_first_place;
            first_place.set(true);
            let first = initial_highlight(&items, highlighted);
            self.highlight(first);
            return;
        }
        let kept_number = self.highlighted_number.cloned();
        let kept = kept_number.and_then(|number| self.position_of_now(number));
        let next = highlight_after_change(&items, highlighted, kept);
        self.highlight(next);
    }
}

pub fn use_composite(options: CompositeOptions) -> Composite {
    let number = use_hook(next_composite_number);
    let mut latest_options = use_hook(|| CopyValue::new(options));
    latest_options.set(options);
    let entries = use_signal(Vec::new);
    let changes = use_signal(|| 0_u64);
    let highlighted = use_signal(|| 0_usize);
    let highlighted_number = use_hook(|| CopyValue::new(None));
    let has_first_place = use_hook(|| CopyValue::new(false));
    let composite = Composite {
        number,
        options: latest_options,
        entries,
        changes,
        highlighted,
        highlighted_number,
        has_first_place,
    };
    use_effect(move || {
        let changes = composite.changes;
        let count = changes();
        let has_items = count > 0;
        if !has_items {
            return;
        }
        spawn(async move {
            composite.sort_by_page().await;
            composite.follow_items();
        });
    });
    composite
}

#[derive(Clone, Copy, PartialEq)]
pub struct CompositeItem {
    composite: Composite,
    number: u64,
    is_mounted: Signal<bool>,
    state: CopyValue<ItemState>,
}

impl CompositeItem {
    pub fn tab_index(self) -> i32 {
        let position = self.composite.position_of(self.number);
        let highlighted = self.composite.highlighted.read();
        let is_highlighted = position == Some(*highlighted);
        item_tab_index(is_highlighted)
    }

    pub fn mark(self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let mark = mark_of(self.composite.number, self.number);
        Some(mark)
    }

    pub fn on_mounted(self, event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
        let element = event.data();
        let state = self.state.cloned();
        self.composite.join(self.number, element, state);
    }

    pub fn take_tab_stop(self) {
        let position = self.composite.position_of_now(self.number);
        let Some(position) = position else {
            return;
        };
        self.composite.highlight(position);
    }
}

pub fn use_composite_item(
    composite: Option<Composite>,
    disabled: bool,
    active: bool,
) -> Option<CompositeItem> {
    let number = use_hook(next_item_number);
    let is_mounted = use_signal(|| false);
    let state = ItemState { disabled, active };
    let mut latest_state = use_hook(|| CopyValue::new(state));
    latest_state.set(state);
    let follow = use_reactive((&disabled, &active), move |(disabled, active)| {
        let Some(composite) = composite else {
            return;
        };
        let state = ItemState { disabled, active };
        composite.set_state(number, state);
    });
    use_effect(follow);
    use_drop(move || {
        let Some(composite) = composite else {
            return;
        };
        composite.leave(number);
    });
    let composite = composite?;
    let item = CompositeItem {
        composite,
        number,
        is_mounted,
        state: latest_state,
    };
    Some(item)
}

fn next_composite_number() -> u64 {
    NEXT_COMPOSITE.fetch_add(1, Ordering::Relaxed)
}

fn next_item_number() -> u64 {
    NEXT_ITEM.fetch_add(1, Ordering::Relaxed)
}

fn mark_of(root: u64, item: u64) -> String {
    format!("{root}-{item}")
}

fn page_position(order: &[String], mark: &str) -> usize {
    let position = order.iter().position(|held| held == mark);
    position.unwrap_or(usize::MAX)
}

fn modifiers_of(event: &KeyboardEvent) -> Modifiers {
    let held = event.modifiers();
    Modifiers {
        shift: held.shift(),
        control: held.ctrl(),
        alt: held.alt(),
        meta: held.meta(),
    }
}
