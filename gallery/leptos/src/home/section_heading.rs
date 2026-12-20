//! The headings of the home page, as `app/_home/section-heading.tsx` draws
//! them.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{Icon, IconProps};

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
pub fn Eyebrow(#[prop(optional)] icon: Option<Icon>, #[prop(into)] text: String) -> impl IntoView {
    let glyph = icon.map(|icon| {
        let props = IconProps::builder().class("size-4").build();
        icon(props)
    });
    view! {
        <p class="text-primary-ink inline-flex w-fit items-center gap-2 text-sm font-medium tabular-nums">
            {glyph}
            {text}
        </p>
    }
}

/// A two-tone title: the lead in the brand ink, the rest in the text colour.
/// Its lines settle one after the other.
#[component]
pub fn SectionHeading(
    id: &'static str,
    #[prop(optional)] icon: Option<Icon>,
    #[prop(into)] eyebrow: String,
    #[prop(optional)] lead: Option<&'static str>,
    title: &'static str,
    description: &'static str,
    #[prop(optional)] is_centered: bool,
    #[prop(optional, into)] action: Option<ViewFnOnce>,
) -> impl IntoView {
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
    let lead = lead.map(|lead| view! { <span class="text-tint">{lead} " "</span> });
    let action = action.map(|action| {
        view! { <Reveal delay=STAGGER_MS * 3>{action.run()}</Reveal> }
    });
    view! {
        <div class=row>
            <div class=column>
                <Reveal>
                    <Eyebrow nostrip:icon=icon text=eyebrow />
                </Reveal>
                <Reveal delay=STAGGER_MS>
                    <h2 id=id class=SECTION_TITLE>
                        {lead}
                        {title}
                    </h2>
                </Reveal>
                <Reveal delay=STAGGER_MS * 2>
                    <p class=paragraph>{description}</p>
                </Reveal>
            </div>
            {action}
        </div>
    }
}
