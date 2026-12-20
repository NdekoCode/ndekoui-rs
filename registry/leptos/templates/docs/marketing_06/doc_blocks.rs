use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ArrowRightIcon;

use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::callout::Callout;
use super::code_block::CodeBlock;
use super::inline_text::InlineText;
use super::install::{Install, InstallControls};
use super::pages::{Block, PageId, PageLink};

const TABLE_TRAY: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] overflow-clip rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const LINK: &str = "group text-primary-ink inline-flex items-center gap-1.5 rounded-sm py-1 text-[15px] font-medium underline-offset-4 hover:underline";

const BULLET: &str = "bg-foreground/30 size-1.5 shrink-0 translate-y-[-0.15em] rounded-full";

fn table_row_of(row: &'static [&'static str; 2]) -> impl IntoView {
    let [name, meaning] = *row;
    view! {
        <TableRow>
            <TableCell class="px-3 py-2.5 font-mono text-xs whitespace-nowrap">{name}</TableCell>
            <TableCell class="text-muted-foreground px-3 py-2.5">{meaning}</TableCell>
        </TableRow>
    }
}

fn table_block_of(head: &'static [&'static str], rows: &'static [[&'static str; 2]]) -> AnyView {
    let titles = move || {
        let titles = head
            .iter()
            .map(|&title| view! { <TableHead>{title}</TableHead> });
        titles.collect_view()
    };
    let lines = move || {
        let lines = rows.iter().map(table_row_of);
        lines.collect_view()
    };
    view! {
        <div class=TABLE_TRAY>
            <Table>
                <TableHeader>
                    <TableRow>{titles}</TableRow>
                </TableHeader>
                <TableBody>{lines}</TableBody>
            </Table>
        </div>
    }
    .into_any()
}

fn link_of(link: &'static PageLink, on_open_page: Callback<PageId>) -> impl IntoView {
    let href = format!("#{}", link.page_id.id());
    let class = cn(&[LINK, FOCUS_RING]);
    let open = move |event: MouseEvent| {
        event.prevent_default();
        on_open_page.run(link.page_id);
    };
    view! {
        <li>
            <a href=href on:click=open class=class>
                {link.label}
                <ArrowRightIcon class="size-4 transition-transform duration-100 group-hover:translate-x-0.5" />
            </a>
        </li>
    }
}

fn links_block_of(links: &'static [PageLink], on_open_page: Callback<PageId>) -> AnyView {
    let items = links.iter().map(|link| link_of(link, on_open_page));
    let items = items.collect_view();
    view! { <ul class="flex flex-col">{items}</ul> }.into_any()
}

fn list_item_of(item: &'static str) -> impl IntoView {
    view! {
        <li class="flex items-baseline gap-3">
            <span aria-hidden="true" class=BULLET></span>
            <span class="min-w-0">
                <InlineText text=item />
            </span>
        </li>
    }
}

fn list_block_of(items: &'static [&'static str]) -> AnyView {
    let lines = items.iter().map(|&item| list_item_of(item));
    let lines = lines.collect_view();
    view! { <ul class="flex flex-col gap-2 text-[15px] leading-6">{lines}</ul> }.into_any()
}

fn block_view_of(
    block: &'static Block,
    install: InstallControls,
    on_open_page: Callback<PageId>,
) -> AnyView {
    match block {
        Block::Text { text } => {
            let text = *text;
            view! {
                <p class="text-[15px] leading-7 text-pretty">
                    <InlineText text=text />
                </p>
            }
            .into_any()
        }
        Block::List { items } => list_block_of(items),
        Block::Code { code } => {
            let code = *code;
            view! { <CodeBlock code=code /> }.into_any()
        }
        Block::Callout { tone, text } => {
            let tone = *tone;
            let text = *text;
            view! {
                <Callout tone=tone>
                    <InlineText text=text />
                </Callout>
            }
            .into_any()
        }
        Block::Install => view! { <Install controls=install /> }.into_any(),
        Block::Table { head, rows } => table_block_of(head, rows),
        Block::Links { links } => links_block_of(links, on_open_page),
    }
}

/// The blocks of a section, each drawn as its kind asks.
#[component]
pub fn DocBlocks(
    blocks: &'static [Block],
    install: InstallControls,
    on_open_page: Callback<PageId>,
) -> impl IntoView {
    let views = blocks
        .iter()
        .map(|block| block_view_of(block, install, on_open_page));
    views.collect_view()
}
