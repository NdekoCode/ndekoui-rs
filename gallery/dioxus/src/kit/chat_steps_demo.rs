use dioxus::prelude::*;
use ndekoui_dioxus::icons::SearchIcon;

use crate::components::ui::chat_steps::{Steps, StepsContent, StepsItem, StepsTrigger};

#[component]
pub fn StepsDemo() -> Element {
    rsx! {
        Steps { class: "w-full max-w-xs",
            StepsTrigger {
                left_icon: rsx! {
                    SearchIcon {}
                },
                "Searched 3 sources"
            }
            StepsContent {
                StepsItem { "The API reference, pagination section" }
                StepsItem { "The 2.4 entry of the changelog" }
                StepsItem { "An issue about cursor pagination" }
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        StepsDemo {}
    }
}
