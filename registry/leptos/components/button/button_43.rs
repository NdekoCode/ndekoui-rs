use leptos::prelude::*;
use ndekoui_leptos::icons::ThumbsUpIcon;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonVariant};

const BASE_LIKES: i32 = 86;

/// An outline like button with its count behind a divider.
#[component]
pub fn Button43() -> impl IntoView {
    let is_liked = RwSignal::new(false);
    let own_like = move || i32::from(is_liked.get());
    let like_count = move || BASE_LIKES + own_like();
    let like_count_value = Signal::derive(move || f64::from(like_count()));
    let toggle_like = move |_| is_liked.update(|current| *current = !*current);
    view! {
        <Button
            variant=ButtonVariant::Outline
            class="py-0 pe-0"
            attr:aria-pressed=move || is_liked.get().to_string()
            on_click=toggle_like
        >
            <ThumbsUpIcon
                class="group-aria-pressed/button:text-primary-ink opacity-60 transition-[opacity,color] duration-150 group-aria-pressed/button:opacity-100"
            />
            "Like"
            <span
                class="hairline-l border-foreground/12 text-muted-foreground dark:border-foreground/15 ms-1 inline-flex h-full items-center px-3 text-xs font-medium tabular-nums"
            >
                <span class="flex" aria-hidden="true">
                    <MotionNumber value=like_count_value />
                </span>
                <span class="sr-only">{like_count} " likes"</span>
            </span>
        </Button>
    }
}
