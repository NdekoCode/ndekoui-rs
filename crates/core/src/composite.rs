//! The roving focus of Base UI 1.9.0's composite widgets, such as a toggle
//! group, a list of tabs or a radio group, without a DOM: which item holds
//! the group's one tab stop, and where the arrow keys, Home and End move
//! it, as `useCompositeRoot` decides.
//!
//! Each flavour's composite part keeps the items in page order, hands their
//! flags to these rules, and focuses the item they name.

use crate::list_index::{first_enabled, is_outside, last_enabled, step_to_enabled};

const ARROW_UP: &str = "ArrowUp";
const ARROW_DOWN: &str = "ArrowDown";
const ARROW_LEFT: &str = "ArrowLeft";
const ARROW_RIGHT: &str = "ArrowRight";
const HOME: &str = "Home";
const END: &str = "End";
const COMPOSITE_KEYS: [&str; 6] = [ARROW_UP, ARROW_DOWN, ARROW_LEFT, ARROW_RIGHT, HOME, END];
const IN_TAB_ORDER: i32 = 0;
const OUT_OF_TAB_ORDER: i32 = -1;

/// Which arrow keys move the focus, as the composite's `orientation`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CompositeOrientation {
    /// Left and right, as a toggle group or a tab list lies by default.
    Horizontal,
    /// Up and down.
    Vertical,
    /// All four, Base UI's default, as a radio group takes them.
    #[default]
    Both,
}

/// The composite's settings that change its keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompositeOptions {
    /// Which arrow keys move the focus.
    pub orientation: CompositeOrientation,
    /// Whether the focus wraps from the last item to the first and back,
    /// Base UI's `loopFocus`.
    pub loops: bool,
    /// Whether Home and End reach the first and last items.
    pub home_and_end: bool,
    /// Whether the page reads right to left, which swaps the left and right
    /// arrows.
    pub rtl: bool,
    /// Whether the arrows move the focus while a modifier key is held, as a
    /// radio group lets them. Other composites ignore such presses.
    pub ignores_modifiers: bool,
}

impl Default for CompositeOptions {
    fn default() -> Self {
        Self {
            orientation: CompositeOrientation::Both,
            loops: true,
            home_and_end: false,
            rtl: false,
            ignores_modifiers: false,
        }
    }
}

/// The modifier keys a key event holds, as `getModifierState` reads them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    /// Shift.
    pub shift: bool,
    /// Control.
    pub control: bool,
    /// Alt, or Option.
    pub alt: bool,
    /// Meta, or Command.
    pub meta: bool,
}

impl Modifiers {
    /// Whether any modifier key is held.
    pub fn any(self) -> bool {
        let shift_or_control = self.shift || self.control;
        let alt_or_meta = self.alt || self.meta;
        shift_or_control || alt_or_meta
    }
}

/// The state of an item the composite reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompositeItem {
    /// Whether the item cannot take the focus: disabled, or not shown.
    pub disabled: bool,
    /// Whether the item is the group's chosen one, such as the selected tab
    /// or the checked radio, which takes the tab stop first.
    pub active: bool,
}

/// The `tabindex` of an item: 0 for the one that holds the tab stop, -1
/// for the others, so Tab enters and leaves the group in one step.
pub fn item_tab_index(is_highlighted: bool) -> i32 {
    if is_highlighted {
        return IN_TAB_ORDER;
    }
    OUT_OF_TAB_ORDER
}

/// The item that holds the tab stop once the items first reach the
/// composite, which highlighted `highlighted` until then: the active item,
/// else the same one unless it is disabled, in which case the first
/// enabled one. When every item is disabled, the tab stop stays.
pub fn initial_highlight(items: &[CompositeItem], highlighted: usize) -> usize {
    let active = items.iter().position(|item| item.active);
    if let Some(active_index) = active {
        return active_index;
    }
    let is_disabled = is_item_disabled(items, highlighted);
    if !is_disabled {
        return highlighted;
    }
    let flags = disabled_flags(items);
    let first = first_enabled(&flags);
    let has_enabled = !is_outside(items.len(), first);
    if has_enabled {
        return first as usize;
    }
    highlighted
}

/// The item that holds the tab stop once items came or went. `kept` is
/// where the item that held it now stands, when it stayed; otherwise the
/// item that took its place keeps the tab stop, unless there is none or it
/// is disabled, in which case it goes to the active item, else to the first
/// enabled one, else to the first item.
pub fn highlight_after_change(
    items: &[CompositeItem],
    highlighted: usize,
    kept: Option<usize>,
) -> usize {
    if let Some(kept_index) = kept {
        return kept_index;
    }
    let has_replacement = highlighted < items.len();
    let is_disabled = is_item_disabled(items, highlighted);
    let keeps_place = has_replacement && !is_disabled;
    if keeps_place {
        return highlighted;
    }
    fallback_highlight(items)
}

/// The item that takes the tab stop after a key press on the composite, or
/// none when the key does not move it. When it moves, the part stops the
/// key's default action and its propagation, then focuses that item.
pub fn composite_key_down(
    options: CompositeOptions,
    key: &str,
    modifiers: Modifiers,
    highlighted: usize,
    items: &[CompositeItem],
) -> Option<usize> {
    let is_composite_key = COMPOSITE_KEYS.contains(&key);
    if !is_composite_key {
        return None;
    }
    let is_home_or_end = is_home_or_end(key);
    let ignores_home_and_end = is_home_or_end && !options.home_and_end;
    if ignores_home_and_end {
        return None;
    }
    let held_modifier = modifiers.any();
    let modifier_blocks = held_modifier && !options.ignores_modifiers;
    if modifier_blocks {
        return None;
    }
    let flags = disabled_flags(items);
    let target = key_target(options, key, highlighted, &flags);
    let current = highlighted as isize;
    let moves = target != current;
    let is_item = !is_outside(items.len(), target);
    let lands = moves && is_item;
    if !lands {
        return None;
    }
    Some(target as usize)
}

fn is_home_or_end(key: &str) -> bool {
    let is_home = key == HOME;
    let is_end = key == END;
    is_home || is_end
}

/// Where a composite key sends the tab stop, which may be where it stands
/// or past the end of the list.
fn key_target(
    options: CompositeOptions,
    key: &str,
    highlighted: usize,
    disabled: &[bool],
) -> isize {
    let min_index = first_enabled(disabled);
    let max_index = last_enabled(disabled);
    let current = highlighted as isize;
    let target = home_or_end_target(options, key, current, min_index, max_index);
    let forward = is_forward_key(options, key);
    let backward = is_backward_key(options, key);
    let is_arrow = forward || backward;
    let stays = target == current;
    let steps = stays && is_arrow;
    if !steps {
        return target;
    }
    let wraps_forward = options.loops && forward && target == max_index;
    if wraps_forward {
        return min_index;
    }
    let wraps_backward = options.loops && backward && target == min_index;
    if wraps_backward {
        return max_index;
    }
    step_to_enabled(disabled, target, backward)
}

fn home_or_end_target(
    options: CompositeOptions,
    key: &str,
    current: isize,
    min_index: isize,
    max_index: isize,
) -> isize {
    if !options.home_and_end {
        return current;
    }
    if key == HOME {
        return min_index;
    }
    if key == END {
        return max_index;
    }
    current
}

/// The arrow that moves to the next item across the page.
fn horizontal_forward_key(rtl: bool) -> &'static str {
    if rtl {
        return ARROW_LEFT;
    }
    ARROW_RIGHT
}

/// The arrow that moves to the previous item across the page.
fn horizontal_backward_key(rtl: bool) -> &'static str {
    if rtl {
        return ARROW_RIGHT;
    }
    ARROW_LEFT
}

fn is_forward_key(options: CompositeOptions, key: &str) -> bool {
    let moves_across = options.orientation != CompositeOrientation::Vertical;
    let moves_down = options.orientation != CompositeOrientation::Horizontal;
    let forward_across = horizontal_forward_key(options.rtl);
    let is_across = moves_across && key == forward_across;
    let is_down = moves_down && key == ARROW_DOWN;
    is_across || is_down
}

fn is_backward_key(options: CompositeOptions, key: &str) -> bool {
    let moves_across = options.orientation != CompositeOrientation::Vertical;
    let moves_up = options.orientation != CompositeOrientation::Horizontal;
    let backward_across = horizontal_backward_key(options.rtl);
    let is_across = moves_across && key == backward_across;
    let is_up = moves_up && key == ARROW_UP;
    is_across || is_up
}

fn disabled_flags(items: &[CompositeItem]) -> Vec<bool> {
    items.iter().map(|item| item.disabled).collect()
}

fn is_item_disabled(items: &[CompositeItem], index: usize) -> bool {
    let item = items.get(index);
    item.is_some_and(|item| item.disabled)
}

/// The active enabled item, else the first enabled one, else the first
/// item, as `getFallbackIndex` gives it.
fn fallback_highlight(items: &[CompositeItem]) -> usize {
    let mut first_enabled_index = None;
    for (index, item) in items.iter().enumerate() {
        if item.disabled {
            continue;
        }
        if item.active {
            return index;
        }
        if first_enabled_index.is_none() {
            first_enabled_index = Some(index);
        }
    }
    first_enabled_index.unwrap_or(0)
}
