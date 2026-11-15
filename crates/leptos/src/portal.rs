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
//! The portal draws nothing on the server: its children appear once the page
//! runs, as React draws a portal only in the browser.

use leptos::mount::mount_to;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

use crate::id::use_id;

const DIV: &str = "div";
const ID: &str = "id";
const PORTAL_ATTRIBUTE: &str = "data-base-ui-portal";
const PRESENT: &str = "";

/// The node of the portal a part is drawn in, for a portal drawn inside it.
#[derive(Clone, Copy)]
struct PortalNode(StoredValue<HtmlElement, LocalStorage>);

/// Draws `children` in a node of their own at the end of `<body>`, or at
/// the end of the node of the portal it is drawn in.
#[component]
pub fn Portal(children: ChildrenFn) -> impl IntoView {
    let id = use_id();
    let parent = use_context::<PortalNode>();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let container = container_of(parent);
        let Some(container) = container else {
            return;
        };
        let Some(node) = portal_node(&id) else {
            return;
        };
        let _ = container.append_child(&node);
        let stored_node = StoredValue::new_local(node.clone());
        let children = children.clone();
        let mounted = mount_to(node, move || {
            provide_context(PortalNode(stored_node));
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
}

/// The element a portal's node goes into.
fn container_of(parent: Option<PortalNode>) -> Option<Element> {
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
