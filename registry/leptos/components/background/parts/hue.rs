use leptos::prelude::*;

pub const DEFAULT_HUE: &str = "var(--primary)";

const DEMO_HUES: [&str; 5] = [
    DEFAULT_HUE,
    "var(--series-2)",
    "var(--series-3)",
    "var(--series-4)",
    "var(--series-5)",
];

#[derive(Clone, Copy)]
pub struct HueCycle {
    index: RwSignal<usize>,
}

impl HueCycle {
    pub fn hue(&self) -> &'static str {
        let index = self.index.get();
        let hue = DEMO_HUES.get(index);
        hue.copied().unwrap_or(DEFAULT_HUE)
    }

    pub fn next_hue(&self) {
        self.index.update(|index| {
            let next = *index + 1;
            *index = next % DEMO_HUES.len();
        });
    }
}

pub fn use_hue_cycle() -> HueCycle {
    let index = RwSignal::new(0);
    HueCycle { index }
}
