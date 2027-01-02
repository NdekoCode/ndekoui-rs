use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::code::{CodeBlock, CommandTabs, FileCode, InstallationCli};
use super::content::{Block, Inline, is_link_ready, is_section_shown};
use super::example::ExamplePreview;
use super::of_this_gallery;
use super::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use crate::site::tray_style::{TRAY, TRAY_CELL};

pub const CLI: &str = "cli";

pub const MANUAL: &str = "manual";

#[derive(Clone, Copy)]
pub struct PageContext {
    pub slug: &'static str,
    pub install_tab: RwSignal<String>,
    pub runner: RwSignal<String>,
}

fn link_view(href: &'static str, children: &'static [Inline]) -> AnyView {
    let content = inlines_view(children);
    if !is_link_ready(href) {
        return content;
    }
    view! { <a href=href>{content}</a> }.into_any()
}

fn inline_view(inline: &'static Inline) -> AnyView {
    match inline {
        Inline::Text(text) => text.into_any(),
        Inline::Code(code) => view! { <code>{*code}</code> }.into_any(),
        Inline::Strong(children) => view! { <strong>{inlines_view(children)}</strong> }.into_any(),
        Inline::Link { href, children } => link_view(href, children),
        Inline::Break => view! { <br /> }.into_any(),
    }
}

pub fn inlines_view(inlines: &'static [Inline]) -> AnyView {
    let views = inlines.iter().map(inline_view);
    views.collect_view().into_any()
}

fn heading_view(level: u8, id: &'static str, children: &'static [Inline]) -> AnyView {
    let content = inlines_view(children);
    match level {
        1 => view! { <h1 id=id data-heading="1">{content}</h1> }.into_any(),
        2 => view! { <h2 id=id data-heading="2">{content}</h2> }.into_any(),
        3 => view! { <h3 id=id data-heading="3">{content}</h3> }.into_any(),
        _ => view! { <h4 id=id data-heading="4">{content}</h4> }.into_any(),
    }
}

fn list_view(items: &'static [&'static [Inline]]) -> AnyView {
    let items = items.iter().map(|item| {
        view! { <li>{inlines_view(item)}</li> }
    });
    view! { <ul>{items.collect_view()}</ul> }.into_any()
}

fn row_view(cells: &'static [&'static [Inline]]) -> impl IntoView {
    let cells = cells.iter().map(|cell| {
        view! { <td class="px-4 py-2 text-left align-middle max-md:last:min-w-44 [&_a]:font-medium [&_a]:underline [&_a]:underline-offset-4">{inlines_view(cell)}</td> }
    });
    view! { <tr class="h-10">{cells.collect_view()}</tr> }
}

pub fn table_view(
    titles: &'static [&'static str],
    rows: &'static [&'static [&'static [Inline]]],
) -> AnyView {
    let titles = titles.iter().map(|title| {
        view! { <th class="px-4 pb-0 text-left align-middle font-[450]">{*title}</th> }
    });
    let rows = rows.iter().map(|row| row_view(row));
    view! {
        <div class=cn(&["not-prose w-full text-sm", TRAY])>
            <div class=cn(&[TRAY_CELL, "overflow-auto"])>
                <table class="w-full">
                    <thead class="text-muted-foreground">
                        <tr class="h-10">{titles.collect_view()}</tr>
                    </thead>
                    <tbody class="hairline-divide-y divide-border">{rows.collect_view()}</tbody>
                </table>
            </div>
        </div>
    }
    .into_any()
}

fn source_view(file: &'static str) -> AnyView {
    view! { <FileCode file /> }.into_any()
}

fn install_tabs_view(
    context: PageContext,
    cli: &'static [Block],
    manual: &'static [Block],
) -> AnyView {
    let install_tab = context.install_tab;
    let choose = move |tab: String| install_tab.set(tab);
    view! {
        <Tabs value=install_tab on_value_change=choose class="relative mt-6 w-full">
            <TabsList>
                <TabsTrigger value=CLI>"CLI"</TabsTrigger>
                <TabsTrigger value=MANUAL>"Manual"</TabsTrigger>
            </TabsList>
            <TabsContent value=CLI>{blocks_view(context, cli)}</TabsContent>
            <TabsContent value=MANUAL>{blocks_view(context, manual)}</TabsContent>
        </Tabs>
    }
    .into_any()
}

fn block_view(context: PageContext, block: &'static Block) -> AnyView {
    match block {
        Block::Heading {
            level,
            id,
            children,
            ..
        } => heading_view(*level, id, children),
        Block::Paragraph(children) => view! { <p>{inlines_view(children)}</p> }.into_any(),
        Block::List(items) => list_view(items),
        Block::Table { titles, rows } => table_view(titles, rows),
        Block::Code {
            code,
            language,
            class,
        } => view! { <CodeBlock code=code language=language class=class /> }.into_any(),
        Block::Source { file } => source_view(file),
        Block::Command { line } => view! {
            <div class="my-5">
                <CommandTabs line=*line runner=context.runner />
            </div>
        }
        .into_any(),
        Block::Typeset { html } => view! {
            <div class=cn(&["not-prose my-5", TRAY])>
                <div class=cn(&[TRAY_CELL, "p-6 sm:p-8"])>
                    <article class="typeset" inner_html=*html></article>
                </div>
            </div>
        }
        .into_any(),
        Block::Install { item } => {
            view! { <InstallationCli item=item runner=context.runner /> }.into_any()
        }
        Block::InstallTabs { cli, manual } => install_tabs_view(context, cli, manual),
        Block::Steps(blocks) => view! {
            <div class="steps mb-12 ml-4 border-l pl-8 [counter-reset:step]">
                {blocks_view(context, blocks)}
            </div>
        }
        .into_any(),
        Block::Step { id, children, .. } => view! {
            <h3 id=*id class="step" data-heading="3">
                {inlines_view(children)}
            </h3>
        }
        .into_any(),
        Block::Section(blocks) => {
            if !is_section_shown(context.slug, blocks) {
                return ().into_any();
            }
            blocks_view(context, blocks)
        }
        Block::Preview(example) => {
            view! { <ExamplePreview slug=context.slug example /> }.into_any()
        }
        Block::ByFlavour(sides) => blocks_view(context, of_this_gallery(sides)),
    }
}

pub fn blocks_view(context: PageContext, blocks: &'static [Block]) -> AnyView {
    let views = blocks.iter().map(|block| block_view(context, block));
    views.collect_view().into_any()
}
