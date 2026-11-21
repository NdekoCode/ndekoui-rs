// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
//! Markdown in a chat reply, drawn as ndekoui draws it with `react-markdown`,
//! GitHub's extensions and `remark-breaks`: headings a step smaller, quiet
//! lists and quotes, fenced code in a code block, and links to other sites
//! opening in a new tab.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::markdown::{Align, Block, Inline, ListItem, blocks_of, is_external_href};

use crate::components::ui::chat_code_block::{
    CodeBlock, CodeBlockCode, CodeBlockCopyButton, CodeBlockGroup, CodeBlockLanguage,
};

const MARKDOWN: &str = "text-foreground space-y-3 text-sm leading-relaxed break-words";

const LINK: &str = "text-primary-ink underline decoration-primary-ink/30 underline-offset-2 transition-colors hover:decoration-primary-ink focus-visible:rounded-sm focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25";

const INLINE_CODE: &str = "bg-foreground/[0.06] rounded-sm px-1 py-px font-mono text-[0.9em]";

const BULLETED_LIST: &str = "marker:text-muted-foreground list-disc space-y-1 ps-5";

const NUMBERED_LIST: &str =
    "marker:text-muted-foreground list-decimal space-y-1 ps-5 marker:tabular-nums";

const LIST_ITEM: &str = "ps-0.5";

const QUOTE: &str = "border-foreground/10 text-muted-foreground border-s-2 ps-3";

const RULE: &str = "bg-border h-(--hairline) border-0";

const TABLE_HEAD: &str =
    "hairline-b border-border text-muted-foreground px-2 py-1.5 text-start font-medium";

const TABLE_CELL: &str = "hairline-b border-border px-2 py-1.5 align-top";

/// The language of fenced code that names none.
const PLAIN_LANGUAGE: &str = "text";

/// The line break `react-markdown` writes between the parts of a list or a
/// quote.
const LINE: &str = "\n";

fn classes_of(base: &str, caller_class: Option<String>) -> String {
    let caller_classes = caller_class.unwrap_or_default();
    cn(&[base, &caller_classes])
}

fn is_language_part(character: char) -> bool {
    character.is_ascii_alphanumeric() || "_+#-".contains(character)
}

/// The language a code block shows: the start of the fence's language that
/// a class name can hold, `text` when there is none.
fn language_of(fence_language: Option<String>) -> String {
    let named = fence_language.unwrap_or_default();
    let language: String = named.chars().take_while(|c| is_language_part(*c)).collect();
    if language.is_empty() {
        return PLAIN_LANGUAGE.to_string();
    }
    language
}

fn inline_views(inlines: Vec<Inline>) -> Vec<AnyView> {
    inlines.into_iter().map(inline_view).collect()
}

fn link_view(href: String, title: Option<String>, children: Vec<Inline>) -> AnyView {
    let content = inline_views(children);
    let is_external = is_external_href(&href);
    if is_external {
        return view! {
            <a href=href title=title target="_blank" rel="noreferrer" class=LINK>
                {content}
            </a>
        }
        .into_any();
    }
    view! {
        <a href=href title=title class=LINK>
            {content}
        </a>
    }
    .into_any()
}

fn inline_view(inline: Inline) -> AnyView {
    match inline {
        Inline::Text(text) => text.into_any(),
        Inline::Code(code) => view! { <code class=INLINE_CODE>{code}</code> }.into_any(),
        Inline::Strong(children) => {
            view! { <strong class="font-semibold">{inline_views(children)}</strong> }.into_any()
        }
        Inline::Emphasis(children) => view! { <em>{inline_views(children)}</em> }.into_any(),
        Inline::Delete(children) => view! { <del>{inline_views(children)}</del> }.into_any(),
        Inline::Link {
            href,
            title,
            children,
        } => link_view(href, title, children),
        Inline::Image { src, alt, title } => {
            view! { <img src=src alt=alt title=title /> }.into_any()
        }
        Inline::Break => view! { <br />{LINE} }.into_any(),
    }
}

fn heading_view(level: u8, inlines: Vec<Inline>) -> AnyView {
    let content = inline_views(inlines);
    match level {
        1 => view! { <h3 class="text-base font-semibold text-balance">{content}</h3> }.into_any(),
        2 => view! { <h4 class="text-[15px] font-semibold text-balance">{content}</h4> }.into_any(),
        3 => view! { <h5 class="text-sm font-semibold text-balance">{content}</h5> }.into_any(),
        4 => view! { <h6 class="text-sm font-medium">{content}</h6> }.into_any(),
        5 => view! { <h5>{content}</h5> }.into_any(),
        _ => view! { <h6>{content}</h6> }.into_any(),
    }
}

fn code_view(fence_language: Option<String>, code: String) -> AnyView {
    let language = language_of(fence_language);
    let shown_language = language.clone();
    let copied_code = code.clone();

    view! {
        <CodeBlock class="my-1">
            <CodeBlockGroup>
                <CodeBlockLanguage>{shown_language}</CodeBlockLanguage>
                <CodeBlockCopyButton code=copied_code />
            </CodeBlockGroup>
            <CodeBlockCode code=code language=language />
        </CodeBlock>
    }
    .into_any()
}

/// Blocks with a line break before, between and after them, as a quote
/// holds them.
fn spaced_views(blocks: Vec<Block>) -> Vec<AnyView> {
    let mut views = vec![LINE.into_any()];
    for block in blocks {
        views.push(block_view(block));
        views.push(LINE.into_any());
    }
    views
}

fn checkbox_view(is_checked: bool) -> AnyView {
    view! { <input type="checkbox" checked=is_checked disabled=true /> }.into_any()
}

/// A paragraph of a list item, with the item's checkbox when it is a task.
struct ItemParagraph {
    checkbox: Option<bool>,
    inlines: Vec<Inline>,
}

impl ItemParagraph {
    fn views(self) -> Vec<AnyView> {
        let mut views = Vec::new();
        let has_text = !self.inlines.is_empty();
        if let Some(is_checked) = self.checkbox {
            views.push(checkbox_view(is_checked));
        }
        let needs_space = self.checkbox.is_some() && has_text;
        if needs_space {
            views.push(" ".into_any());
        }
        views.extend(inline_views(self.inlines));
        views
    }
}

/// A part of a list item: a paragraph, which a tight list draws without
/// its `p`, or any other block.
enum ItemPart {
    Paragraph(ItemParagraph),
    Block(Block),
}

fn item_parts_of(item: ListItem) -> Vec<ItemPart> {
    let mut parts: Vec<ItemPart> = Vec::new();
    for block in item.blocks {
        let part = match block {
            Block::Paragraph(inlines) => ItemPart::Paragraph(ItemParagraph {
                checkbox: None,
                inlines,
            }),
            other => ItemPart::Block(other),
        };
        parts.push(part);
    }
    let Some(is_checked) = item.checked else {
        return parts;
    };
    let first = parts.first_mut();
    if let Some(ItemPart::Paragraph(paragraph)) = first {
        paragraph.checkbox = Some(is_checked);
        return parts;
    }
    let task = ItemParagraph {
        checkbox: Some(is_checked),
        inlines: Vec::new(),
    };
    parts.insert(0, ItemPart::Paragraph(task));
    parts
}

/// Whether a list item ends on a line break: a loose item always does, a
/// tight one when its last part is not a paragraph.
fn ends_with_line(parts: &[ItemPart], is_loose: bool) -> bool {
    let Some(tail) = parts.last() else {
        return false;
    };
    let tail_is_paragraph = matches!(tail, ItemPart::Paragraph(_));
    is_loose || !tail_is_paragraph
}

fn item_view(item: ListItem, is_loose: bool) -> AnyView {
    let parts = item_parts_of(item);
    let ends_with_line = ends_with_line(&parts, is_loose);
    let mut views = Vec::new();
    for (index, part) in parts.into_iter().enumerate() {
        let is_paragraph = matches!(part, ItemPart::Paragraph(_));
        let is_leading_paragraph = index == 0 && is_paragraph;
        let starts_with_line = is_loose || !is_leading_paragraph;
        if starts_with_line {
            views.push(LINE.into_any());
        }
        match part {
            ItemPart::Paragraph(paragraph) if !is_loose => views.extend(paragraph.views()),
            ItemPart::Paragraph(paragraph) => {
                let content = paragraph.views();
                views.push(view! { <p>{content}</p> }.into_any());
            }
            ItemPart::Block(block) => views.push(block_view(block)),
        }
    }
    if ends_with_line {
        views.push(LINE.into_any());
    }
    view! { <li class=LIST_ITEM>{views}</li> }.into_any()
}

fn start_of(is_ordered: bool, start: u64) -> Option<String> {
    let is_shown = is_ordered && start != 1;
    if !is_shown {
        return None;
    }
    Some(start.to_string())
}

fn list_view(is_ordered: bool, start: u64, is_loose: bool, items: Vec<ListItem>) -> AnyView {
    let mut views = vec![LINE.into_any()];
    for item in items {
        views.push(item_view(item, is_loose));
        views.push(LINE.into_any());
    }
    if is_ordered {
        let shown_start = start_of(is_ordered, start);
        return view! {
            <ol start=shown_start class=NUMBERED_LIST>
                {views}
            </ol>
        }
        .into_any();
    }
    view! { <ul class=BULLETED_LIST>{views}</ul> }.into_any()
}

fn head_cell_view(align: Align, cell: Vec<Inline>) -> AnyView {
    view! {
        <th style=align.style() class=TABLE_HEAD>
            {inline_views(cell)}
        </th>
    }
    .into_any()
}

fn body_cell_view(align: Align, cell: Vec<Inline>) -> AnyView {
    view! {
        <td style=align.style() class=TABLE_CELL>
            {inline_views(cell)}
        </td>
    }
    .into_any()
}

fn table_view(aligns: Vec<Align>, head: Vec<Vec<Inline>>, rows: Vec<Vec<Vec<Inline>>>) -> AnyView {
    let head_cells: Vec<AnyView> = aligns
        .iter()
        .zip(head)
        .map(|(align, cell)| head_cell_view(*align, cell))
        .collect();
    let has_body = !rows.is_empty();
    let mut body_rows = Vec::new();
    for row in rows {
        let cells: Vec<AnyView> = aligns
            .iter()
            .zip(row)
            .map(|(align, cell)| body_cell_view(*align, cell))
            .collect();
        body_rows.push(view! { <tr>{cells}</tr> });
    }
    let body = has_body.then(|| view! { <tbody>{body_rows}</tbody> });

    view! {
        <div class="overflow-x-auto">
            <table class="w-full text-[13px] tabular-nums">
                <thead>
                    <tr>{head_cells}</tr>
                </thead>
                {body}
            </table>
        </div>
    }
    .into_any()
}

fn block_view(block: Block) -> AnyView {
    match block {
        Block::Heading { level, inlines } => heading_view(level, inlines),
        Block::Paragraph(inlines) => view! { <p>{inline_views(inlines)}</p> }.into_any(),
        Block::Code { language, code } => code_view(language, code),
        Block::Quote(blocks) => {
            view! { <blockquote class=QUOTE>{spaced_views(blocks)}</blockquote> }.into_any()
        }
        Block::List {
            is_ordered,
            start,
            is_loose,
            items,
        } => list_view(is_ordered, start, is_loose, items),
        Block::Rule => view! { <hr class=RULE /> }.into_any(),
        Block::Table { aligns, head, rows } => table_view(aligns, head, rows),
    }
}

/// Draws `text` as markdown. Each block draws again only when its own text
/// changes, so a streamed reply redraws its last block alone.
#[component]
pub fn Markdown(
    /// The markdown, React's string child.
    #[prop(into)]
    text: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || classes_of(MARKDOWN, class.get());
    let blocks = Memo::new(move |_| text.with(|text| blocks_of(text)));
    let block_count = move || blocks.with(Vec::len);
    let block_at = move |index: usize| {
        let block = Memo::new(move |_| blocks.with(|blocks| blocks.get(index).cloned()));
        move || block.get().map(block_view)
    };

    view! {
        <div data-slot="markdown" class=classes>
            <For each=move || 0..block_count() key=|index| *index children=block_at />
        </div>
    }
}
