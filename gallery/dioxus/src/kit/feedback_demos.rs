//! The demos of the feedback group, as `app/kit/_demos/feedback-demos.tsx`
//! draws them in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::skeleton::Skeleton;

/// A person's row and a block of text, while they load.
#[component]
pub fn SkeletonDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-4",
            div { class: "flex items-center gap-3",
                Skeleton { class: "size-10 rounded-full" }
                div { class: "flex flex-1 flex-col gap-2",
                    Skeleton { class: "h-3 w-3/4" }
                    Skeleton { class: "h-3 w-1/2" }
                }
            }
            Skeleton { class: "h-20 w-full rounded-xl" }
        }
    }
}
