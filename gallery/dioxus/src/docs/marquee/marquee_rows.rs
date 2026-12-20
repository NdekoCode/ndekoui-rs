//! The two rows of topics of ndekoui's Marquee page, as
//! `app/docs/marquee/marquee-rows.tsx` draws them: they run opposite ways.

use dioxus::prelude::*;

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

fn topic_chip(label: &'static str) -> Element {
    rsx! {
        span {
            key: "{label}",
            class: "bg-foreground/[0.05] text-foreground inline-flex h-7 shrink-0 items-center rounded-md px-2.5 text-[13px] font-medium whitespace-nowrap",
            {label}
        }
    }
}

#[component]
pub fn MarqueeRows() -> Element {
    rsx! {
        div {
            class: "flex w-full flex-col gap-3 py-10",
            Marquee {
                gap: 12.0,
                duration: 36.0,
                class: "py-1",
                {FIRST_ROW.into_iter().map(topic_chip)}
            }
            Marquee {
                gap: 12.0,
                duration: 42.0,
                reverse: true,
                class: "py-1",
                {SECOND_ROW.into_iter().map(topic_chip)}
            }
        }
    }
}
