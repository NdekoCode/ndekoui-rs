use ndekoui_gpui::motion::{MeasuredElement, use_measured_size};
use ndekoui_gpui::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub struct PlotWidth {
    pub(crate) measured: MeasuredElement,
    fallback: f64,
}

impl PlotWidth {
    pub fn width(&self) -> f64 {
        let size = self.measured.size();
        let Some(size) = size else {
            return self.fallback;
        };
        size.width
    }
}

#[track_caller]
pub fn use_plot_width(window: &mut Window, cx: &mut App, fallback: f64) -> PlotWidth {
    let measured = use_measured_size(window, cx);
    PlotWidth { measured, fallback }
}
