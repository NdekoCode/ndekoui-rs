use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, Node};

const HAND_OFF: &str = "[data-hand-off]";

#[derive(Clone, Copy)]
pub struct FocusHandOff {
    pub root: NodeRef<Div>,
    is_pending: StoredValue<bool>,
}

impl FocusHandOff {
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

fn last_stop_in(root: &HtmlElement) -> Option<HtmlElement> {
    let stops = root.query_selector_all(HAND_OFF).ok()?;
    let count = stops.length();
    let last = count.checked_sub(1)?;
    let stop = stops.item(last)?;
    stop.dyn_into::<HtmlElement>().ok()
}

pub fn use_focus_hand_off(phase: Signal<String>) -> FocusHandOff {
    let root = NodeRef::<Div>::new();
    let is_pending = StoredValue::new(false);
    Effect::new(move |_| {
        let _ = phase.get();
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
