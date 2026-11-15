//! Ids for the parts that tie elements together, such as a label and its
//! field: React's `useId`, as Base UI uses it.
//!
//! ```ignore
//! use ndekoui_dioxus::use_id;
//!
//! let description_id = use_id();
//! ```

use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::provide_root_context;
use dioxus::prelude::*;

/// What each id starts with.
const ID_PREFIX: &str = "ndekoui-";

/// Counts the ids given in one app. It lives on the root scope, so each page
/// the server renders starts again from 0, as the browser does when it
/// hydrates that page.
#[derive(Clone, Default)]
struct IdCounter(Rc<Cell<u64>>);

impl IdCounter {
    fn next(&self) -> u64 {
        let number = self.0.get();
        let following = number + 1;
        self.0.set(following);
        number
    }
}

/// The counter of the app, made on its root scope at the app's first id.
fn root_counter() -> IdCounter {
    let existing = try_consume_context::<IdCounter>();
    existing.unwrap_or_else(|| provide_root_context(IdCounter::default()))
}

/// An id no other part of the page has, for a part that ties elements
/// together. The ids follow the order in which the parts are created, so
/// the server and the browser give a part the same id when they render the
/// same components in the same order, as hydration does. It is a hook: the
/// part keeps its id for its whole life.
pub fn use_id() -> String {
    use_hook(|| {
        let counter = root_counter();
        let number = counter.next();
        format!("{ID_PREFIX}{number}")
    })
}
