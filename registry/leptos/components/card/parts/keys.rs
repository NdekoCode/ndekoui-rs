//! The keys and presses the card demos answer.

use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, EventTarget, FocusEvent, HtmlElement, Node};

/// The controls inside a surface that answer presses of their own.
const CONTROLS: &str = "button, a, input";

const FOCUS_VISIBLE: &str = ":focus-visible";

const CARD: &str = "li";

/// The step an arrow key asks for along a row: -1 for Left, 1 for Right,
/// 0 for any other key.
pub fn side_step_of(key: &str) -> i32 {
    if key == "ArrowLeft" {
        return -1;
    }
    if key == "ArrowRight" {
        return 1;
    }
    0
}

/// True when a press landed on a control inside a surface that also
/// answers presses of its own.
pub fn is_on_control(target: Option<EventTarget>) -> bool {
    let Some(target) = target else {
        return false;
    };
    let Some(element) = target.dyn_ref::<Element>() else {
        return false;
    };
    let closest = element.closest(CONTROLS);
    let control = closest.ok().flatten();
    control.is_some()
}

fn is_focus_visible(target: Option<EventTarget>) -> bool {
    let Some(target) = target else {
        return false;
    };
    let Some(element) = target.dyn_ref::<Element>() else {
        return false;
    };
    let matched = element.matches(FOCUS_VISIBLE);
    matched.unwrap_or(false)
}

/// True when the focus came from an element inside the one that listens.
fn comes_from_inside(event: &FocusEvent) -> bool {
    let Some(current) = event.current_target() else {
        return false;
    };
    let Some(current) = current.dyn_ref::<Node>() else {
        return false;
    };
    let related = event.related_target();
    let related_node = related.as_ref().and_then(|target| target.dyn_ref::<Node>());
    current.contains(related_node)
}

/// True when the keyboard brings focus into an element from outside it,
/// not when focus moves within it.
pub fn is_keyboard_arrival(event: &FocusEvent) -> bool {
    let target = event.target();
    let is_keyboard_focus = is_focus_visible(target);
    let came_from_inside = comes_from_inside(event);
    is_keyboard_focus && !came_from_inside
}

/// A card that goes behind the others turns inert and would drop the focus
/// it holds. Before a deck turns from the keyboard, the group takes the
/// focus, so the next arrow key still reaches it.
pub fn hold_focus_outside_cards(group: &HtmlElement) {
    let Some(document) = group.owner_document() else {
        return;
    };
    let Some(focused) = document.active_element() else {
        return;
    };
    let closest = focused.closest(CARD);
    let Some(card) = closest.ok().flatten() else {
        return;
    };
    let card_node: &Node = card.as_ref();
    let holds_card = group.contains(Some(card_node));
    if holds_card {
        let _ = group.focus();
    }
}
