//! Which side of its anchor a popup goes to, and the box it hangs from.

use gpui::{App, Bounds, IntoElement, Pixels, Window};
pub use ndekoui_core::position::*;

use crate::layer::{Anchor as AnchorBox, anchor_probe};
use crate::state::use_signal;

/// An element that a popup hangs from in place of its trigger, with `.child(anchor.probe())`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor(AnchorBox);

impl Anchor {
    pub fn probe(&self) -> impl IntoElement + use<> {
        anchor_probe(self.0)
    }

    /// Where the element was drawn last, in the window.
    pub fn bounds(&self) -> Bounds<Pixels> {
        self.0.get()
    }
}

#[track_caller]
pub fn use_anchor(window: &mut Window, cx: &mut App) -> Anchor {
    let bounds = use_signal(window, cx, Bounds::default);
    Anchor(bounds)
}
