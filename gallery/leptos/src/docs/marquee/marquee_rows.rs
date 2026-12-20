//! The two rows of topics of ndekoui's Marquee page, as
//! `app/docs/marquee/marquee-rows.tsx` draws them: they run opposite ways.

use leptos::prelude::*;

use crate::components::core::marquee::Marquee;

const FIRST_ROW: [&str; 7] = [
    "Design tokens",
    "Keyboard first",
    "Dark mode",
    "Empty states",
    "Release notes",
    "Onboarding",
    "Command menu",
];

const SECOND_ROW: [&str; 7] = [
    "Accessibility",
    "Motion",
    "Data tables",
    "Date pickers",
    "Forms",
    "Notifications",
    "Charts",
];

fn topic_chip(label: &'static str) -> impl IntoView {
    view! {
        <span class="bg-foreground/[0.05] text-foreground inline-flex h-7 shrink-0 items-center rounded-md px-2.5 text-[13px] font-medium whitespace-nowrap">
            {label}
        </span>
    }
}

#[component]
pub fn MarqueeRows() -> impl IntoView {
    view! {
        <div class="flex w-full flex-col gap-3 py-10">
            <Marquee gap=12.0 duration=36.0 class="py-1">
                {FIRST_ROW.map(topic_chip).collect_view()}
            </Marquee>
            <Marquee gap=12.0 duration=42.0 reverse=true class="py-1">
                {SECOND_ROW.map(topic_chip).collect_view()}
            </Marquee>
        </div>
    }
}
