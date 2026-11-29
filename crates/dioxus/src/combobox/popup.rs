//! The combobox's portal, positioner, popup, list and empty state, as Base
//! UI's `Combobox.Portal`, `Combobox.Positioner`, `Combobox.Popup`,
//! `Combobox.List` and `Combobox.Empty`.

use dioxus::prelude::*;
use ndekoui_core::popup::{InteractionType, OpenChangeReason, closed_attribute, open_attribute};

use super::{Combobox, ItemLabel, TRUE, pointer_interaction, use_combobox};
use crate::button::presence;
use crate::focus_trap::{
    FocusGuard, FocusOnOpen, FocusTrapOptions, InitialFocusTarget, use_focus_trap,
};
use crate::internal_backdrop::InternalBackdrop;
use crate::portal::Portal;
use crate::position::{
    Align, AnchorPosition, DROPDOWN_COLLISION_AVOIDANCE, PositionerOptions, Side,
    use_anchor_position,
};
use crate::scroll_lock::use_scroll_lock;

const PRESENTATION: &str = "presentation";
const DIALOG: &str = "dialog";
const LISTBOX: &str = "listbox";
const STATUS: &str = "status";
const POLITE: &str = "polite";
const PRESENT: &str = "";
const NONE: &str = "none";
const BUTTON: &str = "button";
const DISMISS: &str = "Dismiss";
const MOUSE: &str = "mouse";
const VISUALLY_HIDDEN: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:-1px;position:fixed;top:0;left:0";

/// What the positioner tells the popup and the input inside it.
#[derive(Clone, Copy)]
pub(super) struct Placement {
    anchored: AnchorPosition,
}

/// A hidden button that closes the list, for a screen reader, as Base
/// UI's dismiss buttons around the popup.
#[component]
pub(super) fn DismissButton(id: String) -> Element {
    let combobox = use_combobox().combobox;
    let click = move |_event: MouseEvent| {
        combobox.set_open(
            false,
            OpenChangeReason::ClosePress,
            pointer_interaction(MOUSE),
            false,
        );
    };
    rsx! {
        span {
            id,
            role: BUTTON,
            "aria-label": DISMISS,
            style: VISUALLY_HIDDEN,
            onclick: click,
        }
    }
}
