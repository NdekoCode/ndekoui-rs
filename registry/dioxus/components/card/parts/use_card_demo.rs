//! What every card demo shares: the demonstration, and the box that keeps
//! its tallest height so a round never moves the page.

use dioxus::prelude::*;

use crate::components::hooks::use_autoplay::{
    Autoplay, AutoplayOptions, AutoplayStep, use_autoplay,
};
use crate::components::hooks::use_kept_height::{KeptBox, use_kept_height};

/// The demonstration of a card and the box it keeps at its tallest height.
/// Write both marks on the card's root `div` and hand its `onmounted`
/// event to `on_mounted`.
#[derive(Clone, Copy)]
pub struct CardDemo {
    pub autoplay: Autoplay,
    pub kept: KeptBox,
}

impl CardDemo {
    /// The root's `data-ndekoui-autoplay` attribute.
    pub fn autoplay_mark(&self) -> Option<String> {
        self.autoplay.mark()
    }

    /// The root's `data-ndekoui-kept-height` attribute.
    pub fn kept_mark(&self) -> Option<String> {
        self.kept.mark()
    }

    /// Give it the root's `onmounted` event.
    pub fn on_mounted(&self, event: MountedEvent) {
        self.autoplay.on_mounted(event.clone());
        self.kept.on_mounted(event);
    }

    /// Whether the demonstration plays right now.
    pub fn is_autoplaying(&self) -> bool {
        self.autoplay.is_autoplaying()
    }
}

/// Plays the card's demonstration, and keeps the card's box at its
/// tallest height. Call it on every render.
pub fn use_card_demo(steps: Vec<AutoplayStep>, options: AutoplayOptions) -> CardDemo {
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    CardDemo { autoplay, kept }
}
