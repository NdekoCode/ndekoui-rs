use dioxus::prelude::*;
use ndekoui_dioxus::icons::ClockIcon;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::chip::Chip;

use super::data::ISSUE;

/// A scheduled issue of the newsletter, floating, for the eye only.
#[component]
pub fn IssuePreview() -> Element {
    rsx! {
        div {
            "aria-hidden": "true",
            class: "bg-foreground/[0.025] rounded-2xl p-6 sm:p-8",
            div { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] motion-safe:animate-float flex flex-col gap-4 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04),0_12px_32px_-16px_rgb(0_0_0/0.14)]",
                div { class: "flex items-center gap-2.5",
                    Avatar {
                        class: "size-7",
                        seed: ISSUE.author.name,
                        role: "img",
                        aria_label: ISSUE.author.name,
                    }
                    div { class: "flex min-w-0 flex-col",
                        p { class: "truncate text-[13px] font-medium", "{ISSUE.publication}" }
                        p { class: "text-muted-foreground text-xs", "{ISSUE.number}" }
                    }
                }
                div { class: "flex flex-col gap-1.5",
                    p { class: "text-sm font-medium text-balance", "{ISSUE.subject}" }
                    p { class: "text-muted-foreground text-[13px] leading-relaxed",
                        "{ISSUE.excerpt}"
                    }
                }
                div { class: "flex items-center gap-2",
                    Chip { color: "var(--info)", "{ISSUE.status}" }
                    span { class: "text-muted-foreground inline-flex items-center gap-1 text-xs tabular-nums",
                        ClockIcon { class: "size-3.5" }
                        "{ISSUE.sends_at}"
                    }
                }
            }
        }
    }
}
