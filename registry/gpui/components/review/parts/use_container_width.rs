use ndekoui_gpui::motion::{MeasuredElement, use_measured_size};
use ndekoui_gpui::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub struct WidthBox {
    measured: MeasuredElement,
    fallback: f64,
}

impl WidthBox {
    pub fn probe(&self) -> impl IntoElement + use<> {
        self.measured.probe()
    }
    pub fn width(&self) -> f64 {
        let size = self.measured.size();
        size.map_or(self.fallback, |size| size.width)
    }
}

#[track_caller]
pub fn use_container_width(window: &mut Window, cx: &mut App, fallback: f64) -> WidthBox {
    let measured = use_measured_size(window, cx);
    WidthBox { measured, fallback }
}
