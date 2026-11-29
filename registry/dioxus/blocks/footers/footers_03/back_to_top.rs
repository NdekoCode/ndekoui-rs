use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ArrowRightIcon;
use ndekoui_dioxus::use_prefers_reduced_motion;
use ndekoui_dioxus::window_scroll::scroll_window_to;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const TRAVEL: &str = "-rotate-90 transition-[translate] ease-(--ease-out-strong)";

const LEAVING_ARROW: &str =
    "duration-200 group-hover/button:-translate-y-full group-hover/button:duration-150";

const ARRIVING_ARROW: &str = "absolute inset-0 translate-y-full duration-150 group-hover/button:translate-y-0 group-hover/button:duration-200";

fn scroll_behavior_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "auto";
    }
    "smooth"
}

#[component]
pub fn BackToTop() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_class = cn(&[TRAVEL, LEAVING_ARROW, "size-3.5"]);
    let icon_class_2 = cn(&[TRAVEL, ARRIVING_ARROW, "size-3.5"]);
    let scroll_to_top = move |_| {
        let behavior = scroll_behavior_of(should_reduce_motion());
        scroll_window_to(0.0, behavior);
    };
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Sm,
            class: "text-muted-foreground",
            onclick: scroll_to_top,
            "Back to top"
            span {
                aria_hidden: "true",
                class: "relative flex size-3.5 overflow-hidden",
                ArrowRightIcon { class: icon_class }
                ArrowRightIcon { class: icon_class_2 }
            }
        }
    }
}
