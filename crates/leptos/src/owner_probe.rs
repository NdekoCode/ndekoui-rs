use leptos::prelude::*;

#[derive(Clone, Copy)]
pub(crate) struct OwnerProbe(StoredValue<Option<Owner>>);

impl OwnerProbe {
    pub(crate) fn new() -> Self {
        Self(StoredValue::new(None))
    }

    pub(crate) fn keep(self) {
        let owner = Owner::current();
        self.0.set_value(owner);
    }

    pub(crate) fn read<T: Clone + 'static>(self) -> Option<T> {
        let owner = self.0.get_value();
        let owner = owner.expect("the probe was drawn");
        owner.with(use_context::<T>)
    }
}

pub(crate) fn start_owner() -> Owner {
    let owner = Owner::new();
    owner.set();
    owner
}
