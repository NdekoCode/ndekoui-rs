//! The radio group of Base UI 1.9.0, without a DOM: which radio a value
//! picks, how the arrow keys move through the group on top of `composite`,
//! and when focusing a radio picks it. Each flavour reads the page and
//! applies the answers.

use crate::composite::{CompositeOptions, CompositeOrientation, Modifiers};

const ARROW: &str = "Arrow";

/// How the keys move the focus through a radio group, as Base UI's
/// `RadioGroup` sets up its composite: the arrows of both directions, with
/// the loop, without Home and End. Shift may be held; the other modifier
/// keys stop the move, which `arrows_blocked_by` answers.
pub fn group_options(rtl: bool) -> CompositeOptions {
    CompositeOptions {
        orientation: CompositeOrientation::Both,
        loops: true,
        home_and_end: false,
        rtl,
        ignores_modifiers: true,
    }
}

/// Whether the modifier keys of a key press stop the arrows of a radio
/// group: Control, Alt or Meta do, Shift alone does not, as Base UI's
/// `modifierKeys={[SHIFT]}` lets only Shift through.
pub fn arrows_blocked_by(modifiers: Modifiers) -> bool {
    let control_or_alt = modifiers.control || modifiers.alt;
    control_or_alt || modifiers.meta
}

/// Whether a key pressed inside the group marks it as moved by the
/// keyboard, so the radio that takes the focus next is picked: any arrow
/// key, as Base UI's `onKeyDownCapture` reads it.
pub fn marks_keyboard_move(key: &str) -> bool {
    key.starts_with(ARROW)
}

/// Whether the radio of `value` is the group's picked one.
pub fn is_picked(group_value: Option<&str>, value: &str) -> bool {
    group_value == Some(value)
}

/// What a radio reads when it takes the focus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FocusReading {
    /// Whether an arrow key moved the focus in the group.
    pub moved_by_keyboard: bool,
    /// Whether the radio ignores the user.
    pub disabled: bool,
    /// Whether the radio shows its state without letting the user change
    /// it.
    pub read_only: bool,
}

/// Whether the radio that takes the focus is picked: only when an arrow key
/// brought the focus, and the radio lets the user change it, as Base UI's
/// `Radio.Root` clicks its input on focus.
pub fn picks_on_focus(reading: FocusReading) -> bool {
    let locked = reading.disabled || reading.read_only;
    reading.moved_by_keyboard && !locked
}
