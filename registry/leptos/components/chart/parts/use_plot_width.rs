use ndekoui_leptos::motion::{MeasuredElement, MeasuredNode, use_measured_size};

/// The width of a plot as it resizes, or `fallback` until it is measured: on the server and while
/// the page hydrates.
#[derive(Clone, Copy)]
pub struct PlotWidth {
    measured: MeasuredElement,
    fallback: f64,
}

impl PlotWidth {
    /// What the plot's `node_ref` takes.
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

/// The width of a plot as it resizes, for what depends on the room it has: how many labels fit,
/// how many marks, which way the bars run. Shapes do not need it: they are drawn in shares.
pub fn use_plot_width(fallback: f64) -> PlotWidth {
    let measured = use_measured_size();
    PlotWidth { measured, fallback }
}
