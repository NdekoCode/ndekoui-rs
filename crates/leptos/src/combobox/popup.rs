//! The combobox's portal, positioner, popup, list and empty state.

use leptos::attribute_interceptor::AttributeInterceptor;
use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::popup::{InteractionType, OpenChangeReason, closed_attribute, open_attribute};
use web_sys::{Element, Event};

use super::input::DismissButton;
use super::{Combobox, ElementSignal, ItemLabel, TRUE, use_combobox};
use crate::button::presence;
use crate::focus_trap::{
    FocusGuard, FocusOnOpen, FocusTrapOptions, InitialFocusTarget, use_focus_trap,
};
use crate::internal_backdrop::InternalBackdrop;
use crate::menu::{NO_TRANSITION_STYLE, fills_viewport, holds, positioner_style};
use crate::motion::TransitionPresence;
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

/// Where the positioner placed the popup. An input drawn inside the
/// positioner learns from it that it stands inside the popup.
#[derive(Clone, Copy)]
pub(super) struct Placement {
    anchored: AnchorPosition,
}
