use leptos::ev::FocusEvent;
use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::tabbable::CANDIDATE_SELECTOR;
use web_sys::{Element, HtmlElement, Node};

const GUARD_ATTRIBUTE: &str = "data-base-ui-focus-guard";

use crate::focus_trap::{TabDirection, is_outside_event, tabbable_elements};

#[derive(Clone, Copy)]
pub struct TriggerFocusGuardsOptions {
    pub trigger: Signal<Option<Element>, LocalStorage>,
    pub positioner: Signal<Option<Element>, LocalStorage>,
    pub content_guard: Signal<Option<Element>, LocalStorage>,
    pub on_close: Callback<FocusEvent>,
}

#[derive(Clone, Copy)]
pub struct TriggerFocusGuards {
    options: TriggerFocusGuardsOptions,
    before: NodeRef<Span>,
    after: NodeRef<Span>,
}

impl TriggerFocusGuards {
    pub fn before_node(&self) -> NodeRef<Span> {
        self.before
    }

    pub fn after_node(&self) -> NodeRef<Span> {
        self.after
    }

    pub fn before_element(&self) -> Signal<Option<Element>, LocalStorage> {
        let node = self.before;
        Signal::derive_local(move || {
            let span = node.get()?;
            Some(span.into())
        })
    }

    pub fn after_element(&self) -> Signal<Option<Element>, LocalStorage> {
        let node = self.after;
        Signal::derive_local(move || {
            let span = node.get()?;
            Some(span.into())
        })
    }

    pub fn before_focus(&self) -> Callback<FocusEvent> {
        let guards = *self;
        Callback::new(move |event: FocusEvent| {
            guards.close_and_focus(&event, TabDirection::Backward);
        })
    }

    pub fn after_focus(&self) -> Callback<FocusEvent> {
        let guards = *self;
        Callback::new(move |event: FocusEvent| {
            let positioner = guards.options.positioner.get_untracked();
            let comes_from_outside = positioner
                .as_ref()
                .is_some_and(|positioner| is_outside_event(&event, positioner));
            if !comes_from_outside {
                guards.close_and_focus(&event, TabDirection::Forward);
                return;
            }
            let content_guard = guards.options.content_guard.get_untracked();
            let content_guard =
                content_guard.and_then(|guard| guard.dyn_into::<HtmlElement>().ok());
            if let Some(content_guard) = content_guard {
                let _ = content_guard.focus();
            }
        })
    }

    fn close_and_focus(&self, event: &FocusEvent, direction: TabDirection) {
        let guard = event.current_target();
        let guard = guard.and_then(|guard| guard.dyn_into::<Element>().ok());
        self.options.on_close.run(event.clone());
        let is_connected = guard.as_ref().is_some_and(|guard| guard.is_connected());
        let trigger = self.options.trigger.get_untracked();
        let anchor = anchor_of(guard, trigger, is_connected);
        let Some(anchor) = anchor else {
            return;
        };
        let positioner = self.options.positioner.get_untracked();
        let target = tabbable_near(&anchor, direction, positioner.as_ref());
        if let Some(target) = target {
            let _ = target.focus();
        }
    }
}

pub fn use_trigger_focus_guards(options: TriggerFocusGuardsOptions) -> TriggerFocusGuards {
    TriggerFocusGuards {
        options,
        before: NodeRef::new(),
        after: NodeRef::new(),
    }
}

fn anchor_of(
    guard: Option<Element>,
    trigger: Option<Element>,
    is_connected: bool,
) -> Option<Element> {
    if is_connected {
        return guard;
    }
    trigger
}

fn tabbable_near(
    reference: &Element,
    direction: TabDirection,
    exclude: Option<&Element>,
) -> Option<HtmlElement> {
    let body = document().body()?;
    let candidates = candidates_in(&body);
    let reference_node: &Node = reference.as_ref();
    let position = candidates.iter().position(|candidate| {
        let candidate: &Node = candidate.as_ref();
        candidate.is_same_node(Some(reference_node))
    })?;
    let tabbable = tabbable_elements(&body);
    let count = candidates.len();
    for offset in 1..count {
        let index = step(position, offset, direction, count);
        let candidate = &candidates[index];
        let is_excluded = is_inside(exclude, candidate);
        if is_excluded {
            continue;
        }
        let is_guard = is_focus_guard(candidate);
        if is_guard {
            continue;
        }
        let is_tabbable = tabbable.contains(candidate);
        if is_tabbable {
            return Some(candidate.clone());
        }
    }
    Some(candidates[position].clone())
}

fn candidates_in(container: &Element) -> Vec<HtmlElement> {
    let Ok(found) = container.query_selector_all(CANDIDATE_SELECTOR) else {
        return Vec::new();
    };
    let mut elements = Vec::new();
    for index in 0..found.length() {
        let Some(node) = found.item(index) else {
            continue;
        };
        let Ok(element) = node.dyn_into::<HtmlElement>() else {
            continue;
        };
        elements.push(element);
    }
    elements
}

fn step(position: usize, offset: usize, direction: TabDirection, count: usize) -> usize {
    match direction {
        TabDirection::Forward => (position + offset) % count,
        TabDirection::Backward => (position + count - offset) % count,
    }
}

fn is_focus_guard(element: &HtmlElement) -> bool {
    element.has_attribute(GUARD_ATTRIBUTE)
}

fn is_inside(container: Option<&Element>, element: &HtmlElement) -> bool {
    let Some(container) = container else {
        return false;
    };
    let node: &Node = element.as_ref();
    container.contains(Some(node))
}
