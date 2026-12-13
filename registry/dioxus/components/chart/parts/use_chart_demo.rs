use crate::components::hooks::use_autoplay::{
    Autoplay, AutoplayOptions, AutoplayStep, use_autoplay,
};
use crate::components::hooks::use_kept_height::{KeptBox, use_kept_height};

/// What every chart demo shares: the demonstration, and the box that keeps its tallest height so a
/// round never moves the page. The demonstration already stops when the keyboard brings focus in.
/// The piece's element takes both marks and hands its `onmounted` event to both.
pub fn use_chart_demo(steps: Vec<AutoplayStep>, options: AutoplayOptions) -> (Autoplay, KeptBox) {
    let demo = use_autoplay(steps, options);
    let kept = use_kept_height();
    (demo, kept)
}
