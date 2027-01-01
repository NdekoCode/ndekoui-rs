use gpui::{App, IntoElement, Pixels, Size, Window, px, size};

use crate::probe::probe;
use crate::state::{Signal, use_signal};

/// The tallest height a box had at its present width, so that the page below does not jump.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeptBox {
    tallest: Signal<Size<Pixels>>,
}

impl KeptBox {
    /// The `min_h` of the box.
    pub fn min_height(&self) -> Pixels {
        self.tallest.read().height
    }

    /// Goes in the box, as one of its children.
    pub fn probe(&self) -> impl IntoElement + use<> {
        let kept = *self;
        probe(move |bounds, _, _| kept.keep(bounds.size))
    }

    fn keep(self, measured: Size<Pixels>) {
        let tallest = *self.tallest.peek();
        let has_new_width = measured.width != tallest.width;
        let was_held = tallest.height > px(0.0);
        let is_measured_too_tall = has_new_width && was_held;
        if is_measured_too_tall {
            // The old minimum still applies to this measure: the next draw takes it again.
            let forgotten = size(measured.width, px(0.0));
            self.tallest.set(forgotten);
            return;
        }
        let is_taller = measured.height > tallest.height;
        if is_taller {
            self.tallest.set(measured);
        }
    }
}

#[track_caller]
pub fn use_kept_height(window: &mut Window, cx: &mut App) -> KeptBox {
    let tallest = use_signal(window, cx, Size::default);
    KeptBox { tallest }
}
