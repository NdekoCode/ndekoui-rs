use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use leptos::prelude::*;

const ID_PREFIX: &str = "ndekoui-";

#[derive(Clone, Default)]
struct IdCounter(Arc<AtomicU64>);

impl IdCounter {
    fn next(&self) -> u64 {
        self.0.fetch_add(1, Ordering::Relaxed)
    }
}

static LOOSE_IDS: AtomicU64 = AtomicU64::new(0);

fn root_of(owner: Owner) -> Owner {
    let mut root = owner;
    while let Some(parent) = root.parent() {
        root = parent;
    }
    root
}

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

pub fn use_id() -> String {
    let number = next_number();
    format!("{ID_PREFIX}{number}")
}
