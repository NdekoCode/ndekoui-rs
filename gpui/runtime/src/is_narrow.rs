use gpui::{App, IntoElement, Window};
use ndekoui_core::is_narrow::is_narrow_at;

use crate::probe::probe;
use crate::state::{Signal, use_signal};

/// Whether a box is narrower than a width in rem.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NarrowBox {
    breakpoint_rem: f64,
    is_narrow: Signal<bool>,
}

impl NarrowBox {
    pub fn is_narrow(&self) -> bool {
        self.is_narrow.get()
    }

    /// Goes in the box to measure, as one of its children.
    pub fn probe(&self) -> impl IntoElement + use<> {
        let narrow = *self;
        probe(move |bounds, window, _| {
            let width = f64::from(bounds.size.width);
            let root_font_size = f64::from(window.rem_size());
            narrow.receive(width, root_font_size);
        })
    }

    fn receive(self, width: f64, root_font_size: f64) {
        let is_below = is_narrow_at(width, self.breakpoint_rem, root_font_size);
        let is_same = *self.is_narrow.peek() == is_below;
        if is_same {
            return;
        }
        self.is_narrow.set(is_below);
    }
}

#[track_caller]
pub fn use_is_narrow(window: &mut Window, cx: &mut App, breakpoint_rem: f64) -> NarrowBox {
    let is_narrow = use_signal(window, cx, || false);
    NarrowBox {
        breakpoint_rem,
        is_narrow,
    }
}
