pub mod data;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowRightIcon;

use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::wash::Wash;

use self::data::BAND;

/// One lifted band with a title, a short line and a single primary action,
/// stacked on phones.
#[component]
pub fn Ctas01() -> Element {
    rsx! {
        section { class: "px-4 py-12 sm:px-6 sm:py-16 lg:px-8",
            div { class: "surface-brand relative isolate mx-auto flex max-w-6xl flex-col items-start gap-6 rounded-2xl p-6 sm:p-10 md:flex-row md:items-center md:justify-between md:gap-10",
                Wash {
                }
                div { class: "flex max-w-xl flex-col gap-2",
                    h2 { class: "text-2xl font-semibold text-balance sm:text-3xl",
                        "{BAND.title}"
                    }
                    p { class: "text-muted-foreground text-base text-pretty", "{BAND.description}" }
                }
                Button { size: ButtonSize::Lg, class: "shrink-0", href: "#",
                    "{BAND.action}"
                    ArrowRightIcon {
                    }
                }
            }
        }
    }
}
