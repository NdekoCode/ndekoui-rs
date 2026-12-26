use dioxus::prelude::*;

use crate::components::ui::segments::{Segment, Segments};

fn views() -> Vec<Segment> {
    vec![
        Segment::new("list", "List"),
        Segment::new("bars", "Bars"),
        Segment::new("change", "Change"),
    ]
}

#[component]
pub fn SegmentsDemo() -> Element {
    let mut view = use_signal(|| "list".to_string());
    let current = view();
    let change_view = move |next: String| view.set(next);

    rsx! {
        Segments {
            value: current,
            segments: views(),
            on_value_change: change_view,
            label: "View",
        }
    }
}

pub fn render() -> Element {
    rsx! {
        SegmentsDemo {}
    }
}
