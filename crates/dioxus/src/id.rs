use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::provide_root_context;
use dioxus::prelude::*;

const ID_PREFIX: &str = "ndekoui-";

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

fn root_counter() -> IdCounter {
    let existing = try_consume_context::<IdCounter>();
    existing.unwrap_or_else(|| provide_root_context(IdCounter::default()))
}

pub fn use_id() -> String {
    use_hook(|| {
        let counter = root_counter();
        let number = counter.next();
        format!("{ID_PREFIX}{number}")
    })
}
