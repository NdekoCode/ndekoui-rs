use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id};

use crate::components::ui::badge::{Badge, BadgeVariant};

const CARD: &str = "bg-card hairline-ring ring-border @container relative flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The surface every chart sits on. It is a query container, so a chart lays itself out by the
/// room it has, and it is positioned, so the hidden table of a chart never widens the page.
#[component]
pub fn ChartCard(
    #[props(into)] title: String,
    /// A short mark beside the title, such as "Illustrative" over sample data.
    #[props(into)]
    note: Option<String>,
    /// One line that says what the chart shows, read by screen readers with the title.
    #[props(into)]
    summary: String,
    /// Controls that change what the chart draws: a period, a view.
    actions: Option<Element>,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let title_id = use_id();
    let summary_id = use_id();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CARD, &caller_classes]);
    rsx! {
        section {
            "aria-labelledby": "{title_id}",
            "aria-describedby": "{summary_id}",
            class: "{classes}",
            header { class: "flex min-h-7 flex-wrap items-center justify-between gap-x-3 gap-y-2",
                div { class: "flex min-w-0 items-center gap-2",
                    h3 {
                        id: "{title_id}",
                        class: "text-sm font-medium text-balance",
                        "{title}"
                    }
                    if let Some(note) = note {
                        Badge { variant: BadgeVariant::Secondary, "{note}" }
                    }
                }
                {actions}
            }
            {children}
            p { id: "{summary_id}", class: "sr-only", "{summary}" }
        }
    }
}
