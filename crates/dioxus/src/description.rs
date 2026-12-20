use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use dioxus::document::Eval;
use dioxus::prelude::*;
use serde::Serialize;

const ID_PREFIX: &str = "react-aria-description-";

const SCRIPT: &str = r#"
for (;;) {
  const message = await dioxus.recv();
  if (message.kind === "remove") {
    document.getElementById(message.id)?.remove();
    continue;
  }
  const node = document.createElement("div");
  node.id = message.id;
  node.setAttribute("style", "display: none;");
  node.textContent = message.text;
  document.body.appendChild(node);
}
"#;

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum PageMessage<'a> {
    Create { id: &'a str, text: &'a str },
    Remove { id: &'a str },
}

struct DescriptionNode {
    id: String,
    users: usize,
}

thread_local! {
    static NEXT_NUMBER: Cell<u32> = const { Cell::new(0) };
    static NODES: RefCell<HashMap<String, DescriptionNode>> = RefCell::new(HashMap::new());
    static PAGE: RefCell<Option<Eval>> = const { RefCell::new(None) };
}

fn send(message: &PageMessage<'_>) {
    let existing = PAGE.with_borrow(|page| *page);
    let page = existing.unwrap_or_else(|| {
        let started = document::eval(SCRIPT);
        PAGE.with_borrow_mut(|page| *page = Some(started));
        started
    });
    let _ = page.send(message);
}

fn acquire(text: &str) -> String {
    let (id, is_new) = NODES.with_borrow_mut(|nodes| {
        let is_new = !nodes.contains_key(text);
        let node = nodes.entry(text.to_string()).or_insert_with(|| {
            let number = NEXT_NUMBER.with(Cell::get);
            let following = number + 1;
            NEXT_NUMBER.with(|next| next.set(following));
            let id = format!("{ID_PREFIX}{number}");
            DescriptionNode { id, users: 0 }
        });
        node.users += 1;
        (node.id.clone(), is_new)
    });
    if is_new {
        send(&PageMessage::Create { id: &id, text });
    }
    id
}

fn release(text: &str) {
    let removed = NODES.with_borrow_mut(|nodes| {
        let node = nodes.get_mut(text)?;
        node.users -= 1;
        let is_unused = node.users == 0;
        if !is_unused {
            return None;
        }
        nodes.remove(text)
    });
    if let Some(removed) = removed {
        send(&PageMessage::Remove { id: &removed.id });
    }
}

pub fn use_description(text: String) -> Option<String> {
    let mut id = use_signal(|| None::<String>);
    let mut held = use_hook(|| CopyValue::new(None::<String>));
    let mut current = use_signal(String::new);
    let is_same = *current.peek() == text;
    if !is_same {
        current.set(text.clone());
    }
    use_effect(move || {
        let text = current();
        let previous = held.write().take();
        if let Some(previous) = previous {
            release(&previous);
        }
        let is_empty = text.is_empty();
        if is_empty {
            id.set(None);
            return;
        }
        let node_id = acquire(&text);
        id.set(Some(node_id));
        held.set(Some(text));
    });
    use_drop(move || {
        let previous = held.write().take();
        if let Some(previous) = previous {
            release(&previous);
        }
    });
    let has_text = !text.is_empty();
    if !has_text {
        return None;
    }
    id()
}
