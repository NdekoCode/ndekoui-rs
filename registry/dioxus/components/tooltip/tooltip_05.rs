use dioxus::prelude::*;
use ndekoui_dioxus::icons::GlobeIcon;

use crate::components::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};

const LINK: &str = "text-primary-ink rounded-sm font-medium underline-offset-4 hover:underline focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25";

/// A link that previews a short notice led by an icon.
#[component]
pub fn Tooltip05() -> Element {
    rsx! {
        p { class: "text-muted-foreground text-[13px]",
            "Workspace data is stored in"
            {" "}
            HoverCard {
                HoverCardTrigger { href: "#", class: LINK, "Frankfurt" }
                HoverCardContent { class: "flex w-72 gap-3 p-3",
                    GlobeIcon { class: "text-muted-foreground mt-0.5 size-4 shrink-0" }
                    div { class: "flex flex-col gap-1",
                        p { class: "font-medium", "Data stays in the EU" }
                        p { class: "text-muted-foreground text-xs",
                            "Files, backups and logs are kept in Frankfurt and never copied outside the European Union."
                        }
                    }
                }
            }
            "."
        }
    }
}
