use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::reveal::Reveal;

pub const DISPLAY_TITLE: &str = "text-[2.5rem] leading-[1.08] font-semibold tracking-[-0.035em] text-balance sm:text-6xl lg:text-7xl lg:leading-[1.06]";

pub const SECTION_TITLE: &str = "text-[1.75rem] leading-[1.12] font-semibold tracking-[-0.03em] text-balance sm:text-4xl lg:text-[2.625rem] lg:leading-[1.08]";

pub const SECTION_LEAD: &str =
    "text-muted-foreground text-base text-pretty sm:text-lg sm:leading-[1.5]";

pub const STAGGER_MS: usize = 60;

#[component]
pub fn TwoTone(
    #[props(into)] lead: String,
    #[props(into)] text: String,
    #[props(default)] class: &'static str,
) -> Element {
    let classes = cn(&[SECTION_LEAD, class]);
    rsx! {
        p { class: classes,
            span { class: "text-foreground font-medium", "{lead} " }
            "{text}"
        }
    }
}

#[component]
pub fn SectionHeading(
    id: &'static str,
    title: &'static str,
    #[props(into)] lead: String,
    #[props(into)] description: String,
    #[props(default)] class: &'static str,
    action: Option<Element>,
) -> Element {
    let row = cn(&[
        "flex flex-wrap items-end justify-between gap-x-10 gap-y-6 px-5",
        class,
    ]);
    rsx! {
        div { class: row,
            div { class: "flex max-w-2xl flex-col gap-3",
                Reveal {
                    h2 { id, class: SECTION_TITLE, "{title}" }
                }
                Reveal { delay: STAGGER_MS,
                    TwoTone { lead, text: description }
                }
            }
            if let Some(action) = action {
                Reveal { delay: STAGGER_MS * 2, {action} }
            }
        }
    }
}
