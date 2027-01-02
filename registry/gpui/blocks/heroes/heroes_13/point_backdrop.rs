use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::Stage;

use super::point_field::PointField;
use super::point_stops::{Anchors, point_stops};

pub struct PointBackdrop {
    key: Key,
    anchors: Anchors,
}

component!(PointBackdrop);

impl PointBackdrop {
    #[track_caller]
    pub fn new(anchors: Anchors) -> Self {
        Self {
            key: Key::here(),
            anchors,
        }
    }
}

impl RenderOnce for PointBackdrop {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let stops = point_stops(self.anchors);
        let field = use_hook(window, cx, || CopyValue::new(PointField::new(stops)));
        Stage::new(field)
    }
}
