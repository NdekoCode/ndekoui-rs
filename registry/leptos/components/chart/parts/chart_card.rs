use leptos::prelude::*;
use ndekoui_leptos::{cn, use_id};

use crate::components::ui::badge::{Badge, BadgeVariant};

const CARD: &str = "bg-card hairline-ring ring-border @container relative flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The surface every chart sits on. It is a query container, so a chart lays itself out by the
/// room it has, and it is positioned, so the hidden table of a chart never widens the page.
#[component]
pub fn ChartCard(
    #[prop(into)] title: String,
    /// A short mark beside the title, such as "Illustrative" over sample data.
    #[prop(into, optional)]
    note: Option<String>,
    /// One line that says what the chart shows, read by screen readers with the title.
    #[prop(into)]
    summary: Signal<String>,
    /// Controls that change what the chart draws: a period, a view.
    #[prop(into, optional)]
    actions: Option<ViewFn>,
    #[prop(into, optional)] class: Option<String>,
    children: Children,
) -> impl IntoView {
    let title_id = use_id();
    let summary_id = use_id();
    let labelled_by = title_id.clone();
    let described_by = summary_id.clone();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CARD, &caller_classes]);
    let badge = note.map(|note| view! { <Badge variant=BadgeVariant::Secondary>{note}</Badge> });
    let controls = actions.map(|actions| actions.run());
    view! {
        <section
            aria-labelledby=labelled_by
            aria-describedby=described_by
            class=classes
        >
            <header class="flex min-h-7 flex-wrap items-center justify-between gap-x-3 gap-y-2">
                <div class="flex min-w-0 items-center gap-2">
                    <h3 id=title_id class="text-sm font-medium text-balance">
                        {title}
                    </h3>
                    {badge}
                </div>
                {controls}
            </header>
            {children()}
            <p id=summary_id class="sr-only">
                {summary}
            </p>
        </section>
    }
}
