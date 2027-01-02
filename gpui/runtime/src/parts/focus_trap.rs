//! What takes the focus when a popup opens. `layer::use_popup_focus` moves it there, and the
//! `focus_trap` of `gpui_base` keeps it inside.

pub use ndekoui_core::popup::InteractionType;
use ndekoui_core::popup::{InitialFocus, initial_focus};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InitialFocusTarget {
    FirstTabbable,
    Popup,
    /// The control with this id.
    Element(String),
    Unchanged,
}

pub fn default_popup_focus(opened_with: Option<InteractionType>) -> InitialFocusTarget {
    match initial_focus(opened_with) {
        InitialFocus::Popup => InitialFocusTarget::Popup,
        InitialFocus::FirstTabbable => InitialFocusTarget::FirstTabbable,
    }
}
