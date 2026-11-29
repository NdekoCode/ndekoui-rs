//! A test helper for the parts that share a context with their children:
//! it keeps the owner the children are drawn in, and reads from it later,
//! as a part drawn after the root does (one inside a `move ||` closure, a
//! `Show` or a portal).
//!
//! ```ignore
//! let first = OwnerProbe::new();
//! let _view = view! { <Collapsible>{first.keep()}</Collapsible> };
//! let seen = first.read::<CollapsibleContext>();
//! ```

use leptos::prelude::*;

/// The owner a root's children were drawn in.
#[derive(Clone, Copy)]
pub(crate) struct OwnerProbe(StoredValue<Option<Owner>>);

impl OwnerProbe {
    /// A probe that has kept no owner yet.
    pub(crate) fn new() -> Self {
        Self(StoredValue::new(None))
    }

    /// Keeps the current owner. Call it where the children are drawn.
    pub(crate) fn keep(self) {
        let owner = Owner::current();
        self.0.set_value(owner);
    }

    /// The context of type `T` a part drawn later at the probe's place
    /// sees.
    pub(crate) fn read<T: Clone + 'static>(self) -> Option<T> {
        let owner = self.0.get_value();
        let owner = owner.expect("the probe was drawn");
        owner.with(use_context::<T>)
    }
}

/// Starts a tree of owners for one test, as a page does.
pub(crate) fn start_owner() -> Owner {
    let owner = Owner::new();
    owner.set();
    owner
}
