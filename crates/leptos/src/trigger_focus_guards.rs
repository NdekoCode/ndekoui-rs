//! The two hidden guards around a popup's trigger while the popup is open,
//! as Base UI 1.9.0's `useTriggerFocusGuards` for Menu and Popover.
//!
//! ```ignore
//! let guards = use_trigger_focus_guards(TriggerFocusGuardsOptions {
//!     trigger: menu.trigger.into(),
//!     positioner: menu.positioner.into(),
//!     content_guard: trap_before_guard.into(),
//!     on_close: Callback::new(move |event| close_for_focus_out(event)),
//! });
//! view! {
//!     <Show when=move || open.get()>
//!         <FocusGuard on_focus=guards.before_focus() node_ref=guards.before_node()/>
//!     </Show>
//!     <button>"Open"</button>
//!     <Show when=move || open.get()>
//!         <FocusGuard on_focus=guards.after_focus() node_ref=guards.after_node()/>
//!     </Show>
//! }
//! ```
//!
//! The Tab key reaching a guard from outside the popup closes the popup
//! and moves on to the element beside the trigger. Tab pressed on the
//! trigger itself enters the popup through its first guard instead.

use leptos::ev::FocusEvent;
use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::tabbable::CANDIDATE_SELECTOR;
use web_sys::{Element, HtmlElement, Node};

/// The attribute every focus guard carries.
const GUARD_ATTRIBUTE: &str = "data-base-ui-focus-guard";

use crate::focus_trap::{TabDirection, is_outside_event, tabbable_elements};

/// What a trigger's guards follow.
#[derive(Clone, Copy)]
pub struct TriggerFocusGuardsOptions {
    /// The popup's trigger, the anchor of the Tab order once a guard has
    /// left the page.
    pub trigger: Signal<Option<Element>, LocalStorage>,
    /// The popup's positioner: the Tab key never lands inside it from a
    /// guard.
    pub positioner: Signal<Option<Element>, LocalStorage>,
    /// The guard at the start of the popup's content, which the focus
    /// takes when Tab leaves the trigger forward.
    pub content_guard: Signal<Option<Element>, LocalStorage>,
    /// Closes the popup for the focus leaving it, with
    /// `OpenChangeReason::FocusOut`.
    pub on_close: Callback<FocusEvent>,
}

/// The guards of one trigger.
#[derive(Clone, Copy)]
pub struct TriggerFocusGuards {
    options: TriggerFocusGuardsOptions,
    before: NodeRef<Span>,
    after: NodeRef<Span>,
}

impl TriggerFocusGuards {
    /// Holds the guard before the trigger.
    pub fn before_node(&self) -> NodeRef<Span> {
        self.before
    }

    /// Holds the guard after the trigger.
    pub fn after_node(&self) -> NodeRef<Span> {
        self.after
    }

    /// The guard before the trigger, which counts as inside the popup, as
    /// Base UI's `beforeTriggerFocusGuardRef`.
    pub fn before_element(&self) -> Signal<Option<Element>, LocalStorage> {
        let node = self.before;
        Signal::derive_local(move || {
            let span = node.get()?;
            Some(span.into())
        })
    }

    /// The guard after the trigger, which the Tab key reaches from the
    /// popup's last element, as Base UI's `triggerFocusTargetRef`.
    pub fn after_element(&self) -> Signal<Option<Element>, LocalStorage> {
        let node = self.after;
        Signal::derive_local(move || {
            let span = node.get()?;
            Some(span.into())
        })
    }

    /// The focus reaching the guard before the trigger: Shift+Tab left the
    /// trigger, so the popup closes and the element before it takes the
    /// focus.
    pub fn before_focus(&self) -> Callback<FocusEvent> {
        let guards = *self;
        Callback::new(move |event: FocusEvent| {
            guards.close_and_focus(&event, TabDirection::Backward);
        })
    }

    /// The focus reaching the guard after the trigger: from the trigger it
    /// enters the popup, from the popup it closes the popup and moves on.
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

/// Sets up the guards of a popup's trigger.
pub fn use_trigger_focus_guards(options: TriggerFocusGuardsOptions) -> TriggerFocusGuards {
    TriggerFocusGuards {
        options,
        before: NodeRef::new(),
        after: NodeRef::new(),
    }
}

/// The element the Tab order starts from: the guard while it is in the
/// page, else the trigger.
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

/// The tabbable element the Tab key reaches from `reference` in the page's
/// order, skipping those inside `exclude`, or `reference` itself when none
/// is, as Base UI's `getTabbableNearElement`. Base UI looks after drawing
/// the closed popup, when its guards and the portal's have left the page;
/// Leptos draws the close later, so the guards still in the page are
/// skipped.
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

/// The elements of `container` that may take the focus, in the page's
/// order.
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

/// The position `offset` steps from `position` in `direction`, wrapping
/// around a list of `count`.
fn step(position: usize, offset: usize, direction: TabDirection, count: usize) -> usize {
    match direction {
        TabDirection::Forward => (position + offset) % count,
        TabDirection::Backward => (position + count - offset) % count,
    }
}

/// Whether `element` is a focus guard, which leaves the page as its
/// popup closes.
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
