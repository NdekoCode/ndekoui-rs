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
//! The portal draws nothing on the server: its children appear once the page
//! runs, as React draws a portal only in the browser.

use dioxus::prelude::*;

use crate::id::use_id;

/// The script that moves the portal's node, with the node's id in its slot.
const SCRIPT: &str = include_str!("portal.js");
/// Where the script takes the id of the portal's node.
const NODE_SLOT: &str = "__NODE__";

/// Draws `children` in a node of their own at the end of the page, or at
/// the end of the node of the portal it is drawn in.
#[component]
pub fn Portal(children: Element) -> Element {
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
    let source = SCRIPT.replace(NODE_SLOT, &id);
    let move_node = move |_| {
        document::eval(&source);
    };
    let anchor = String::new();
    rsx! {
        {anchor.clone()}
        div { id, "data-base-ui-portal": "", onmounted: move_node, {children} }
        {anchor}
    }
}
