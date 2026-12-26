use leptos::prelude::*;

use crate::components::ui::segments::{Segment, Segments};

fn views() -> Vec<Segment> {
    vec![
        Segment::new("list", "List"),
        Segment::new("bars", "Bars"),
        Segment::new("change", "Change"),
    ]
}

#[component]
pub fn SegmentsDemo() -> impl IntoView {
    let view = RwSignal::new("list".to_string());
    let change_view = move |next: String| view.set(next);

    view! { <Segments value=view segments=views() on_value_change=change_view label="View" /> }
}

pub fn render() -> AnyView {
    view! { <SegmentsDemo /> }.into_any()
}
