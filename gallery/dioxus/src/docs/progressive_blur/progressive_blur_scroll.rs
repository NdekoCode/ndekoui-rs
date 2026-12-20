//! The change log of ndekoui's Progressive Blur page, as
//! `app/docs/progressive-blur/progressive-blur-scroll.tsx` draws it.

use dioxus::prelude::*;

use crate::components::core::progressive_blur::{ProgressiveBlur, ProgressiveBlurDirection};

struct Release {
    version: &'static str,
    change: &'static str,
}

impl Release {
    const fn new(version: &'static str, change: &'static str) -> Self {
        Self { version, change }
    }
}

const RELEASES: [Release; 12] = [
    Release::new("2.14", "Pinned views in the sidebar"),
    Release::new("2.13", "Faster search across projects"),
    Release::new("2.12", "Bulk edit for due dates"),
    Release::new("2.11", "Comments on single cells"),
    Release::new("2.10", "Calendar sync every five minutes"),
    Release::new("2.9", "Keyboard shortcuts for labels"),
    Release::new("2.8", "Archived projects stay searchable"),
    Release::new("2.7", "Exports keep your filters"),
    Release::new("2.6", "Weekly digest by email"),
    Release::new("2.5", "Mentions in task descriptions"),
    Release::new("2.4", "Smaller downloads on mobile"),
    Release::new("2.3", "Dark theme for printed reports"),
];

const TOP_LEVELS: &[f64] = &[0.5, 1.0, 2.0, 4.0];

const BOTTOM_LEVELS: &[f64] = &[0.5, 1.0, 2.0, 4.0, 8.0, 16.0];

fn row_of(release: Release) -> Element {
    rsx! {
        li { class: "flex items-baseline gap-3 py-2 text-[13px]",
            span { class: "text-muted-foreground w-9 shrink-0 font-mono text-xs tabular-nums",
                {release.version}
            }
            span { class: "text-foreground",
                {release.change}
            }
        }
    }
}

#[component]
pub fn ProgressiveBlurScroll() -> Element {
    rsx! {
        div { class: "bg-card hairline-ring ring-border relative h-[300px] w-full max-w-xs overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            ul {
                tabindex: "0",
                "aria-label": "Change log",
                class: "focus-visible:ring-ring/25 h-full overflow-y-auto rounded-xl px-4 pt-10 pb-20 outline-none focus-visible:ring-[3px] focus-visible:ring-inset",
                for item in RELEASES {
                    {row_of(item)}
                }
            }
            ProgressiveBlur {
                direction: ProgressiveBlurDirection::Top,
                blur_levels: TOP_LEVELS,
                class: "pointer-events-none absolute inset-x-0 top-0 h-10",
            }
            ProgressiveBlur {
                direction: ProgressiveBlurDirection::Bottom,
                blur_levels: BOTTOM_LEVELS,
                class: "pointer-events-none absolute inset-x-0 bottom-0 h-20",
            }
        }
    }
}
