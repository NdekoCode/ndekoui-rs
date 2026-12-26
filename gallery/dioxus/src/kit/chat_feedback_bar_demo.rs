use dioxus::prelude::*;

use crate::components::ui::chat_feedback_bar::FeedbackBar;

#[component]
pub fn FeedbackBarDemo() -> Element {
    rsx! {
        FeedbackBar {}
    }
}

pub fn render() -> Element {
    rsx! {
        FeedbackBarDemo {}
    }
}
