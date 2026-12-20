//! The headings of the home page, as `app/_home/section-heading.tsx` draws
//! them.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::reveal::Reveal;

// The type scale of the home page. Every heading and paragraph of a section
// picks from these.
pub const DISPLAY_TITLE: &str = "text-[2.5rem] leading-[1.05] font-semibold tracking-[-0.03em] text-balance sm:text-6xl lg:text-7xl lg:leading-[1.02]";

pub const SECTION_TITLE: &str = "text-3xl leading-[1.12] font-semibold tracking-[-0.02em] text-balance sm:text-4xl lg:text-5xl lg:leading-[1.06] lg:tracking-[-0.025em]";

pub const SECTION_LEAD: &str = "text-muted-foreground text-base text-pretty";

pub const STAGGER_MS: usize = 60;

/// The quiet label that names a section, above its title: an icon and a few
/// words in the brand ink.
#[component]
pub fn Eyebrow(icon: Option<Element>, #[props(into)] text: String) -> Element {
    rsx! {
        p { class: "text-primary-ink inline-flex w-fit items-center gap-2 text-sm font-medium tabular-nums",
            {icon}
            "{text}"
        }
    }
}

/// A two-tone title: the lead in the brand ink, the rest in the text colour.
/// Its lines settle one after the other.
#[component]
pub fn SectionHeading(
    id: &'static str,
    icon: Option<Element>,
    #[props(into)] eyebrow: String,
    lead: Option<&'static str>,
    title: &'static str,
    description: &'static str,
    #[props(default)] is_centered: bool,
    action: Option<Element>,
) -> Element {
    let mut row_alignment = "";
    let mut column_alignment = "";
    if is_centered {
        row_alignment = "flex-col items-center text-center";
        column_alignment = "items-center";
    }
    let row = cn(&[
        "flex flex-wrap items-end justify-between gap-x-10 gap-y-6",
        row_alignment,
    ]);
    let column = cn(&["flex max-w-2xl flex-col gap-4", column_alignment]);
    let paragraph = cn(&[SECTION_LEAD, "max-w-xl"]);
    rsx! {
        div { class: row,
            div { class: column,
                Reveal {
                    Eyebrow { icon, text: eyebrow }
                }
                Reveal { delay: STAGGER_MS,
                    h2 { id, class: SECTION_TITLE,
                        if let Some(lead) = lead {
                            span { class: "text-tint", "{lead} " }
                        }
                        "{title}"
                    }
                }
                Reveal { delay: STAGGER_MS * 2,
                    p { class: paragraph, "{description}" }
                }
            }
            if let Some(action) = action {
                Reveal { delay: STAGGER_MS * 3, {action} }
            }
        }
    }
}
