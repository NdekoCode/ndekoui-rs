use leptos::ev;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, Event, HtmlElement, Node};

fn listener_of(event: &Event) -> Option<HtmlElement> {
    let target = event.current_target()?;
    target.dyn_into::<HtmlElement>().ok()
}

fn element_target_of(event: &Event) -> Option<Element> {
    let target = event.target()?;
    target.dyn_into::<Element>().ok()
}

/// True for Escape pressed inside the element that listens. A list opened from a field is drawn
/// outside its panel, yet its keys still reach the panel: Escape there closes the list and nothing
/// else.
pub fn is_escape_inside(event: &ev::KeyboardEvent) -> bool {
    let Some(panel) = listener_of(event) else {
        return false;
    };
    let Some(target) = element_target_of(event) else {
        return false;
    };
    let target_node: &Node = &target;
    let is_inside = panel.contains(Some(target_node));
    let is_escape = event.key() == "Escape";
    is_escape && is_inside
}
