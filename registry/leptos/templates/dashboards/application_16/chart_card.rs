use leptos::prelude::*;
use ndekoui_leptos::use_id;

use super::data::SectionId;

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] @container/card flex h-full scroll-mt-4 flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn section_value_of(section: Option<SectionId>) -> Option<&'static str> {
    let section = section?;
    Some(section.value())
}

/// A card of the dashboard: a title named for assistive technology, a line under it, and the
/// chart. A card a section of the sidebar scrolls to carries that section.
#[component]
pub fn ChartCard(
    title: &'static str,
    #[prop(into)] description: ViewFn,
    #[prop(optional)] section: Option<SectionId>,
    children: Children,
) -> impl IntoView {
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let section_value = section_value_of(section);
    view! {
        <section data-section=section_value aria-labelledby=labelled_by class=CARD>
            <header class="flex flex-col leading-tight">
                <h2 id=title_id class="text-sm font-medium">
                    {title}
                </h2>
                {description.run()}
            </header>
            {children()}
        </section>
    }
}
