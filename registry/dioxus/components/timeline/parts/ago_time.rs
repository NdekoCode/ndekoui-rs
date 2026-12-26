use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::dates::{ago_label_of, stamp_label_of};
use crate::components::ui::timeline::TimelineDate;

#[component]
pub fn AgoTime(at: &'static str, #[props(default)] class: &'static str) -> Element {
    let title = stamp_label_of(at);
    let label = ago_label_of(at);
    let classes = cn(&["mb-0", class]);
    rsx! {
        TimelineDate { "datetime": at, title, class: classes, "{label}" }
    }
}
