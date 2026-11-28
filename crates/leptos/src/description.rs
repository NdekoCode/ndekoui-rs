//! React Aria's `useDescription`: a text that describes a part to screen
//! readers, held in a hidden node at the end of the page's body that the
//! part names in `aria-describedby`. Parts that share a text share its
//! node, which leaves the page with the last of them.
//!
//! ```ignore
//! use ndekoui_leptos::description::use_description;
//!
//! let described_by = use_description(Signal::derive(|| "Click to start".to_string()));
//! view! { <div role="button" aria-describedby=described_by /> }
//! ```
//!
//! Ported from `react-aria` 3.53.1 (`useDescription`), Apache License 2.0,
//! Copyright 2019 Adobe. THIRD_PARTY_NOTICES.md holds the notice.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use leptos::prelude::*;
use web_sys::Element;

/// What a description node's id starts with.
const ID_PREFIX: &str = "react-aria-description-";

/// A description's node and the parts that use it.
struct DescriptionNode {
    element: Element,
    users: usize,
}

thread_local! {
    /// The number the next description node takes.
    static NEXT_NUMBER: Cell<u32> = const { Cell::new(0) };
    /// The description nodes on the page, by text.
    static NODES: RefCell<HashMap<String, DescriptionNode>> = RefCell::new(HashMap::new());
}

/// Makes the hidden node of `text` at the end of the body.
fn create_node(text: &str) -> Option<DescriptionNode> {
    let document = document();
    let element = document.create_element("div").ok()?;
    let number = NEXT_NUMBER.with(|next| next.replace(next.get() + 1));
    let id = format!("{ID_PREFIX}{number}");
    element.set_id(&id);
    let _ = element.set_attribute("style", "display: none;");
    element.set_text_content(Some(text));
    let body = document.body()?;
    let _ = body.append_child(&element);
    Some(DescriptionNode { element, users: 0 })
}

/// Counts one more user of `text`'s node, made if needed, and gives its id.
fn acquire(text: &str) -> Option<String> {
    NODES.with_borrow_mut(|nodes| {
        let exists = nodes.contains_key(text);
        if !exists {
            let node = create_node(text)?;
            nodes.insert(text.to_string(), node);
        }
        let node = nodes.get_mut(text)?;
        node.users += 1;
        Some(node.element.id())
    })
}

/// Counts one user of `text`'s node less, and takes the node off the page
/// with the last.
fn release(text: &str) {
    NODES.with_borrow_mut(|nodes| {
        let Some(node) = nodes.get_mut(text) else {
            return;
        };
        node.users -= 1;
        let is_unused = node.users == 0;
        if !is_unused {
            return;
        }
        node.element.remove();
        nodes.remove(text);
    });
}

/// Describes a part with `text`: the id of the text's hidden node, for the
/// part's `aria-describedby`, none while the text is empty.
pub fn use_description(text: Signal<String>) -> Signal<Option<String>> {
    let id = RwSignal::new(None::<String>);
    let held = StoredValue::new(None::<String>);
    Effect::new(move |_| {
        let current = text.get();
        let previous = held.try_update_value(Option::take).flatten();
        if let Some(previous) = previous {
            release(&previous);
        }
        let is_empty = current.is_empty();
        if is_empty {
            return;
        }
        let node_id = acquire(&current);
        if node_id.is_some() {
            id.set(node_id);
        }
        held.set_value(Some(current));
    });
    on_cleanup(move || {
        let previous = held.try_update_value(Option::take).flatten();
        if let Some(previous) = previous {
            release(&previous);
        }
    });
    Signal::derive(move || {
        let has_text = text.with(|text| !text.is_empty());
        if !has_text {
            return None;
        }
        id.get()
    })
}
