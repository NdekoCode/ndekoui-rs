//! What the keys do in a date field: a segment's own shortcuts
//! (`useSpinButton`, `useDateSegment`) and the field's arrows between
//! segments (`useDatePickerGroup`). A shortcut matches only with exactly its
//! modifiers, as React Aria's `createKeyboardShortcutHandler` does; the
//! flavours stop and prevent the keys these functions name.

pub use crate::aria_calendar::KeyModifiers;

/// Whether no modifier is held.
fn holds_none(modifiers: KeyModifiers) -> bool {
    modifiers == KeyModifiers::default()
}

/// Whether only the platform's command modifier is held (`Mod`): Meta on a
/// Mac, Control elsewhere.
fn holds_command_only(modifiers: KeyModifiers, is_mac: bool) -> bool {
    let others_free = !modifiers.alt && !modifiers.shift;
    let mac_command = modifiers.meta && !modifiers.ctrl;
    let other_command = modifiers.ctrl && !modifiers.meta;
    let mut is_command = other_command;
    if is_mac {
        is_command = mac_command;
    }
    others_free && is_command
}

/// What a key does in a segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SegmentKey {
    /// Arrow Up: one step up.
    Increment,
    /// Arrow Down: one step down.
    Decrement,
    /// Page Up: a page up.
    IncrementPage,
    /// Page Down: a page down.
    DecrementPage,
    /// Home: the smallest value.
    DecrementToMin,
    /// End: the largest value.
    IncrementToMax,
    /// Backspace or Delete: erase.
    Erase,
    /// Command A: nothing, but the page's text stays unselected.
    SelectAll,
}

/// What a key does between segments.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GroupKey {
    /// Arrow Left: the previous segment.
    Previous,
    /// Arrow Right: the next segment.
    Next,
}

/// The shortcut of `key` (`KeyboardEvent.key`) in a segment, if any.
pub fn segment_key(key: &str, modifiers: KeyModifiers, is_mac: bool) -> Option<SegmentKey> {
    let name = key.to_lowercase();
    let is_letter_a = name == "a";
    let holds_command = holds_command_only(modifiers, is_mac);
    let is_select_all = is_letter_a && holds_command;
    if is_select_all {
        return Some(SegmentKey::SelectAll);
    }
    if !holds_none(modifiers) {
        return None;
    }
    match name.as_str() {
        "arrowup" => Some(SegmentKey::Increment),
        "arrowdown" => Some(SegmentKey::Decrement),
        "pageup" => Some(SegmentKey::IncrementPage),
        "pagedown" => Some(SegmentKey::DecrementPage),
        "home" => Some(SegmentKey::DecrementToMin),
        "end" => Some(SegmentKey::IncrementToMax),
        "backspace" | "delete" => Some(SegmentKey::Erase),
        _ => None,
    }
}

/// The shortcut of `key` on the field around the segments, left to right.
pub fn group_key(key: &str, modifiers: KeyModifiers) -> Option<GroupKey> {
    if !holds_none(modifiers) {
        return None;
    }
    let name = key.to_lowercase();
    match name.as_str() {
        "arrowleft" => Some(GroupKey::Previous),
        "arrowright" => Some(GroupKey::Next),
        _ => None,
    }
}
