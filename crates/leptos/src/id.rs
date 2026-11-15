//! Ids for the parts that tie elements together, such as a label and its
//! field: React's `useId`, as Base UI uses it.
//!
//! ```ignore
//! use ndekoui_leptos::use_id;
//!
//! let description_id = use_id();
//! ```

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use leptos::prelude::*;

/// What each id starts with.
const ID_PREFIX: &str = "ndekoui-";

/// Counts the ids given in one tree of owners. It lives on the tree's root,
/// so each page the server renders starts again from 0, as the browser does
/// when it hydrates that page.
#[derive(Clone, Default)]
struct IdCounter(Arc<AtomicU64>);

impl IdCounter {
    fn next(&self) -> u64 {
        self.0.fetch_add(1, Ordering::Relaxed)
    }
}

/// Counts the ids given outside any owner.
static LOOSE_IDS: AtomicU64 = AtomicU64::new(0);

/// The owner every other owner of `owner`'s tree descends from.
fn root_of(owner: Owner) -> Owner {
    let mut root = owner;
    while let Some(parent) = root.parent() {
        root = parent;
    }
    root
}

/// The counter of `owner`'s tree, made on its root at the tree's first id.
fn counter_of(owner: Owner) -> IdCounter {
    let root = root_of(owner);
    root.with(|| {
        let existing = use_context::<IdCounter>();
        existing.unwrap_or_else(|| {
            let counter = IdCounter::default();
            provide_context(counter.clone());
            counter
        })
    })
}

fn next_number() -> u64 {
    let Some(owner) = Owner::current() else {
        return LOOSE_IDS.fetch_add(1, Ordering::Relaxed);
    };
    let counter = counter_of(owner);
    counter.next()
}

/// An id no other part of the page has, for a part that ties elements
/// together. The ids follow the order in which the parts are created, so
/// the server and the browser give a part the same id when they render the
/// same components in the same order, as hydration does. Call it once in a
/// component's body.
pub fn use_id() -> String {
    let number = next_number();
    format!("{ID_PREFIX}{number}")
}
