use std::ops::Range;

use gpui::{
    Bounds, FontStyle, FontWeight, HighlightStyle, InteractiveText, Role, StrikethroughStyle,
    StyledText, TextLayout, UnderlineStyle, canvas, fill,
};
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::look::rows_of;
use ndekoui_gpui::markdown::{Align, Block, Inline, ListItem, blocks_of};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::theme::{MONO, theme};

use crate::components::ui::chat_code_block::{
    CodeBlock, CodeBlockCode, CodeBlockCopyButton, CodeBlockGroup, CodeBlockLanguage,
};

const PLAIN_LANGUAGE: &str = "text";

/// The room around a piece of code, narrow and without a break.
const CODE_ROOM: &str = "\u{202f}";

const CODE_PLATE_INSET: Pixels = px(1.0);

fn markdown() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .gap_3()
        .min_w_0()
        .text_size(px(14.0))
        .line_height(relative(1.625))
        .text_color(theme().foreground)
}

fn link(style: HighlightStyle) -> HighlightStyle {
    let line = UnderlineStyle {
        thickness: px(1.0),
        color: Some(theme().primary_ink.opacity(0.3)),
        wavy: false,
    };
    HighlightStyle {
        color: Some(theme().primary_ink),
        underline: Some(line),
        ..style
    }
}

fn strong(style: HighlightStyle) -> HighlightStyle {
    HighlightStyle {
        font_weight: Some(FontWeight::SEMIBOLD),
        ..style
    }
}

fn emphasis(style: HighlightStyle) -> HighlightStyle {
    HighlightStyle {
        font_style: Some(FontStyle::Italic),
        ..style
    }
}

fn deleted(style: HighlightStyle) -> HighlightStyle {
    let line = StrikethroughStyle {
        thickness: px(1.0),
        color: style.color,
    };
    HighlightStyle {
        strikethrough: Some(line),
        ..style
    }
}

fn quote() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .border_l_2()
        .border_color(theme().foreground.opacity(0.1))
        .pl_3()
        .text_color(theme().muted_foreground)
}

fn table_cell() -> Look {
    Look::new()
        .min_w_0()
        .border_b(theme().hairline)
        .border_color(theme().border)
        .px_2()
        .py(px(6.0))
}

fn table_head() -> Look {
    let look = Look::new()
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().muted_foreground);
    cn([table_cell(), look])
}

fn is_language_part(character: char) -> bool {
    character.is_ascii_alphanumeric() || "_+#-".contains(character)
}

fn language_of(fence_language: Option<String>) -> String {
    let named = fence_language.unwrap_or_default();
    let language: String = named.chars().take_while(|c| is_language_part(*c)).collect();
    if language.is_empty() {
        return PLAIN_LANGUAGE.to_string();
    }
    language
}

/// Gives each block that keeps a state its own number in the message.
#[derive(Default)]
struct Ids(usize);

impl Ids {
    fn next(&mut self) -> usize {
        self.0 += 1;
        self.0
    }
}

#[derive(Default)]
struct Prose {
    text: String,
    highlights: Vec<(Range<usize>, HighlightStyle)>,
    code: Vec<Range<usize>>,
    code_plates: Vec<Range<usize>>,
    links: Vec<(Range<usize>, String)>,
}

enum ProsePart {
    Text(Prose),
    Image { src: String, alt: String },
}

/// Lays the inlines end to end in one text, so that lines wrap across them. A picture cuts it.
#[derive(Default)]
struct ProseWriter {
    parts: Vec<ProsePart>,
    prose: Prose,
}

impl ProseWriter {
    fn parts_of(inlines: Vec<Inline>) -> Vec<ProsePart> {
        let mut writer = Self::default();
        writer.write_all(inlines, HighlightStyle::default());
        writer.close_text();
        writer.parts
    }

    fn close_text(&mut self) {
        let prose = std::mem::take(&mut self.prose);
        if prose.text.is_empty() {
            return;
        }
        self.parts.push(ProsePart::Text(prose));
    }

    fn write_all(&mut self, inlines: Vec<Inline>, style: HighlightStyle) {
        for inline in inlines {
            self.write(inline, style);
        }
    }

    fn write_text(&mut self, text: &str, style: HighlightStyle) -> Range<usize> {
        let start = self.prose.text.len();
        self.prose.text.push_str(text);
        let range = start..self.prose.text.len();
        let is_plain = style == HighlightStyle::default();
        if !is_plain {
            self.prose.highlights.push((range.clone(), style));
        }
        range
    }

    fn write_link(&mut self, href: String, children: Vec<Inline>, style: HighlightStyle) {
        let start = self.prose.text.len();
        self.write_all(children, link(style));
        let end = self.prose.text.len();
        let is_empty = end <= start;
        if !is_empty {
            self.prose.links.push((start..end, href));
        }
    }

    fn write(&mut self, inline: Inline, style: HighlightStyle) {
        match inline {
            Inline::Text(text) => {
                self.write_text(&text, style);
            }
            Inline::Code(code) => {
                let before = self.write_text(CODE_ROOM, style);
                let range = self.write_text(&code, style);
                let is_plain = style == HighlightStyle::default();
                if is_plain {
                    // A stretch takes another font only when it is a run of its own.
                    self.prose.highlights.push((range.clone(), style));
                }
                let after = self.write_text(CODE_ROOM, style);
                self.prose.code.push(range);
                self.prose.code_plates.push(before.start..after.end);
            }
            Inline::Strong(children) => self.write_all(children, strong(style)),
            Inline::Emphasis(children) => self.write_all(children, emphasis(style)),
            Inline::Delete(children) => self.write_all(children, deleted(style)),
            Inline::Link { href, children, .. } => self.write_link(href, children, style),
            Inline::Image { src, alt, .. } => {
                self.close_text();
                self.parts.push(ProsePart::Image { src, alt });
            }
            Inline::Break => {
                self.write_text("\n", HighlightStyle::default());
            }
        }
    }
}

/// GPUI paints the background of a stretch of text as tall as its line, with square corners.
fn code_plates(ranges: Vec<Range<usize>>, layout: TextLayout) -> impl IntoElement {
    let color = theme().foreground.opacity(0.06);
    let corner = theme().radius_sm;
    let paint = move |_: Bounds<Pixels>, (): (), window: &mut Window, _: &mut App| {
        let align = window.text_style().text_align;
        for range in ranges {
            for row in rows_of(&layout, range, align) {
                let plate = row.inset(CODE_PLATE_INSET);
                window.paint_quad(fill(plate, color).corner_radii(corner));
            }
        }
    };
    canvas(|_, _, _| (), paint).absolute().inset_0()
}

fn prose_element(prose: Prose, ids: &mut Ids) -> AnyElement {
    if prose.code_plates.is_empty() {
        return prose_text(prose, ids).1;
    }
    let ranges = prose.code_plates.clone();
    let (layout, text) = prose_text(prose, ids);
    div()
        .relative()
        .child(code_plates(ranges, layout))
        .child(text)
        .into_any_element()
}

fn prose_text(prose: Prose, ids: &mut Ids) -> (TextLayout, AnyElement) {
    let fonts = prose.code.into_iter();
    let fonts = fonts.map(|range| (range, SharedString::from(MONO)));
    let text = StyledText::new(prose.text)
        .with_highlights(prose.highlights)
        .with_font_family_overrides(fonts);
    let layout = text.layout().clone();
    if prose.links.is_empty() {
        return (layout, text.into_any_element());
    }
    let (ranges, hrefs): (Vec<Range<usize>>, Vec<String>) = prose.links.into_iter().unzip();
    let id = ElementId::from(("prose", ids.next()));
    let text = InteractiveText::new(id, text)
        .on_click(ranges, move |index, _, cx| cx.open_url(&hrefs[index]))
        .into_any_element();
    (layout, text)
}

fn prose_part_element(part: ProsePart, ids: &mut Ids) -> AnyElement {
    match part {
        ProsePart::Text(prose) => prose_element(prose, ids),
        ProsePart::Image { src, alt } => {
            let id = ElementId::from(("image", ids.next()));
            div()
                .id(id)
                .role(Role::Image)
                .aria_label(alt)
                .child(img(src).max_w_full())
                .into_any_element()
        }
    }
}

fn inline_elements(inlines: Vec<Inline>, ids: &mut Ids) -> gpui::Div {
    let parts = ProseWriter::parts_of(inlines);
    let mut element = div().min_w_0();
    for part in parts {
        element = element.child(prose_part_element(part, ids));
    }
    element
}

fn heading_look_of(level: u8) -> Look {
    let look = Look::new();
    match level {
        1 => look
            .text_size(px(16.0))
            .line_height(px(24.0))
            .font_weight(FontWeight::SEMIBOLD)
            .balance(),
        2 => look
            .text_size(px(15.0))
            .font_weight(FontWeight::SEMIBOLD)
            .balance(),
        3 => look
            .text_size(px(14.0))
            .line_height(px(20.0))
            .font_weight(FontWeight::SEMIBOLD)
            .balance(),
        4 => look
            .text_size(px(14.0))
            .line_height(px(20.0))
            .font_weight(FontWeight::MEDIUM),
        _ => look,
    }
}

fn heading_element(level: u8, inlines: Vec<Inline>, ids: &mut Ids) -> AnyElement {
    let content = inline_elements(inlines, ids);
    let id = ElementId::from(("heading", ids.next()));
    let shown_level = usize::from(level) + 2;
    div()
        .id(id)
        .role(Role::Heading)
        .aria_level(shown_level.min(6))
        .look(heading_look_of(level))
        .child(content)
        .into_any_element()
}

fn code_element(fence_language: Option<String>, code: String, ids: &mut Ids) -> AnyElement {
    let language = language_of(fence_language);
    let group = CodeBlockGroup::new()
        .child(CodeBlockLanguage::new().child(language.clone()))
        .child(CodeBlockCopyButton::new().code(code.clone()));
    CodeBlock::new()
        .key(ids.next())
        .look(Look::new().my_1())
        .child(group)
        .child(CodeBlockCode::new().code(code).language(language))
        .into_any_element()
}

fn block_elements(blocks: Vec<Block>, ids: &mut Ids) -> Vec<AnyElement> {
    let mut elements = Vec::new();
    for block in blocks {
        elements.push(block_element(block, ids));
    }
    elements
}

fn checkbox_element(is_checked: bool) -> gpui::Div {
    let check = is_checked.then(|| CheckIcon::new().look(Look::new().size(px(10.0))));
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .size(px(13.0))
        .mt(px(5.0))
        .mr(px(4.0))
        .rounded(px(2.5))
        .border_1()
        .border_color(theme().foreground.opacity(0.3))
        .bg(theme().foreground.opacity(0.06))
        .text_color(theme().muted_foreground)
        .children(check)
}

fn bullet() -> AnyElement {
    let dot = Look::new()
        .absolute()
        .left(rems(0.375))
        .using(|look, vars| look.top(vars.lh(0.5) - px(2.5)))
        .size(px(5.0))
        .rounded_full()
        .bg(theme().muted_foreground);
    div().look(dot).into_any_element()
}

fn marker_of(is_ordered: bool, number: u64) -> AnyElement {
    if is_ordered {
        return format!("{number}.").into_any_element();
    }
    bullet()
}

fn item_element(marker: AnyElement, item: ListItem, ids: &mut Ids) -> gpui::Div {
    let marker = div()
        .look(Look::new().tabular())
        .relative()
        .flex_shrink_0()
        .min_w_5()
        .pr(px(6.0))
        .text_right()
        .text_color(theme().muted_foreground)
        .child(marker);
    let checkbox = item.checked.map(checkbox_element);
    let content = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .children(block_elements(item.blocks, ids));
    div().flex().child(marker).children(checkbox).child(content)
}

fn list_element(is_ordered: bool, start: u64, items: Vec<ListItem>, ids: &mut Ids) -> AnyElement {
    let mut rows = Vec::new();
    for (number, item) in (start..).zip(items) {
        let marker = marker_of(is_ordered, number);
        rows.push(item_element(marker, item, ids));
    }
    let id = ElementId::from(("list", ids.next()));
    div()
        .id(id)
        .role(Role::List)
        .flex()
        .flex_col()
        .gap_1()
        .children(rows)
        .into_any_element()
}

fn aligned(look: Look, align: Align) -> Look {
    match align {
        Align::None | Align::Left => look.text_left(),
        Align::Center => look.text_center(),
        Align::Right => look.text_right(),
    }
}

fn row_cells_of(
    aligns: &[Align],
    row: Vec<Vec<Inline>>,
    look: &Look,
    ids: &mut Ids,
) -> Vec<AnyElement> {
    let mut cells = Vec::new();
    for (align, inlines) in aligns.iter().zip(row) {
        let cell = inline_elements(inlines, ids).look(aligned(look.clone(), *align));
        cells.push(cell.into_any_element());
    }
    cells
}

fn table_element(
    aligns: Vec<Align>,
    head: Vec<Vec<Inline>>,
    rows: Vec<Vec<Vec<Inline>>>,
    ids: &mut Ids,
) -> AnyElement {
    let mut cells = row_cells_of(&aligns, head, &table_head(), ids);
    for row in rows {
        cells.extend(row_cells_of(&aligns, row, &table_cell(), ids));
    }
    let columns = vec![Track::Auto; aligns.len()];
    let table = Look::new()
        .grid()
        .grid_columns(&columns)
        .min_w_full()
        .flex_shrink_0()
        .text_size(px(13.0))
        .tabular();
    let id = ElementId::from(("table", ids.next()));
    div()
        .id(id)
        .flex()
        .w_full()
        .overflow_x_scroll()
        .child(div().look(table).children(cells))
        .into_any_element()
}

fn block_element(block: Block, ids: &mut Ids) -> AnyElement {
    match block {
        Block::Heading { level, inlines } => heading_element(level, inlines, ids),
        Block::Paragraph(inlines) => inline_elements(inlines, ids).into_any_element(),
        Block::Code { language, code } => code_element(language, code, ids),
        Block::Quote(blocks) => div()
            .look(quote())
            .children(block_elements(blocks, ids))
            .into_any_element(),
        Block::List {
            is_ordered,
            start,
            items,
            ..
        } => list_element(is_ordered, start, items, ids),
        Block::Rule => div()
            .h(theme().hairline)
            .bg(theme().border)
            .into_any_element(),
        Block::Table { aligns, head, rows } => table_element(aligns, head, rows, ids),
    }
}

pub struct Markdown {
    key: Key,
    text: SharedString,
    look: Look,
}

component!(Markdown);
ndekoui_gpui::default_new!(Markdown);

impl Markdown {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: SharedString::default(),
            look: Look::new(),
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Markdown {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let blocks = blocks_of(&self.text);
        let mut ids = Ids::default();
        div()
            .look(cn([markdown(), self.look]))
            .children(block_elements(blocks, &mut ids))
    }
}
