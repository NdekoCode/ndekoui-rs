pub mod data;
pub mod issue_preview;
pub mod waitlist_form;

use dioxus::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};

use self::data::HERO;
use self::issue_preview::IssuePreview;
use self::waitlist_form::WaitlistForm;

/// A beta waitlist: the title and a one-field form that confirms in place,
/// next to a preview of a scheduled issue on wide screens.
#[component]
pub fn Heroes03() -> Element {
    rsx! {
        section { class: "px-4 py-16 sm:px-6 sm:py-24 lg:px-8",
            div { class: "mx-auto grid max-w-6xl items-center gap-12 lg:grid-cols-[minmax(0,1fr)_24rem] lg:gap-16",
                div { class: "flex max-w-xl flex-col items-start gap-6",
                    Badge {
                        variant: BadgeVariant::Secondary,
                        class: "text-muted-foreground h-6 px-2",
                        "{HERO.eyebrow}"
                    }
                    h1 { class: "text-4xl font-semibold text-balance sm:text-5xl",
                        "{HERO.title}"
                    }
                    p { class: "text-muted-foreground text-base text-pretty", "{HERO.description}" }
                    WaitlistForm {}
                }
                div { class: "hidden lg:block", IssuePreview {} }
            }
        }
    }
}
