//! The hovered tabs of ndekoui's Animated Background page, as
//! `app/docs/animated-background/animated-tabs-hover.tsx` draws them.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::Transition;

use crate::components::core::animated_background::{
    AnimatedBackground, AnimatedBackgroundItem, AnimatedBackgroundItemAs,
};

const TRAVEL: Transition = Transition::spring(0.3, 0.2);

const TABS: [&str; 4] = ["Home", "About", "Services", "Contact"];

#[component]
pub fn AnimatedTabsHover() -> Element {
    rsx! {
        div { class: "flex flex-row",
            AnimatedBackground {
                default_value: TABS[0],
                class: "bg-foreground/[0.06] rounded-md",
                transition: TRAVEL,
                enable_hover: true,
                for tab in TABS {
                    AnimatedBackgroundItem {
                        key: "{tab}",
                        id: tab,
                        r#as: AnimatedBackgroundItemAs::Button,
                        r#type: "button",
                        class: "text-muted-foreground hover:text-foreground px-2.5 py-1 text-[13px] font-medium transition-colors duration-300",
                        {tab}
                    }
                }
            }
        }
    }
}
