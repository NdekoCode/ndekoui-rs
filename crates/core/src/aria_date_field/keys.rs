pub use crate::aria_calendar::KeyModifiers;

fn holds_none(modifiers: KeyModifiers) -> bool {
    modifiers == KeyModifiers::default()
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SegmentKey {
    Increment,
    Decrement,
    IncrementPage,
    DecrementPage,
    DecrementToMin,
    IncrementToMax,
    Erase,
    SelectAll,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GroupKey {
    Previous,
    Next,
}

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
