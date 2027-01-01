//! The command palette without a style: its items, their order for a search, and its keys. The
//! parts that have a look are the ones of the registry.

use std::collections::HashMap;

use gpui::{FocusHandle, KeyDownEvent, Modifiers, ScrollHandle, canvas};
pub use ndekoui_core::command::*;

use crate::control;
use crate::prelude::*;

/// The items written directly in the list, outside of a group.
pub const NO_GROUP: usize = 0;

/// Where an item is written: its group, and its turn among the children of the group.
#[derive(Clone, Copy, PartialEq)]
pub struct Slot {
    pub group: usize,
    pub turn: usize,
}

#[derive(Clone)]
pub struct Entry {
    pub value: String,
    pub keywords: Vec<String>,
    pub slot: Slot,
    pub disabled: bool,
    pub force_mount: bool,
    pub on_select: Option<Callback<String>>,
}

impl Entry {
    fn is_like(&self, other: &Self) -> bool {
        let is_same_place = self.slot == other.slot;
        let is_same_value = self.value == other.value;
        let is_same_state = self.disabled == other.disabled;
        is_same_place && is_same_value && is_same_state
    }

    fn score(&self, search: &str) -> f64 {
        if self.value.is_empty() {
            return 0.0;
        }
        command_score(&self.value, search, &self.keywords)
    }
}

/// Provided by a group to its items.
#[derive(Clone, Copy)]
pub struct GroupContext {
    pub force_mount: bool,
    pub has_heading: bool,
}

#[derive(Clone, Copy)]
enum Move {
    Item(isize),
    Group(isize),
    First,
    Last,
}

/// Provided by the root to its parts.
#[derive(Clone, Copy)]
pub struct CommandState {
    pub search: Signal<String>,
    /// The value of the item that Enter runs.
    pub value: Signal<String>,
    /// The items of this draw, which join it one after the other.
    pub entries: CopyValue<Vec<Entry>>,
    /// The items of the draw before, all of them.
    pub drawn: CopyValue<Vec<Entry>>,
    pub has_drawn: CopyValue<bool>,
    pub sorted_for: CopyValue<Option<String>>,
    pub next_group: CopyValue<usize>,
    pub on_value_change: CopyValue<Option<Callback<String>>>,
    pub label: CopyValue<Option<SharedString>>,
    pub input: CopyValue<Option<FocusHandle>>,
    pub scroll: CopyValue<ScrollHandle>,
    pub reveals: CopyValue<bool>,
    pub should_filter: bool,
    pub loops: bool,
    pub disable_pointer_selection: bool,
    pub vim_bindings: bool,
}

impl CommandState {
    fn filters(&self, search: &str) -> bool {
        self.should_filter && !search.is_empty()
    }

    pub fn shows(&self, entry: &Entry, search: &str) -> bool {
        let is_always_shown = entry.force_mount || !self.filters(search);
        is_always_shown || entry.score(search) > 0.0
    }

    pub fn is_empty(&self) -> bool {
        if !self.has_drawn.get() {
            return false;
        }
        let search = self.search.get();
        let drawn = self.drawn.peek();
        if !self.filters(&search) {
            return drawn.is_empty();
        }
        !drawn.iter().any(|entry| entry.score(&search) > 0.0)
    }

    pub fn shows_group(&self, group: usize, force_mount: bool) -> bool {
        let search = self.search.get();
        let is_always_shown = force_mount || !self.filters(&search);
        if is_always_shown {
            return true;
        }
        let drawn = self.drawn.peek();
        let mut inside = drawn.iter().filter(|entry| entry.slot.group == group);
        inside.any(|entry| entry.score(&search) > 0.0)
    }

    /// The items that the keys go through, in the order they are drawn.
    fn selectable(&self) -> Vec<Entry> {
        let search = self.search.peek().clone();
        let entries = self.entries.peek();
        let usable = entries
            .iter()
            .filter(|entry| !entry.disabled && self.shows(entry, &search));
        usable.cloned().collect()
    }

    pub fn select(&self, value: String, reveals: bool) {
        let is_same = *self.value.peek() == value;
        if is_same {
            return;
        }
        self.reveals.set(reveals);
        self.value.set(value.clone());
        let on_value_change = self.on_value_change.get();
        if let Some(on_value_change) = on_value_change {
            on_value_change.call(value);
        }
    }

    fn select_first(&self) {
        let selectable = self.selectable();
        let first = selectable.first();
        let value = first.map(|entry| entry.value.clone());
        self.select(value.unwrap_or_default(), true);
    }

    fn select_at(&self, selectable: &[Entry], index: Option<usize>) {
        let entry = index.and_then(|index| selectable.get(index));
        if let Some(entry) = entry {
            self.select(entry.value.clone(), true);
        }
    }

    fn selected_index(&self, selectable: &[Entry]) -> Option<usize> {
        let value = self.value.peek();
        selectable.iter().position(|entry| entry.value == *value)
    }

    fn move_selection(&self, step: Move) {
        let selectable = self.selectable();
        let count = selectable.len();
        match step {
            Move::First => self.select_at(&selectable, Some(0)),
            Move::Last => self.select_at(&selectable, count.checked_sub(1)),
            Move::Item(delta) => self.move_by(&selectable, delta),
            Move::Group(delta) => self.move_to_group(&selectable, delta),
        }
    }

    fn move_by(&self, selectable: &[Entry], delta: isize) {
        let current = self.selected_index(selectable);
        let target = stepped_index(selectable.len(), current, delta, self.loops);
        self.select_at(selectable, target);
    }

    fn move_to_group(&self, selectable: &[Entry], delta: isize) {
        let mut groups = Vec::new();
        for entry in selectable {
            let group = entry.slot.group;
            let is_known = group == NO_GROUP || groups.contains(&group);
            if !is_known {
                groups.push(group);
            }
        }
        let current = self.selected_index(selectable);
        let current_group = current.map(|index| selectable[index].slot.group);
        let place = groups
            .iter()
            .position(|group| Some(*group) == current_group);
        let next_place = place.and_then(|place| place.checked_add_signed(delta));
        let next_group = next_place.and_then(|place| groups.get(place));
        let Some(next_group) = next_group else {
            self.move_by(selectable, delta);
            return;
        };
        let first = selectable
            .iter()
            .position(|entry| entry.slot.group == *next_group);
        self.select_at(selectable, first);
    }

    fn run_selected(&self) {
        let selectable = self.selectable();
        let index = self.selected_index(&selectable);
        let Some(index) = index else {
            return;
        };
        self.run(&selectable[index]);
    }

    pub fn run(&self, entry: &Entry) {
        self.select(entry.value.clone(), false);
        if let Some(on_select) = &entry.on_select {
            on_select.call(entry.value.clone());
        }
    }

    /// Tells whether the key was one of the palette.
    pub fn key_down(&self, event: &KeyDownEvent) -> bool {
        let key = event.keystroke.key.as_str();
        if key == "enter" {
            self.run_selected();
            return true;
        }
        let step = move_of(key, event.keystroke.modifiers, self.vim_bindings);
        let Some(step) = step else {
            return false;
        };
        self.move_selection(step);
        true
    }

    fn has_new_entries(&self) -> bool {
        let entries = self.entries.peek();
        let drawn = self.drawn.peek();
        let is_same_count = entries.len() == drawn.len();
        let mut pairs = entries.iter().zip(drawn.iter());
        let is_same_list = is_same_count && pairs.all(|(new, old)| new.is_like(old));
        !is_same_list
    }

    /// Runs once all the items of a draw have joined it.
    fn end_draw(&self, window: &Window) {
        let is_new_list = self.has_new_entries();
        let is_first_draw = !self.has_drawn.get();
        self.has_drawn.set(true);
        if is_new_list || is_first_draw {
            // What the groups and the empty message show follows the items on the next frame.
            window.on_next_frame(|window, _| window.refresh());
        }
        let search = self.search.peek().clone();
        let has_new_search = *self.sorted_for.peek() != Some(search.clone());
        self.sorted_for.set(Some(search));
        let value = self.value.peek().clone();
        let entries = self.entries.peek().clone();
        let is_lost = !entries.iter().any(|entry| entry.value == value);
        if has_new_search || value.is_empty() || is_lost {
            self.select_first();
        }
    }

    /// The best matches come first in their group. The ones that do not match are not drawn.
    pub fn sorted(&self, group: usize, children: Vec<AnyElement>) -> Vec<Provide> {
        let slotted = children.into_iter().enumerate().map(|(turn, child)| {
            let slot = Slot { group, turn };
            (turn, provide(slot, child))
        });
        let mut slotted: Vec<(usize, Provide)> = slotted.collect();
        let search = self.search.get();
        if self.filters(&search) {
            let scores = self.scores_in(group, &search);
            slotted.sort_by(|(left, _), (right, _)| {
                let left = scores.get(left).copied().unwrap_or(f64::INFINITY);
                let right = scores.get(right).copied().unwrap_or(f64::INFINITY);
                right.total_cmp(&left)
            });
        }
        slotted.into_iter().map(|(_, child)| child).collect()
    }

    fn scores_in(&self, group: usize, search: &str) -> HashMap<usize, f64> {
        let drawn = self.drawn.peek();
        let mut scores = HashMap::new();
        for entry in drawn.iter().filter(|entry| entry.slot.group == group) {
            let score = entry.score(search);
            let best: &mut f64 = scores.entry(entry.slot.turn).or_insert(score);
            *best = best.max(score);
        }
        scores
    }
}

fn move_of(key: &str, modifiers: Modifiers, vim_bindings: bool) -> Option<Move> {
    let is_vim = vim_bindings && modifiers.control;
    let is_vim_down = is_vim && matches!(key, "n" | "j");
    let is_vim_up = is_vim && matches!(key, "p" | "k");
    if key == "down" || is_vim_down {
        return Some(vertical_move(modifiers, 1));
    }
    if key == "up" || is_vim_up {
        return Some(vertical_move(modifiers, -1));
    }
    match key {
        "home" => Some(Move::First),
        "end" => Some(Move::Last),
        _ => None,
    }
}

fn vertical_move(modifiers: Modifiers, delta: isize) -> Move {
    if modifiers.platform {
        if delta > 0 {
            return Move::Last;
        }
        return Move::First;
    }
    if modifiers.alt {
        return Move::Group(delta);
    }
    Move::Item(delta)
}

control! {
    /// The palette without a look of its own.
    CommandRoot as "command" {
        props {
            should_filter: bool = true,
            loops: bool = false,
            disable_pointer_selection: bool = false,
            vim_bindings: bool = true,
        }
        texts { label }
        events { on_value_change(String) }
    }
}

impl RenderOnce for CommandRoot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = CommandState {
            search: use_signal(window, cx, String::new),
            value: use_signal(window, cx, String::new),
            entries: use_hook(window, cx, || CopyValue::new(Vec::new())),
            drawn: use_hook(window, cx, || CopyValue::new(Vec::new())),
            has_drawn: use_hook(window, cx, || CopyValue::new(false)),
            sorted_for: use_hook(window, cx, || CopyValue::new(None)),
            next_group: use_hook(window, cx, || CopyValue::new(NO_GROUP + 1)),
            on_value_change: use_hook(window, cx, || CopyValue::new(None)),
            label: use_hook(window, cx, || CopyValue::new(None)),
            input: use_hook(window, cx, || CopyValue::new(None)),
            scroll: use_hook(window, cx, || CopyValue::new(ScrollHandle::new())),
            reveals: use_hook(window, cx, || CopyValue::new(false)),
            should_filter: self.should_filter,
            loops: self.loops,
            disable_pointer_selection: self.disable_pointer_selection,
            vim_bindings: self.vim_bindings,
        };
        state.on_value_change.set(self.on_value_change);
        state.label.set(self.label);
        let last_entries = std::mem::take(&mut *state.entries.write());
        state.drawn.set(last_entries);
        let end = canvas(move |_, window, _| state.end_draw(window), |_, (), _, _| {});
        let root = self
            .attributes
            .draw(self.look)
            .on_key_down(move |event, window, cx| {
                let is_taken = window.default_prevented();
                if is_taken {
                    return;
                }
                let is_handled = state.key_down(event);
                if is_handled {
                    cx.stop_propagation();
                }
            })
            .children(self.children)
            .child(end.absolute().size_0());
        provide(state, root)
    }
}
