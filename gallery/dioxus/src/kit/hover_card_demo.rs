//! The hover card demo, as `app/kit/_demos/overlays-demos.tsx` draws it in
//! ndekoui.

use dioxus::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};

const PERSON: &str = "Lena Fischer";

/// A teammate's name whose card shows who they are.
#[component]
pub fn HoverCardDemo() -> Element {
    rsx! {
        div { class: "text-muted-foreground text-[13px]",
            "Assigned to "
            HoverCard {
                HoverCardTrigger {
                    class: "text-foreground focus-visible:ring-ring/25 rounded-sm font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]",
                    href: "#lena-fischer",
                    "{PERSON}"
                }
                HoverCardContent { class: "flex flex-col gap-3",
                    div { class: "flex items-center gap-3",
                        Avatar { class: "size-10", seed: PERSON, aria_hidden: "true" }
                        div { class: "flex flex-col gap-0.5",
                            p { class: "text-sm font-medium", "{PERSON}" }
                            p { class: "text-muted-foreground text-xs", "Product designer" }
                        }
                    }
                    p { class: "text-muted-foreground",
                        "Leads the design system and the onboarding flow at Atlas Studio."
                    }
                }
            }
        }
    }
}

/// The demo, for its tile on the kit page.
pub fn render() -> Element {
    rsx! {
        HoverCardDemo {}
    }
}
