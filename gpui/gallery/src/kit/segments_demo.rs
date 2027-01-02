use ndekoui_gpui::prelude::*;

use crate::components::ui::segments::{Segment, Segments};

fn views() -> Vec<Segment> {
    vec![
        Segment::new("list", "List"),
        Segment::new("bars", "Bars"),
        Segment::new("change", "Change"),
    ]
}

pub struct SegmentsDemo {
    key: Key,
}

component!(SegmentsDemo);
ndekoui_gpui::default_new!(SegmentsDemo);

#[allow(dead_code)]
impl SegmentsDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SegmentsDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = use_signal(window, cx, || "list".to_string());
        let current = view();
        let change_view = move |next: String| view.set(next);

        Segments::new()
            .value(current)
            .segments(views())
            .on_value_change(change_view)
            .label("View")
    }
}
