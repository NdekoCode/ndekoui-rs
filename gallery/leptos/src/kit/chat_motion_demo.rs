//! The live demo of `chat-motion`, as `app/kit/_demos/chat-live.tsx` draws
//! it in ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, PlusIcon};
use ndekoui_leptos::use_id;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};

fn follow_key_of(is_following: bool) -> String {
    if is_following {
        return "following".to_string();
    }
    "follow".to_string()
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
pub fn ChatMotionDemo() -> impl IntoView {
    let fold_id = use_id();
    let is_following = RwSignal::new(false);
    let is_fold_open = RwSignal::new(false);
    let follow_key = Signal::derive(move || follow_key_of(is_following.get()));
    let follow_label = move || follow_label_of(is_following.get());
    let fold_label = move || fold_label_of(is_fold_open.get());
    let is_following_text = move || is_following.get().to_string();
    let is_fold_open_text = move || is_fold_open.get().to_string();
    let check_icon = move || {
        let is_shown = is_following.get();
        is_shown.then(|| view! { <CheckIcon /> })
    };
    let plus_icon = move || {
        let is_shown = !is_following.get();
        is_shown.then(|| view! { <PlusIcon /> })
    };
    let toggle_follow = move |_| {
        let current = is_following.get();
        is_following.set(!current);
    };
    let toggle_fold = move |_| {
        let current = is_fold_open.get();
        is_fold_open.set(!current);
    };
    let fold_controls = fold_id.clone();

    view! {
        <div class="flex w-full max-w-xs flex-col items-center gap-5">
            <Button
                variant=ButtonVariant::Outline
                attr:aria-pressed=is_following_text
                on_click=toggle_follow
            >
                <Swap swap_key=follow_key>
                    <span class="flex items-center gap-2">
                        {check_icon}
                        {plus_icon}
                        {follow_label}
                    </span>
                </Swap>
            </Button>
            <div class="flex w-full flex-col items-center">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:aria-expanded=is_fold_open_text
                    attr:aria-controls=fold_controls
                    on_click=toggle_fold
                >
                    {fold_label}
                </Button>
                <Fold open=is_fold_open id=fold_id class="w-full">
                    <ul class="text-muted-foreground flex flex-col gap-1 pt-2 text-[13px]">
                        <li>"The API reference, pagination section"</li>
                        <li>"The 2.4 entry of the changelog"</li>
                    </ul>
                </Fold>
            </div>
        </div>
    }
}

/// Draws the demo on its tile and its full page.
pub fn render() -> AnyView {
    view! { <ChatMotionDemo /> }.into_any()
}
