//! The live demo of `chat-motion`, as `app/kit/_demos/chat-live.tsx` draws
//! it in ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, PlusIcon};
use ndekoui_dioxus::use_id;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};

fn follow_key_of(is_following: bool) -> &'static str {
    if is_following {
        return "following";
    }
    "follow"
}

fn follow_label_of(is_following: bool) -> &'static str {
    if is_following {
        return "Following";
    }
    "Follow thread"
}

fn fold_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Hide the sources";
    }
    "Show the sources"
}

/// A follow button whose label swaps, and a list of sources that folds
/// open under its toggle.
#[component]
pub fn ChatMotionDemo() -> Element {
    let fold_id = use_id();
    let mut is_following = use_signal(|| false);
    let mut is_fold_open = use_signal(|| false);
    let following = is_following();
    let fold_open = is_fold_open();
    let follow_key = follow_key_of(following);
    let follow_label = follow_label_of(following);
    let fold_label = fold_label_of(fold_open);
    let is_plus_shown = !following;
    let toggle_follow = move |_| {
        let current = is_following();
        is_following.set(!current);
    };
    let toggle_fold = move |_| {
        let current = is_fold_open();
        is_fold_open.set(!current);
    };

    rsx! {
        div { class: "flex w-full max-w-xs flex-col items-center gap-5",
            Button {
                variant: ButtonVariant::Outline,
                aria_pressed: "{following}",
                onclick: toggle_follow,
                Swap { swap_key: follow_key,
                    span { class: "flex items-center gap-2",
                        if following {
                            CheckIcon {}
                        }
                        if is_plus_shown {
                            PlusIcon {}
                        }
                        "{follow_label}"
                    }
                }
            }
            div { class: "flex w-full flex-col items-center",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    aria_expanded: "{fold_open}",
                    aria_controls: "{fold_id}",
                    onclick: toggle_fold,
                    "{fold_label}"
                }
                Fold { open: fold_open, id: fold_id.clone(), class: "w-full",
                    ul { class: "text-muted-foreground flex flex-col gap-1 pt-2 text-[13px]",
                        li { "The API reference, pagination section" }
                        li { "The 2.4 entry of the changelog" }
                    }
                }
            }
        }
    }
}

/// Draws the demo on its tile and its full page.
pub fn render() -> Element {
    rsx! {
        ChatMotionDemo {}
    }
}
