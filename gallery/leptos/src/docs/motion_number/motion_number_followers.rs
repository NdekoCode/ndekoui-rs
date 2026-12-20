//! The followers of ndekoui's Motion Number page, as
//! `app/docs/motion-number/motion-number-followers.tsx` draws them: a compact
//! count that grows as the button follows someone.

use leptos::prelude::*;
use ndekoui_leptos::number_format::{Notation, NumberFormatOptions};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const FOLLOWERS_BEFORE: u32 = 999;

fn compact_format() -> NumberFormatOptions {
    NumberFormatOptions {
        notation: Notation::Compact,
        maximum_fraction_digits: Some(1),
        ..NumberFormatOptions::default()
    }
}

fn followers_of(is_following: bool) -> u32 {
    if is_following {
        return FOLLOWERS_BEFORE + 1;
    }
    FOLLOWERS_BEFORE
}

fn follower_word_of(count: u32) -> &'static str {
    if count == 1 {
        return "follower";
    }
    "followers"
}

fn button_variant_of(is_following: bool) -> ButtonVariant {
    if is_following {
        return ButtonVariant::Outline;
    }
    ButtonVariant::Default
}

fn button_label_of(is_following: bool) -> &'static str {
    if is_following {
        return "Following";
    }
    "Follow"
}

#[component]
pub fn MotionNumberFollowers() -> impl IntoView {
    let is_following = RwSignal::new(false);
    let followers = Memo::new(move |_| followers_of(is_following.get()));
    let value = Signal::derive(move || f64::from(followers.get()));
    let variant = Signal::derive(move || button_variant_of(is_following.get()));
    let toggle_follow = move |_| is_following.update(|current| *current = !*current);

    view! {
        <div class="bg-card hairline-ring ring-border flex w-full max-w-sm items-center gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <Avatar class="size-10" seed="Mira Okafor" />
            <div class="flex min-w-0 flex-1 flex-col">
                <span class="text-foreground truncate text-sm font-medium">"Mira Okafor"</span>
                <span class="text-muted-foreground flex items-baseline gap-1 text-xs">
                    <MotionNumber value=value format=compact_format() />
                    <span>{move || follower_word_of(followers.get())}</span>
                </span>
            </div>
            <Button variant=variant size=ButtonSize::Sm on_click=toggle_follow>
                {move || button_label_of(is_following.get())}
            </Button>
        </div>
    }
}
