use ndekoui_leptos::motion::{MeasuredElement, MeasuredNode, use_measured_size};

#[derive(Clone, Copy)]
pub struct PlotWidth {
    measured: MeasuredElement,
    fallback: f64,
}

impl PlotWidth {
    pub fn node(&self) -> MeasuredNode {
        self.measured.node()
    }

    pub fn width(&self) -> f64 {
        let size = self.measured.size();
        let Some(size) = size else {
            return self.fallback;
        };
        size.width
    }
}

pub fn use_plot_width(fallback: f64) -> PlotWidth {
    let measured = use_measured_size();
    PlotWidth { measured, fallback }
}
