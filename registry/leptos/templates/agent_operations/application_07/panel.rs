use leptos::prelude::*;
use ndekoui_leptos::{cn, use_id};

const PANEL: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] relative isolate flex min-w-0 flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// One surface of the page. Its place in the grid comes from `class`, so
/// the layout stays in one file.
#[component]
pub fn Panel(
    /// Names the panel for the page: the demonstration scrolls to it.
    panel: &'static str,
    title: &'static str,
    #[prop(into, optional)] meta: Option<ViewFn>,
    /// The grain wash of the surface, when it is the one that says what is
    /// live: it has to come first.
    #[prop(into, optional)]
    wash: Option<ViewFn>,
    #[prop(into)] class: String,
    children: Children,
) -> impl IntoView {
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let meta = meta.map(|meta| meta.run());
    let wash = wash.map(|wash| wash.run());
    let section_class = cn(&[PANEL, &class]);
    view! {
        <section data-panel=panel aria-labelledby=labelled_by class=section_class>
            {wash}
            <header class="flex min-h-6 items-center gap-2">
                <h2 id=title_id class="min-w-0 flex-1 truncate text-sm font-medium">
                    {title}
                </h2>
                {meta}
            </header>
            {children()}
        </section>
    }
}
