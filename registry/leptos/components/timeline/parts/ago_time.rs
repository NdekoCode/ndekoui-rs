use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::dates::{ago_label_of, stamp_label_of};
use crate::components::ui::timeline::TimelineDate;

/// How long ago `at` was, with the full time as its title.
#[component]
pub fn AgoTime(at: &'static str, #[prop(optional)] class: &'static str) -> impl IntoView {
    let title = stamp_label_of(at);
    let label = ago_label_of(at);
    let classes = cn(&["mb-0", class]);
    view! {
        <TimelineDate attr:datetime=at attr:title=title class=classes>
            {label}
        </TimelineDate>
    }
}
