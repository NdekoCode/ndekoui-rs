use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::avatar::Avatar;

use super::data::{ArticleBlock, SECTIONS, Section};
use super::heading_id_of;

const HEADING: &str = "rounded-sm text-xl font-semibold text-balance";

fn list_item_of(item: &'static str) -> impl IntoView + use<> {
    view! {
        <li class="flex items-baseline gap-3">
            <span
                aria-hidden="true"
                class="bg-foreground/30 size-1.5 shrink-0 translate-y-[-0.15em] rounded-full"
            ></span>
            {item}
        </li>
    }
}

fn block_of(block: &'static ArticleBlock) -> AnyView {
    match block {
        ArticleBlock::Quote { text, person, role } => {
            let role_line = format!(", {role}");
            view! {
                <figure class="bg-foreground/[0.03] flex flex-col gap-3 rounded-xl p-5">
                    <blockquote class="text-lg leading-8 text-pretty">{*text}</blockquote>
                    <figcaption class="flex items-center gap-2.5 text-[13px]">
                        <Avatar seed=*person class="size-6" />
                        <span>
                            <span class="font-medium">{*person}</span>
                            <span class="text-muted-foreground">{role_line}</span>
                        </span>
                    </figcaption>
                </figure>
            }
            .into_any()
        }
        ArticleBlock::List { items } => {
            let items = items.iter().copied();
            let rows = items.map(list_item_of);
            let rows = rows.collect_view();
            view! { <ul class="flex flex-col gap-2 text-base leading-7">{rows}</ul> }.into_any()
        }
        ArticleBlock::Code { code, caption } => view! {
            <figure class="flex flex-col gap-2">
                <pre class="bg-foreground/[0.04] relative overflow-x-auto rounded-xl px-4 py-3 font-mono text-[13px] leading-relaxed">
                    <code>{*code}</code>
                </pre>
                <figcaption class="text-muted-foreground text-xs">{*caption}</figcaption>
            </figure>
        }
        .into_any(),
        ArticleBlock::Paragraph { text } => {
            view! { <p class="text-base leading-7 text-pretty">{*text}</p> }.into_any()
        }
    }
}

fn section_of(section: &'static Section, base_id: &str) -> impl IntoView + use<> {
    let heading_id = heading_id_of(base_id, section.id);
    let heading_class = cn(&[HEADING, FOCUS_RING]);
    let blocks = section.blocks.iter().map(block_of);
    let blocks = blocks.collect_view();
    view! {
        <section class="flex flex-col gap-5">
            <h2 id=heading_id data-heading=section.id tabindex="-1" class=heading_class>
                {section.title}
            </h2>
            {blocks}
        </section>
    }
}

/// The sections of the post, each heading carrying the id it has in the page, unique for each copy
/// of the block.
#[component]
pub fn ArticleBody(base_id: String) -> impl IntoView {
    let sections = SECTIONS.iter().map(|section| section_of(section, &base_id));
    let sections = sections.collect_view();
    view! { <div class="flex flex-col gap-10">{sections}</div> }
}
