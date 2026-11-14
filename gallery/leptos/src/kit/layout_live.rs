//! The live demos of the layout group, as `app/kit/_demos/layout-live.tsx`
//! draws them in ndekoui.

use leptos::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const SHORT_SUMMARY: &str = "Three pages ship with the redesign.";

const FULL_SUMMARY: &str = concat!(
    "Three pages ship with the redesign: pricing, docs and the changelog.",
    " ",
    "Pricing gets one plan per row, docs get a search that reads the whole site, and the changelog groups entries by month.",
);

fn summary_of(is_expanded: bool) -> &'static str {
    if is_expanded {
        return FULL_SUMMARY;
    }
    SHORT_SUMMARY
}

fn toggle_label_of(is_expanded: bool) -> &'static str {
    if is_expanded {
        return "Show less";
    }
    "Read the full summary"
}

/// A summary that grows to its full text and back, with the box around it
/// following its height.
#[component]
pub fn AnimatedSizeDemo() -> impl IntoView {
    let is_expanded = RwSignal::new(false);
    let summary = move || summary_of(is_expanded.get());
    let toggle_label = move || toggle_label_of(is_expanded.get());
    let toggle_summary = move |_| {
        let current = is_expanded.get();
        is_expanded.set(!current);
    };

    view! {
        <div class="flex w-full max-w-xs flex-col items-start gap-3">
            <AnimatedSize class="w-full">
                <p class="text-muted-foreground text-[13px] leading-relaxed">{summary}</p>
            </AnimatedSize>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=toggle_summary>
                {toggle_label}
            </Button>
        </div>
    }
}
