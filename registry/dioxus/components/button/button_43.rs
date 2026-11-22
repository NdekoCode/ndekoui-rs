use dioxus::prelude::*;
use ndekoui_dioxus::icons::ThumbsUpIcon;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonVariant};

const BASE_LIKES: i32 = 86;

/// An outline like button with its count behind a divider.
#[component]
pub fn Button43() -> Element {
    let mut is_liked = use_signal(|| false);
    let own_like = i32::from(is_liked());
    let like_count = BASE_LIKES + own_like;
    let like_count_value = f64::from(like_count);
    let toggle_like = move |_| is_liked.toggle();
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            class: "py-0 pe-0",
            aria_pressed: "{is_liked()}",
            onclick: toggle_like,
            ThumbsUpIcon { class: "group-aria-pressed/button:text-primary-ink opacity-60 transition-[opacity,color] duration-150 group-aria-pressed/button:opacity-100" }
            "Like"
            span { class: "hairline-l border-foreground/12 text-muted-foreground dark:border-foreground/15 ms-1 inline-flex h-full items-center px-3 text-xs font-medium tabular-nums",
                span { class: "flex", aria_hidden: "true",
                    MotionNumber { value: like_count_value }
                }
                span { class: "sr-only",
                    "{like_count}"
                    " likes"
                }
            }
        }
    }
}
