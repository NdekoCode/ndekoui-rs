use dioxus::prelude::*;

pub const DEFAULT_HUE: &str = "var(--primary)";

const DEMO_HUES: [&str; 5] = [
    DEFAULT_HUE,
    "var(--series-2)",
    "var(--series-3)",
    "var(--series-4)",
    "var(--series-5)",
];

#[derive(Clone, Copy, PartialEq)]
pub struct HueCycle {
    index: Signal<usize>,
}

impl HueCycle {
    pub fn hue(&self) -> &'static str {
        let index = self.index;
        let current = index();
        let hue = DEMO_HUES.get(current);
        hue.copied().unwrap_or(DEFAULT_HUE)
    }

    pub fn next_hue(&self) {
        let mut index = self.index;
        let next = index() + 1;
        index.set(next % DEMO_HUES.len());
    }
}

pub fn use_hue_cycle() -> HueCycle {
    let index = use_signal(|| 0);
    HueCycle { index }
}
