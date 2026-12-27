use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::avatar::Avatar;

use super::model::Status;

const DOT: &str = "ring-card absolute right-0 bottom-0 size-2.5 rounded-full ring-2 transition-colors duration-200";

#[component]
pub fn Face(
    name: &'static str,
    status: Status,
    #[props(default = "size-8")] class: &'static str,
) -> Element {
    rsx! {
        span { class: "relative inline-flex shrink-0",
            Avatar { seed: name, class }
            span { class: cn(&[DOT, status.dot()]) }
        }
    }
}
