use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] @container/card flex h-full scroll-mt-4 flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// A card of the dashboard: a titled section that the sidebar can scroll to.
#[component]
pub fn ChartCard(
    title: &'static str,
    description: Element,
    section: Option<&'static str>,
    children: Element,
) -> Element {
    let title_id = use_id();
    rsx! {
        section {
            "data-section": section,
            "aria-labelledby": "{title_id}",
            class: CARD,
            header { class: "flex flex-col leading-tight",
                h2 { id: "{title_id}", class: "text-sm font-medium", "{title}" }
                {description}
            }
            {children}
        }
    }
}
