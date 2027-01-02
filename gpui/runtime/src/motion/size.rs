use gpui::{App, Bounds, IntoElement, Pixels, Point, Window};
use ndekoui_core::motion::MeasuredSize;

use super::carry::{Mover, watch};
use crate::state::{Signal, use_signal};

/// The size of an element, known from its second draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeasuredElement {
    size: Signal<Option<MeasuredSize>>,
}

impl MeasuredElement {
    pub fn size(&self) -> Option<MeasuredSize> {
        self.size.get()
    }

    /// Goes in the element to measure, as one of its children. `.carried(measured)` around the
    /// element counts its border too.
    pub fn probe(&self) -> impl IntoElement + use<> {
        watch(*self)
    }
}

impl Mover for MeasuredElement {
    fn placed(&self, bounds: Bounds<Pixels>, window: &mut Window, _: &mut App) -> Point<Pixels> {
        let measured = MeasuredSize {
            width: f64::from(bounds.size.width),
            height: f64::from(bounds.size.height),
        };
        let is_same = *self.size.peek() == Some(measured);
        if !is_same {
            self.size.set(Some(measured));
            window.request_animation_frame();
        }
        Point::default()
    }
}

#[track_caller]
pub fn use_measured_size(window: &mut Window, cx: &mut App) -> MeasuredElement {
    let size = use_signal(window, cx, || None);
    MeasuredElement { size }
}
