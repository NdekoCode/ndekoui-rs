//! Base UI's portal for Leptos: draws its children at the end of `<body>`,
//! in a `<div data-base-ui-portal>` of their own, so a popup escapes the
//! overflow and the stacking of the page around its trigger. A portal drawn
//! inside another one goes inside that one's node, as Base UI's
//! `FloatingPortal` nests them, so a nested dialog stays above its parent.
//!
//! ```ignore
//! view! {
//!     <Portal>
//!         <div class="fixed inset-0">"Above the page"</div>
//!     </Portal>
//! }
//! ```
//!
//! While a non-modal popup drawn in it is open, the portal also draws, where
//! it stands, two hidden focus guards around a hidden element that owns its
//! node for assistive technology, as Base UI's `FloatingPortal` does: the
//! Tab key goes from the trigger into the popup and from the popup to the
//! element after the trigger, and the popup's elements leave the Tab order
//! while the focus is elsewhere. The popup's focus manager
//! (`crate::focus_trap`) finds its portal from the popup's element.
//!
//! The portal draws nothing on the server: its children appear once the page
//! runs, as React draws a portal only in the browser.

use std::cell::RefCell;

use leptos::ev::FocusEvent;
use leptos::html::Span;
use leptos::mount::mount_to;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

use crate::focus_trap::{
    FocusGuard, TabDirection, disable_focus_inside, enable_focus_inside, inside_guard,
    is_outside_event, tabbable_beside_focus,
};
use crate::id::use_id;
use crate::listener::{CAPTURE, Listener};

const DIV: &str = "div";
const ID: &str = "id";
const PORTAL_ATTRIBUTE: &str = "data-base-ui-portal";
const PORTAL_SELECTOR: &str = "[data-base-ui-portal]";
const PRESENT: &str = "";
const FOCUS_IN: &str = "focusin";
const FOCUS_OUT: &str = "focusout";
/// The style of the element that owns the portal's node, Base UI's
/// `ownerVisuallyHidden`.
const OWNER_STYLE: &str = "clip-path:inset(50%);position:fixed;top:0;left:0";

thread_local! {
    /// The portals in the page, by the id of their node, for the focus
    /// manager of the popup drawn in each.
    static LINKS: RefCell<Vec<(String, PortalLink)>> = const { RefCell::new(Vec::new()) };
}

/// What the focus manager of a popup tells the portal it is drawn in, as
/// Base UI's `setFocusManagerState` does.
#[derive(Clone, Copy)]
pub(crate) struct FocusManagerState {
    /// Whether the popup keeps the focus: the portal draws its guards only
    /// for a popup that does not.
    pub(crate) modal: bool,
    /// Whether the popup closes when the Tab key leaves it.
    pub(crate) close_on_focus_out: bool,
    /// Whether the popup is open.
    pub(crate) open: Signal<bool>,
    /// The popup's element, whose guards the portal's guards lead to.
    pub(crate) popup: Signal<Option<Element>, LocalStorage>,
    /// The popup's trigger, beside which the Tab key goes on.
    pub(crate) trigger: Signal<Option<Element>, LocalStorage>,
    /// Closes the popup when the focus leaves it.
    pub(crate) on_focus_out: Option<Callback<FocusEvent>>,
}

/// What a portal shares with the focus manager of the popup drawn in it,
/// as Base UI's `PortalContext`.
#[derive(Clone, Copy)]
pub(crate) struct PortalLink {
    /// The portal's node, once it is in the page.
    pub(crate) node: RwSignal<Option<HtmlElement>, LocalStorage>,
    /// The guard drawn before the portal's place.
    pub(crate) before_outside: NodeRef<Span>,
    /// The guard drawn after the portal's place.
    pub(crate) after_outside: NodeRef<Span>,
    /// The focus manager of the popup drawn in the portal, while it has one.
    pub(crate) focus_manager: RwSignal<Option<FocusManagerState>, LocalStorage>,
    /// Whether the elements of the node are out of the Tab order.
    focus_inside_disabled: StoredValue<bool>,
}

impl PortalLink {
    fn new() -> Self {
        Self {
            node: RwSignal::new_local(None),
            before_outside: NodeRef::new(),
            after_outside: NodeRef::new(),
            focus_manager: RwSignal::new_local(None),
            focus_inside_disabled: StoredValue::new(false),
        }
    }

    /// Whether the focus manager of the popup keeps the focus, as Base UI
    /// reads `focusManagerState?.modal`.
    fn is_modal(&self) -> bool {
        let state = self.focus_manager.get();
        state.is_some_and(|state| state.modal)
    }

    /// Whether the guards are drawn: while a non-modal popup is open in the
    /// node.
    fn draws_guards(&self) -> bool {
        let state = self.focus_manager.get();
        let Some(state) = state else {
            return false;
        };
        if state.modal {
            return false;
        }
        let is_open = state.open.get();
        let has_node = self.node.with(Option::is_some);
        is_open && has_node
    }

    fn trigger(&self) -> Option<Element> {
        let state = self.focus_manager.get_untracked()?;
        state.trigger.get_untracked()
    }

    fn popup(&self) -> Option<Element> {
        let state = self.focus_manager.get_untracked()?;
        state.popup.get_untracked()
    }

    /// The `on_focus` of the guard before the portal's place: from outside
    /// the node, the focus goes into the popup; from the popup, it goes to
    /// the element before the guard.
    fn before_outside_focused(&self, event: &FocusEvent) {
        let Some(node) = self.node.get_untracked() else {
            return;
        };
        let from_outside = is_outside_event(event, &node);
        if from_outside {
            let popup = self.popup();
            let guard = popup.and_then(|popup| inside_guard(&popup, TabDirection::Backward));
            focus(guard);
            return;
        }
        let trigger = self.trigger();
        let previous = tabbable_beside_focus(TabDirection::Backward, trigger.as_ref());
        focus(previous);
    }

    /// The `on_focus` of the guard after the portal's place: from outside
    /// the node, the focus goes into the popup; from the popup, it goes to
    /// the element after the guard, and the popup closes.
    fn after_outside_focused(&self, event: &FocusEvent) {
        let Some(node) = self.node.get_untracked() else {
            return;
        };
        let from_outside = is_outside_event(event, &node);
        if from_outside {
            let popup = self.popup();
            let guard = popup.and_then(|popup| inside_guard(&popup, TabDirection::Forward));
            focus(guard);
            return;
        }
        let trigger = self.trigger();
        let next = tabbable_beside_focus(TabDirection::Forward, trigger.as_ref());
        focus(next);
        let state = self.focus_manager.get_untracked();
        let Some(state) = state else {
            return;
        };
        if !state.close_on_focus_out {
            return;
        }
        let Some(on_focus_out) = state.on_focus_out else {
            return;
        };
        on_focus_out.run(event.clone());
    }

    /// Takes the node's elements out of the Tab order once the focus leaves
    /// it, and puts them back once the focus comes in, as Base UI's portal
    /// does for a non-modal popup.
    fn focus_moved(&self, event: &FocusEvent) {
        let Some(node) = self.node.get_untracked() else {
            return;
        };
        let has_related = event.related_target().is_some();
        if !has_related {
            return;
        }
        let crosses_node = is_outside_event(event, &node);
        if !crosses_node {
            return;
        }
        let is_focus_in = event.type_() == FOCUS_IN;
        if is_focus_in {
            self.enable_focus_inside(&node);
            return;
        }
        disable_focus_inside(&node);
        self.focus_inside_disabled.set_value(true);
    }

    fn enable_focus_inside(&self, node: &HtmlElement) {
        let is_disabled = self.focus_inside_disabled.get_value();
        if !is_disabled {
            return;
        }
        enable_focus_inside(node);
        self.focus_inside_disabled.set_value(false);
    }
}

/// The portal a popup is drawn in, found from its element, as Base UI's
/// focus manager reads `usePortalContext`.
pub(crate) fn portal_link_of(element: &Element) -> Option<PortalLink> {
    let node = element.closest(PORTAL_SELECTOR).ok().flatten()?;
    let id = node.id();
    LINKS.with_borrow(|links| {
        let found = links.iter().find(|(link_id, _)| *link_id == id);
        found.map(|(_, link)| *link)
    })
}

fn register(id: &str, link: PortalLink) {
    LINKS.with_borrow_mut(|links| {
        let entry = (id.to_string(), link);
        links.push(entry);
    });
}

fn unregister(id: &str) {
    LINKS.with_borrow_mut(|links| {
        links.retain(|(link_id, _)| link_id != id);
    });
}

fn focus(element: Option<HtmlElement>) {
    let Some(element) = element else {
        return;
    };
    let _ = element.focus();
}

/// The node of the portal a part is drawn in, for a portal drawn inside it.
#[derive(Clone, Copy)]
struct PortalNode(StoredValue<HtmlElement, LocalStorage>);

/// Draws `children` in a node of their own at the end of `<body>`, or at
/// the end of the node of the portal it is drawn in, or at the end of
/// `container` when one is given.
#[component]
pub fn Portal(
    /// The role of the hidden element that owns the node while a non-modal
    /// popup is open, as Base UI's `portalOwnerRole`.
    #[prop(optional)]
    owner_role: Option<&'static str>,
    /// The element the node goes into, as Base UI's `container`: the
    /// portal waits for it to be in the page.
    #[prop(optional)]
    container: Option<Signal<Option<Element>, LocalStorage>>,
    children: ChildrenFn,
) -> impl IntoView {
    let id = use_id();
    let parent = use_context::<PortalNode>();
    let link = PortalLink::new();
    let node_id = id.clone();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let container = container_of(parent, container);
        let Some(container) = container else {
            return;
        };
        let Some(node) = portal_node(&id) else {
            return;
        };
        let _ = container.append_child(&node);
        register(&id, link);
        link.node.set(Some(node.clone()));
        let registered_id = id.clone();
        Owner::on_cleanup(move || {
            unregister(&registered_id);
            let _ = link.node.try_set(None);
        });
        let stored_node = StoredValue::new_local(node.clone());
        let children = children.clone();
        let mounted = mount_to(node, move || {
            provide_context(PortalNode(stored_node));
            // The focus manager of a popup drawn here knows its portal as
            // it is created, before the popup's element is in the page.
            provide_context(link);
            // Read without tracking, so a signal the children read never
            // draws the portal again.
            untrack(|| children())
        });
        // Owned by this run of the effect: the children leave the page,
        // then their node, when the portal goes away.
        let mounted = StoredValue::new_local(Some(mounted));
        Owner::on_cleanup(move || {
            let _ = mounted.try_update_value(|mounted| {
                mounted.take();
            });
            let _ = stored_node.try_with_value(|node| node.remove());
        });
    });
    follow_focus(link);
    let draws_guards = move || link.draws_guards();
    let before_focused = Callback::new(move |event: FocusEvent| {
        link.before_outside_focused(&event);
    });
    let after_focused = Callback::new(move |event: FocusEvent| {
        link.after_outside_focused(&event);
    });
    view! {
        <Show when=draws_guards>
            <FocusGuard outside=true node_ref=link.before_outside on_focus=before_focused/>
            <span role=owner_role aria-owns=node_id.clone() style=OWNER_STYLE></span>
            <FocusGuard outside=true node_ref=link.after_outside on_focus=after_focused/>
        </Show>
    }
}

/// Listens to the focus crossing the node while no modal popup is drawn in
/// it, and gives the node's elements their tab index back as a popup opens,
/// before its focus manager moves the focus in.
fn follow_focus(link: PortalLink) {
    let listeners = StoredValue::new_local(Vec::<Listener>::new());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let node = link.node.get();
        let is_modal = link.is_modal();
        listeners.update_value(Vec::clear);
        let Some(node) = node else {
            return;
        };
        if is_modal {
            return;
        }
        let focus_in = Listener::new(&node, FOCUS_IN, CAPTURE, move |event| {
            let Ok(event) = event.dyn_into::<FocusEvent>() else {
                return;
            };
            link.focus_moved(&event);
        });
        let focus_out = Listener::new(&node, FOCUS_OUT, CAPTURE, move |event| {
            let Ok(event) = event.dyn_into::<FocusEvent>() else {
                return;
            };
            link.focus_moved(&event);
        });
        listeners.set_value(vec![focus_in, focus_out]);
    });
    on_cleanup(move || {
        let _ = listeners.try_update_value(Vec::clear);
    });
    Effect::new(move |_| {
        let state = link.focus_manager.get();
        let node = link.node.get();
        let is_open = state.is_some_and(|state| state.open.get());
        if !is_open {
            return;
        }
        let Some(node) = node else {
            return;
        };
        link.enable_focus_inside(&node);
    });
}

/// The element a portal's node goes into: the chosen container once it is
/// in the page, else the node of the portal around it, else `<body>`.
fn container_of(
    parent: Option<PortalNode>,
    chosen: Option<Signal<Option<Element>, LocalStorage>>,
) -> Option<Element> {
    if let Some(chosen) = chosen {
        return chosen.get();
    }
    if let Some(parent) = parent {
        let node = parent.0.try_get_value()?;
        return Some(node.into());
    }
    let body = document().body()?;
    Some(body.into())
}

fn portal_node(id: &str) -> Option<HtmlElement> {
    let created = document().create_element(DIV).ok()?;
    let _ = created.set_attribute(ID, id);
    let _ = created.set_attribute(PORTAL_ATTRIBUTE, PRESENT);
    let node = created.unchecked_into::<HtmlElement>();
    Some(node)
}
