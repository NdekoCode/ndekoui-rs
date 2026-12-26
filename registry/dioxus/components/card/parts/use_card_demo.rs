use dioxus::prelude::*;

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
    pub fn autoplay_mark(&self) -> Option<String> {
        self.autoplay.mark()
    }

    pub fn kept_mark(&self) -> Option<String> {
        self.kept.mark()
    }

    pub fn on_mounted(&self, event: MountedEvent) {
        self.autoplay.on_mounted(event.clone());
        self.kept.on_mounted(event);
    }

    pub fn is_autoplaying(&self) -> bool {
        self.autoplay.is_autoplaying()
    }
}

pub fn use_card_demo(steps: Vec<AutoplayStep>, options: AutoplayOptions) -> CardDemo {
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    CardDemo { autoplay, kept }
}
