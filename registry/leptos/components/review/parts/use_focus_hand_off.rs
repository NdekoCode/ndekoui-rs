//! When a card turns into another view, the control a person just used is
//! gone and focus would fall to the page. If focus was inside the card, it
//! goes to the last element marked `data-hand-off` once the new view is in
//! place; a demonstration never had focus there, so it never moves it.

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, Node};

const HAND_OFF: &str = "[data-hand-off]";

/// The card's root and the mark that asks for a hand-off.
#[derive(Clone, Copy)]
pub struct FocusHandOff {
    /// Give it to the card's root `div`.
    pub root: NodeRef<Div>,
    is_pending: StoredValue<bool>,
}

impl FocusHandOff {
    /// Call it before the view changes: the next view takes the focus only
    /// when the card holds it now.
    pub fn mark_if_focus_inside(&self) {
        let Some(root) = self.root.get_untracked() else {
            return;
        };
        let active = document().active_element();
        let root_node: &Node = root.as_ref();
        let active_node: Option<&Node> = active.as_ref().map(|element| element.as_ref());
        let is_inside = root_node.contains(active_node);
        self.is_pending.set_value(is_inside);
    }
}

/// The last hand-off stop inside `root`.
fn last_stop_in(root: &HtmlElement) -> Option<HtmlElement> {
    let stops = root.query_selector_all(HAND_OFF).ok()?;
    let count = stops.length();
    let last = count.checked_sub(1)?;
    let stop = stops.item(last)?;
    stop.dyn_into::<HtmlElement>().ok()
}

/// Hands the focus to the new view each time `phase` changes, when the
/// card held it before.
pub fn use_focus_hand_off(phase: Signal<String>) -> FocusHandOff {
    let root = NodeRef::<Div>::new();
    let is_pending = StoredValue::new(false);
    // Effects run after the new view is drawn, and never on the server.
    Effect::new(move |_| {
        phase.track();
        let was_inside = is_pending.get_value();
        if !was_inside {
            return;
        }
        is_pending.set_value(false);
        let Some(element) = root.get_untracked() else {
            return;
        };
        let Some(stop) = last_stop_in(&element) else {
            return;
        };
        let _ = stop.focus();
    });
    FocusHandOff { root, is_pending }
}
