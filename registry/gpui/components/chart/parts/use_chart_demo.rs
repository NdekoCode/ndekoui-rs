use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{
    Autoplay, AutoplayOptions, AutoplayStep, use_autoplay,
};
use crate::components::hooks::use_kept_height::{KeptBox, use_kept_height};

#[track_caller]
pub fn use_chart_demo(
    window: &mut Window,
    cx: &mut App,
    steps: Vec<AutoplayStep>,
    options: AutoplayOptions,
) -> (Autoplay, KeptBox) {
    let demo = use_autoplay(window, cx, steps, options);
    let kept = use_kept_height(window, cx);
    (demo, kept)
}
