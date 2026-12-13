//! Base UI's portal for Dioxus: draws its children in a
//! `<div data-base-ui-portal>` of their own at the end of the page, so a
//! popup escapes the overflow and the stacking of the page around its
//! trigger. A portal drawn inside another one goes at the end of that one's
//! node, as Base UI's `FloatingPortal` nests them, so a nested dialog stays
//! above its parent.
//!
//! ```ignore
//! rsx! {
//!     Portal {
//!         div { class: "fixed inset-0", "Above the page" }
//!     }
//! }
//! ```
//!
//! Dioxus listens for events on the element it renders the app into, so the
//! node goes at the end of that element rather than of `<body>`: a press in
//! the portal still reaches its handlers, and it bubbles to the components
//! around the portal as a React portal's events do. Two empty text nodes
//! stay where the portal is drawn, so what Dioxus inserts next to the
//! portal lands there.
//!
//! While a non-modal popup drawn in it is open, the portal also draws, where
//! it stands, two hidden focus guards around a hidden element that owns its
//! node for assistive technology, as Base UI's `FloatingPortal` does: its
//! owner passes `guards: true` then. The popup's focus manager
//! (`crate::focus_trap`) finds them from the popup: the Tab key goes from
//! the trigger into the popup and from the popup to the element after the
//! trigger, and the popup's elements leave the Tab order while the focus is
//! elsewhere.
//!
//! The portal draws nothing on the server: its children appear once the page
//! runs, as React draws a portal only in the browser.

use dioxus::prelude::*;

use crate::focus_trap::FocusGuard;
use crate::id::use_id;

/// The script that moves the portal's node, with the node's id in its slot.
const SCRIPT: &str = include_str!("portal.js");
/// Where the script takes the id of the portal's node.
const NODE_SLOT: &str = "__NODE__";
/// Where the script takes the selector of the chosen container.
const CONTAINER_SLOT: &str = "__CONTAINER__";
/// The style of the element that owns the portal's node, Base UI's
/// `ownerVisuallyHidden`.
const OWNER_STYLE: &str = "clip-path:inset(50%);position:fixed;top:0;left:0";

/// Draws `children` in a node of their own at the end of the page, or at
/// the end of the node of the portal it is drawn in, or at the end of the
/// element `container` selects.
#[component]
pub fn Portal(
    /// Whether the portal draws its focus guards and the element that owns
    /// its node where it stands: while a non-modal popup drawn in it is
    /// open.
    #[props(default)]
    guards: bool,
    /// The role of the element that owns the node, as Base UI's
    /// `portalOwnerRole`.
    owner_role: Option<&'static str>,
    /// A selector of the element the node goes into, as Base UI's
    /// `container`: it must be in the page once the portal draws.
    container: Option<String>,
    children: Element,
) -> Element {
    let id = use_id();
    let mut is_mounted = use_signal(|| false);
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        is_mounted.set(true);
    });
    let has_mounted = is_mounted();
    if !has_mounted {
        return rsx! {};
    }
    let chosen = container.unwrap_or_default();
    let source = SCRIPT.replace(NODE_SLOT, &id);
    let source = source.replace(CONTAINER_SLOT, &chosen);
    let move_node = move |_| {
        document::eval(&source);
    };
    let anchor = String::new();
    let owned = id.clone();
    rsx! {
        {anchor.clone()}
        if guards {
            FocusGuard { outside: true }
            span { role: owner_role, "aria-owns": owned, style: OWNER_STYLE }
            FocusGuard { outside: true }
        }
        div { id, "data-base-ui-portal": "", onmounted: move_node, {children} }
        {anchor}
    }
}
