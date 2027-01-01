use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{
    Autoplay, AutoplayOptions, AutoplayStep, use_autoplay,
};
use crate::components::hooks::use_kept_height::{KeptBox, use_kept_height};

#[derive(Clone, Copy)]
pub struct CardDemo {
    pub autoplay: Autoplay,
    pub kept: KeptBox,
}

impl CardDemo {
    pub fn is_autoplaying(&self) -> bool {
        self.autoplay.is_autoplaying()
    }
}

#[track_caller]
pub fn use_card_demo(
    window: &mut Window,
    cx: &mut App,
    steps: Vec<AutoplayStep>,
    options: AutoplayOptions,
) -> CardDemo {
    let autoplay = use_autoplay(window, cx, steps, options);
    let kept = use_kept_height(window, cx);
    CardDemo { autoplay, kept }
}
