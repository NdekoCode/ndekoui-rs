use dioxus::prelude::*;

use crate::components::ui::chip::Chip;
use crate::components::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};

const LINK: &str = "inline-flex items-center gap-2 rounded-sm text-[13px] font-medium text-foreground underline-offset-4 hover:underline focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25";

struct Stat {
    label: &'static str,
    value: &'static str,
}

const STATS: [Stat; 3] = [
    Stat {
        label: "Code coverage",
        value: "94.3%",
    },
    Stat {
        label: "Last deploy",
        value: "Today at 15:42",
    },
    Stat {
        label: "Performance score",
        value: "98/100",
    },
];

/// A deployment link that previews its status and figures.
#[component]
pub fn Tooltip08() -> Element {
    rsx! {
        HoverCard {
            HoverCardTrigger { href: "#", class: LINK,
                span {
                    class: "bg-success size-2 rounded-full",
                    aria_hidden: "true",
                }
                "Production"
                span { class: "text-muted-foreground font-normal tabular-nums", "4f2a9c1" }
            }
            HoverCardContent { class: "w-56 p-3",
                dl { class: "grid gap-3 text-xs",
                    div { class: "grid justify-items-start gap-1",
                        dt { class: "text-muted-foreground", "Status" }
                        dd {
                            Chip { color: "var(--success)", "Completed" }
                        }
                    }
                    for stat in STATS.iter() {
                        div { key: "{stat.label}", class: "grid gap-0.5",
                            dt { class: "text-muted-foreground", "{stat.label}" }
                            dd { class: "font-medium tabular-nums", "{stat.value}" }
                        }
                    }
                }
            }
        }
    }
}
