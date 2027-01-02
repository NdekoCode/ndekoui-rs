use ndekoui_gpui::frames::{BoxProbe, use_box};
use ndekoui_gpui::prelude::*;

/// Where the parts of the page the points gather around are drawn.
#[derive(Clone, Copy, PartialEq)]
pub struct Anchors {
    pub hero: BoxProbe,
    pub chat: BoxProbe,
    pub chat_card: BoxProbe,
    pub abilities: BoxProbe,
}

#[track_caller]
pub fn use_anchors(window: &mut Window, cx: &mut App) -> Anchors {
    Anchors {
        hero: use_box(window, cx),
        chat: use_box(window, cx),
        chat_card: use_box(window, cx),
        abilities: use_box(window, cx),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointShape {
    Sphere,
    Ring,
    Wave,
}

/// A shape the points take while a part of the page is in the middle of the window.
#[derive(Clone, Copy)]
pub struct PointStop {
    pub anchor: BoxProbe,
    /// The part of the anchor where the shape is whole, from its top, and where it starts to leave.
    pub at: f64,
    pub until: f64,
    pub shape: PointShape,
    pub centre_x: f64,
    pub centre_y: f64,
    /// 0 stays in the window, 1 scrolls with the page.
    pub follow: f64,
    pub size: f64,
    /// The box the shape goes around.
    pub wraps: Option<BoxProbe>,
}

pub fn point_stops(anchors: Anchors) -> [PointStop; 4] {
    [
        PointStop {
            anchor: anchors.hero,
            at: 0.5,
            until: 0.5,
            shape: PointShape::Sphere,
            centre_x: 0.5,
            centre_y: 0.5,
            follow: 0.45,
            size: 0.46,
            wraps: None,
        },
        PointStop {
            anchor: anchors.chat,
            at: 0.0,
            until: 0.0,
            shape: PointShape::Sphere,
            centre_x: 0.14,
            centre_y: 0.5,
            follow: 0.6,
            size: 0.24,
            wraps: None,
        },
        PointStop {
            anchor: anchors.chat,
            at: 0.55,
            until: 0.55,
            shape: PointShape::Ring,
            centre_x: 0.5,
            centre_y: 0.5,
            follow: 1.0,
            size: 0.3,
            wraps: Some(anchors.chat_card),
        },
        PointStop {
            anchor: anchors.abilities,
            at: 0.25,
            until: 0.85,
            shape: PointShape::Wave,
            centre_x: 0.5,
            centre_y: 0.76,
            follow: 0.0,
            size: 0.3,
            wraps: None,
        },
    ]
}
