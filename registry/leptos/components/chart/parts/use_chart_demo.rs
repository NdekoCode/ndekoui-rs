use leptos::html::Div;

use crate::components::hooks::use_autoplay::{
    Autoplay, AutoplayOptions, AutoplayStep, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;

/// What every chart demo shares: the demonstration, and the box that keeps its tallest height so a
/// round never moves the page. The demonstration already stops when the keyboard brings focus in.
pub fn use_chart_demo(steps: Vec<AutoplayStep>, options: AutoplayOptions) -> Autoplay<Div> {
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    demo
}
