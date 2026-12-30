use leptos::prelude::*;

use crate::home::section_heading::{SECTION_TITLE, TwoTone};

#[component]
pub fn PageHeading(
    #[prop(into)] title: String,
    #[prop(into)] lead: String,
    #[prop(into)] description: String,
    #[prop(optional, into)] title_chip: Option<ViewFnOnce>,
    #[prop(optional, into)] action: Option<ViewFnOnce>,
) -> impl IntoView {
    let title_chip = title_chip.map(ViewFnOnce::run);
    let action = action.map(ViewFnOnce::run);
    view! {
        <header class="flex flex-wrap items-end justify-between gap-x-10 gap-y-6 px-5">
            <div class="flex max-w-2xl flex-col gap-3">
                <h1 class=SECTION_TITLE>{title} " " {title_chip}</h1>
                <TwoTone lead text=description />
            </div>
            {action}
        </header>
    }
}

#[component]
pub fn GroupHeading(
    #[prop(into)] id: String,
    title: &'static str,
    description: &'static str,
) -> impl IntoView {
    view! {
        <div class="flex max-w-2xl flex-col gap-1 px-5">
            <h2
                id=id
                class="scroll-mt-36 text-xl font-semibold tracking-[-0.02em] sm:text-2xl"
            >
                {title}
            </h2>
            <p class="text-muted-foreground text-sm text-pretty">{description}</p>
        </div>
    }
}
