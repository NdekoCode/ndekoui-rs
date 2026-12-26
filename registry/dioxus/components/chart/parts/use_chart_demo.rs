use crate::components::hooks::use_autoplay::{
    Autoplay, AutoplayOptions, AutoplayStep, use_autoplay,
};
use crate::components::hooks::use_kept_height::{KeptBox, use_kept_height};

pub fn use_chart_demo(steps: Vec<AutoplayStep>, options: AutoplayOptions) -> (Autoplay, KeptBox) {
    let demo = use_autoplay(steps, options);
    let kept = use_kept_height();
    (demo, kept)
}
