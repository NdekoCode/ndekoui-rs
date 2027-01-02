use ndekoui_gpui::prelude::*;

const HUE_COUNT: usize = 5;

/// The hue changes at this pace.
const HUE_MS: u64 = 500;

pub fn default_hue() -> Hsla {
    theme().primary
}

/// The colour of a scene, which glides to the next one.
pub fn hue_look(hue: Hsla) -> Look {
    Look::new()
        .text_color(hue)
        .transition(Moves::COLORS, HUE_MS, Curve::Default)
}

fn demo_hues() -> [Hsla; HUE_COUNT] {
    let theme = theme();
    [
        theme.primary,
        theme.series_2,
        theme.series_3,
        theme.series_4,
        theme.series_5,
    ]
}

#[derive(Clone, Copy, PartialEq)]
pub struct HueCycle {
    index: Signal<usize>,
}

impl HueCycle {
    pub fn hue(&self) -> Hsla {
        let index = self.index.get();
        demo_hues()[index]
    }

    pub fn next_hue(&self) {
        let next = self.index.get() + 1;
        self.index.set(next % HUE_COUNT);
    }
}

#[track_caller]
pub fn use_hue_cycle(window: &mut Window, cx: &mut App) -> HueCycle {
    let index = use_signal(window, cx, || 0);
    HueCycle { index }
}
