//! The segments' demo, as `app/kit/_demos/ai-live.tsx` draws it in ndekoui.

use leptos::prelude::*;

use crate::components::ui::segments::{Segment, Segments};

/// `VIEWS`: the ways to show a list.
fn views() -> Vec<Segment> {
    vec![
        Segment::new("list", "List"),
        Segment::new("bars", "Bars"),
        Segment::new("change", "Change"),
    ]
}

/// A view switch: list, bars or change.
#[component]
pub fn SegmentsDemo() -> impl IntoView {
    let view = RwSignal::new("list".to_string());
    let change_view = move |next: String| view.set(next);

    view! { <Segments value=view segments=views() on_value_change=change_view label="View" /> }
}

/// The demo, for its tile on the kit page.
pub fn render() -> AnyView {
    view! { <SegmentsDemo /> }.into_any()
}
