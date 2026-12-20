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
const OWNER_STYLE: &str = "clip-path:inset(50%);position:fixed;top:0;left:0";

thread_local! {
    static LINKS: RefCell<Vec<(String, PortalLink)>> = const { RefCell::new(Vec::new()) };
}

#[derive(Clone, Copy)]
pub(crate) struct FocusManagerState {
    pub(crate) modal: bool,
    pub(crate) close_on_focus_out: bool,
    pub(crate) open: Signal<bool>,
    pub(crate) popup: Signal<Option<Element>, LocalStorage>,
    pub(crate) trigger: Signal<Option<Element>, LocalStorage>,
    pub(crate) on_focus_out: Option<Callback<FocusEvent>>,
}

#[derive(Clone, Copy)]
pub(crate) struct PortalLink {
    pub(crate) node: RwSignal<Option<HtmlElement>, LocalStorage>,
    pub(crate) before_outside: NodeRef<Span>,
    pub(crate) after_outside: NodeRef<Span>,
    pub(crate) focus_manager: RwSignal<Option<FocusManagerState>, LocalStorage>,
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

    fn is_modal(&self) -> bool {
        let state = self.focus_manager.get();
        state.is_some_and(|state| state.modal)
    }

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

#[derive(Clone, Copy)]
struct PortalNode(StoredValue<HtmlElement, LocalStorage>);

#[component]
pub fn Portal(
    #[prop(optional)] owner_role: Option<&'static str>,
    #[prop(optional)] container: Option<Signal<Option<Element>, LocalStorage>>,
    children: ChildrenFn,
) -> impl IntoView {
    let id = use_id();
    let parent = use_context::<PortalNode>();
    let link = PortalLink::new();
    let node_id = id.clone();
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
            provide_context(link);
            untrack(|| children())
        });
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

fn follow_focus(link: PortalLink) {
    let listeners = StoredValue::new_local(Vec::<Listener>::new());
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
