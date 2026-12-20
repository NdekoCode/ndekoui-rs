use dioxus::prelude::*;

/// A background wears one hue: the brand unless it is told otherwise.
pub const DEFAULT_HUE: &str = "var(--primary)";

/// The brand first, then the series hues that differ from it.
const DEMO_HUES: [&str; 5] = [
    DEFAULT_HUE,
    "var(--series-2)",
    "var(--series-3)",
    "var(--series-4)",
    "var(--series-5)",
];

/// The hue of a demo, and the step to the next one, to show a background
/// in each hue it accepts.
#[derive(Clone, Copy, PartialEq)]
pub struct HueCycle {
    index: Signal<usize>,
}

impl HueCycle {
    /// The hue the demo wears now.
    pub fn hue(&self) -> &'static str {
        let index = self.index;
        let current = index();
        let hue = DEMO_HUES.get(current);
        hue.copied().unwrap_or(DEFAULT_HUE)
    }

    /// Steps to the next hue, and back to the brand after the last.
    pub fn next_hue(&self) {
        let mut index = self.index;
        let next = index() + 1;
        index.set(next % DEMO_HUES.len());
    }
}

/// `useHueCycle`: starts on the brand.
pub fn use_hue_cycle() -> HueCycle {
    let index = use_signal(|| 0);
    HueCycle { index }
}
