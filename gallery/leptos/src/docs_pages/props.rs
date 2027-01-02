use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowRightIcon;

use super::blocks::{inlines_view, table_view};
use super::content::{Block, props_of};
use super::of_this_gallery;
use crate::docs::motion::motion_path_of;

const HEADING: &str = "Component API in Leptos";

const PAGE_LINK: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 ms-auto inline-flex shrink-0 items-center gap-1 rounded-md px-1 text-[13px] outline-none transition-colors focus-visible:ring-[3px]";

fn block_view(block: &'static Block) -> AnyView {
    match block {
        Block::Heading { children, .. } => {
            view! { <h4 class="text-[13px] font-medium">{inlines_view(children)}</h4> }.into_any()
        }
        Block::Paragraph(children) => {
            view! { <p class="text-muted-foreground text-[13px]">{inlines_view(children)}</p> }
                .into_any()
        }
        Block::Table { titles, rows } => table_view(titles, rows),
        Block::ByFlavour(sides) => blocks_view(of_this_gallery(sides)),
        _ => ().into_any(),
    }
}

fn blocks_view(blocks: &'static [Block]) -> AnyView {
    let views = blocks.iter().map(block_view);
    views.collect_view().into_any()
}

/// What the page of an animated component says of its props, under its code.
#[component]
pub fn MotionDocs(slug: &'static str) -> impl IntoView {
    let page_path = motion_path_of(slug)?;
    let blocks = props_of(slug);
    let has_props = !blocks.is_empty();
    let heading = has_props.then(|| {
        view! { <h3 class="text-sm font-semibold">{HEADING}</h3> }
    });
    Some(view! {
        <section data-slot="component-docs" class="flex min-w-0 flex-col gap-3 [&_table]:min-w-2xl [&_td:last-child]:min-w-32">
            <div class="flex flex-wrap items-center gap-x-3 gap-y-1">
                {heading} <a href=page_path class=PAGE_LINK>
                    "Open the full docs"
                    <ArrowRightIcon class="size-3.5" />
                </a>
            </div>
            {blocks_view(blocks)}
        </section>
    })
}
