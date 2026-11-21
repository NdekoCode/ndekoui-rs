// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
//! Markdown in a chat reply, drawn as ndekoui draws it with `react-markdown`,
//! GitHub's extensions and `remark-breaks`: headings a step smaller, quiet
//! lists and quotes, fenced code in a code block, and links to other sites
//! opening in a new tab.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::markdown::{Align, Block, Inline, ListItem, blocks_of, is_external_href};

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

fn inline_elements(inlines: Vec<Inline>) -> Element {
    rsx! {
        for inline in inlines {
            {inline_element(inline)}
        }
    }
}

fn link_element(href: String, title: Option<String>, children: Vec<Inline>) -> Element {
    let is_external = is_external_href(&href);
    if is_external {
        return rsx! {
            a {
                href,
                title,
                target: "_blank",
                rel: "noreferrer",
                class: LINK,
                {inline_elements(children)}
            }
        };
    }

    rsx! {
        a { href, title, class: LINK, {inline_elements(children)} }
    }
}

fn inline_element(inline: Inline) -> Element {
    match inline {
        Inline::Text(text) => rsx! { "{text}" },
        Inline::Code(code) => rsx! {
            code { class: INLINE_CODE, "{code}" }
        },
        Inline::Strong(children) => rsx! {
            strong { class: "font-semibold", {inline_elements(children)} }
        },
        Inline::Emphasis(children) => rsx! {
            em { {inline_elements(children)} }
        },
        Inline::Delete(children) => rsx! {
            del { {inline_elements(children)} }
        },
        Inline::Link {
            href,
            title,
            children,
        } => link_element(href, title, children),
        Inline::Image { src, alt, title } => rsx! {
            img { src, alt, title }
        },
        Inline::Break => rsx! {
            br {}
            {LINE}
        },
    }
}

fn heading_element(level: u8, inlines: Vec<Inline>) -> Element {
    let content = inline_elements(inlines);
    match level {
        1 => rsx! {
            h3 { class: "text-base font-semibold text-balance", {content} }
        },
        2 => rsx! {
            h4 { class: "text-[15px] font-semibold text-balance", {content} }
        },
        3 => rsx! {
            h5 { class: "text-sm font-semibold text-balance", {content} }
        },
        4 => rsx! {
            h6 { class: "text-sm font-medium", {content} }
        },
        5 => rsx! {
            h5 { {content} }
        },
        _ => rsx! {
            h6 { {content} }
        },
    }
}

fn code_element(fence_language: Option<String>, code: String) -> Element {
    let language = language_of(fence_language);
    let shown_language = language.clone();
    let copied_code = code.clone();

    rsx! {
        CodeBlock { class: "my-1",
            CodeBlockGroup {
                CodeBlockLanguage { "{shown_language}" }
                CodeBlockCopyButton { code: copied_code }
            }
            CodeBlockCode { code, language }
        }
    }
}

/// Blocks with a line break before, between and after them, as a quote
/// holds them.
fn spaced_elements(blocks: Vec<Block>) -> Element {
    rsx! {
        {LINE}
        for block in blocks {
            {block_element(block)}
            {LINE}
        }
    }
}

/// A paragraph of a list item, with the item's checkbox when it is a task.
struct ItemParagraph {
    checkbox: Option<bool>,
    inlines: Vec<Inline>,
}

impl ItemParagraph {
    fn element(self) -> Element {
        let has_text = !self.inlines.is_empty();
        let needs_space = self.checkbox.is_some() && has_text;

        rsx! {
            if let Some(is_checked) = self.checkbox {
                input { r#type: "checkbox", checked: is_checked, disabled: true }
            }
            if needs_space {
                " "
            }
            {inline_elements(self.inlines)}
        }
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

fn item_part_element(part: ItemPart, is_loose: bool) -> Element {
    match part {
        ItemPart::Paragraph(paragraph) if !is_loose => paragraph.element(),
        ItemPart::Paragraph(paragraph) => rsx! {
            p { {paragraph.element()} }
        },
        ItemPart::Block(block) => block_element(block),
    }
}

fn item_element(item: ListItem, is_loose: bool) -> Element {
    let parts = item_parts_of(item);
    let ends_with_line = ends_with_line(&parts, is_loose);
    let mut children = Vec::new();
    for (index, part) in parts.into_iter().enumerate() {
        let is_paragraph = matches!(part, ItemPart::Paragraph(_));
        let is_leading_paragraph = index == 0 && is_paragraph;
        let starts_with_line = is_loose || !is_leading_paragraph;
        if starts_with_line {
            children.push(rsx! {
                {LINE}
            });
        }
        children.push(item_part_element(part, is_loose));
    }
    if ends_with_line {
        children.push(rsx! {
            {LINE}
        });
    }

    rsx! {
        li { class: LIST_ITEM,
            for child in children {
                {child}
            }
        }
    }
}

fn start_of(is_ordered: bool, start: u64) -> Option<String> {
    let is_shown = is_ordered && start != 1;
    if !is_shown {
        return None;
    }
    Some(start.to_string())
}

fn list_element(is_ordered: bool, start: u64, is_loose: bool, items: Vec<ListItem>) -> Element {
    let content = rsx! {
        {LINE}
        for item in items {
            {item_element(item, is_loose)}
            {LINE}
        }
    };
    if is_ordered {
        let shown_start = start_of(is_ordered, start);
        return rsx! {
            ol { start: shown_start, class: NUMBERED_LIST, {content} }
        };
    }

    rsx! {
        ul { class: BULLETED_LIST, {content} }
    }
}

fn table_element(
    aligns: Vec<Align>,
    head: Vec<Vec<Inline>>,
    rows: Vec<Vec<Vec<Inline>>>,
) -> Element {
    let head_cells: Vec<(Align, Vec<Inline>)> = aligns.iter().copied().zip(head).collect();
    let has_body = !rows.is_empty();
    let body_rows: Vec<Vec<(Align, Vec<Inline>)>> = rows
        .into_iter()
        .map(|row| aligns.iter().copied().zip(row).collect())
        .collect();

    rsx! {
        div { class: "overflow-x-auto",
            table { class: "w-full text-[13px] tabular-nums",
                thead {
                    tr {
                        for (align, cell) in head_cells {
                            th { style: align.style(), class: TABLE_HEAD, {inline_elements(cell)} }
                        }
                    }
                }
                if has_body {
                    tbody {
                        for row in body_rows {
                            tr {
                                for (align, cell) in row {
                                    td {
                                        style: align.style(),
                                        class: TABLE_CELL,
                                        {inline_elements(cell)}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn block_element(block: Block) -> Element {
    match block {
        Block::Heading { level, inlines } => heading_element(level, inlines),
        Block::Paragraph(inlines) => rsx! {
            p { {inline_elements(inlines)} }
        },
        Block::Code { language, code } => code_element(language, code),
        Block::Quote(blocks) => rsx! {
            blockquote { class: QUOTE, {spaced_elements(blocks)} }
        },
        Block::List {
            is_ordered,
            start,
            is_loose,
            items,
        } => list_element(is_ordered, start, is_loose, items),
        Block::Rule => rsx! {
            hr { class: RULE }
        },
        Block::Table { aligns, head, rows } => table_element(aligns, head, rows),
    }
}

/// One block, drawn again only when it changes.
#[component]
fn MarkdownBlock(block: Block) -> Element {
    block_element(block)
}

/// Draws `text` as markdown. Each block draws again only when its own text
/// changes, so a streamed reply redraws its last block alone.
#[component]
pub fn Markdown(
    /// The markdown, React's string child.
    #[props(into)]
    text: String,
    #[props(into)] class: Option<String>,
) -> Element {
    let classes = classes_of(MARKDOWN, class);
    let blocks = blocks_of(&text);

    rsx! {
        div { "data-slot": "markdown", class: classes,
            for (index, block) in blocks.into_iter().enumerate() {
                MarkdownBlock { key: "{index}", block }
            }
        }
    }
}
