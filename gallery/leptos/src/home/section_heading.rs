use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::reveal::Reveal;

pub const DISPLAY_TITLE: &str = "text-[2.5rem] leading-[1.08] font-semibold tracking-[-0.035em] text-balance sm:text-6xl lg:text-7xl lg:leading-[1.06]";

pub const SECTION_TITLE: &str = "text-[1.75rem] leading-[1.12] font-semibold tracking-[-0.03em] text-balance sm:text-4xl lg:text-[2.625rem] lg:leading-[1.08]";

pub const SECTION_LEAD: &str =
    "text-muted-foreground text-base text-pretty sm:text-lg sm:leading-[1.5]";

pub const STAGGER_MS: usize = 60;

#[component]
pub fn TwoTone(
    #[prop(into)] lead: String,
    #[prop(into)] text: String,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let classes = cn(&[SECTION_LEAD, class]);
    view! {
        <p class=classes>
            <span class="text-foreground font-medium">{lead} " "</span>
            {text}
        </p>
    }
}

#[component]
pub fn SectionHeading(
    id: &'static str,
    title: &'static str,
    #[prop(into)] lead: String,
    #[prop(into)] description: String,
    #[prop(optional)] class: &'static str,
    #[prop(optional, into)] action: Option<ViewFnOnce>,
) -> impl IntoView {
    let row = cn(&[
        "flex flex-wrap items-end justify-between gap-x-10 gap-y-6 px-5",
        class,
    ]);
    let action = action.map(|action| {
        view! { <Reveal delay=STAGGER_MS * 2>{action.run()}</Reveal> }
    });
    view! {
        <div class=row>
            <div class="flex max-w-2xl flex-col gap-3">
                <Reveal>
                    <h2 id=id class=SECTION_TITLE>
                        {title}
                    </h2>
                </Reveal>
                <Reveal delay=STAGGER_MS>
                    <TwoTone lead text=description />
                </Reveal>
            </div>
            {action}
        </div>
    }
}
