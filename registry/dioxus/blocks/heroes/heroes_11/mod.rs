pub mod data;
pub mod headline;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ArrowRightIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::wash::Wash;

use self::data::{HERO, TOKENS};
use self::headline::{Headline, LANDING, delay_of};

const DISPLAY: &str = "text-[2.75rem] leading-[1.04] font-semibold tracking-[-0.03em] text-balance @2xl:text-7xl @5xl:text-8xl @5xl:leading-[1.02]";

/// A hero that is mostly its headline, set large: the words land one after
/// another, with small icon tiles standing between some of them, and the lead
/// and two actions follow.
#[component]
pub fn Heroes11() -> Element {
    let last_index = TOKENS.len();
    let lead_index = last_index + 1;
    let actions_index = last_index + 2;
    let class = cn(&[DISPLAY, "max-w-5xl"]);
    let style = delay_of(lead_index as i32);
    let class_2 = cn(&[
        "text-muted-foreground max-w-xl text-base text-pretty @2xl:text-lg",
        LANDING,
    ]);
    let style_2 = delay_of(actions_index as i32);
    let class_3 = cn(&["flex flex-wrap justify-center gap-2", LANDING]);
    rsx! {
        section { class: "@container",
            div { class: "relative isolate",
                Wash { class: "h-[30rem]" }
                div { class: "mx-auto flex max-w-6xl flex-col items-center gap-8 px-4 py-16 text-center @2xl:gap-10 @2xl:px-6 @2xl:py-28",
                    h1 { class, Headline {
                    } }
                    p { style, class: class_2, "{HERO.description}" }
                    div { style: style_2, class: class_3,
                        Button { size: ButtonSize::Lg, href: "#",
                            "{HERO.primary_action}"
                            ArrowRightIcon {
                            }
                        }
                        Button {
                            size: ButtonSize::Lg,
                            variant: ButtonVariant::Outline,
                            href: "#",
                            "{HERO.secondary_action}"
                        }
                    }
                }
            }
        }
    }
}
