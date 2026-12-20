use crate::composite::{CompositeOptions, CompositeOrientation, Modifiers};

const ARROW: &str = "Arrow";

pub fn group_options(rtl: bool) -> CompositeOptions {
    CompositeOptions {
        orientation: CompositeOrientation::Both,
        loops: true,
        home_and_end: false,
        rtl,
        ignores_modifiers: true,
    }
}

pub fn arrows_blocked_by(modifiers: Modifiers) -> bool {
    let control_or_alt = modifiers.control || modifiers.alt;
    control_or_alt || modifiers.meta
}

pub fn marks_keyboard_move(key: &str) -> bool {
    key.starts_with(ARROW)
}

pub fn is_picked(group_value: Option<&str>, value: &str) -> bool {
    group_value == Some(value)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FocusReading {
    pub moved_by_keyboard: bool,
    pub disabled: bool,
    pub read_only: bool,
}

pub fn picks_on_focus(reading: FocusReading) -> bool {
    let locked = reading.disabled || reading.read_only;
    reading.moved_by_keyboard && !locked
}
