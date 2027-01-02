use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

const MARKERS: [&str; 3] = ["**", "_", "`"];

pub const BOLD: &str = "**";

pub const ITALIC: &str = "_";

pub const CODE: &str = "`";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BlockKind {
    #[default]
    Text,
    Heading,
    Subheading,
    Bullet,
    Number,
    Check,
    Quote,
}

impl BlockKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Text => "Text",
            Self::Heading => "Heading",
            Self::Subheading => "Subheading",
            Self::Bullet => "Bulleted list",
            Self::Number => "Numbered list",
            Self::Check => "Checklist",
            Self::Quote => "Quote",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Text => "Plain paragraph",
            Self::Heading => "Type # and a space",
            Self::Subheading => "Type ## and a space",
            Self::Bullet => "Type - and a space",
            Self::Number => "Type 1. and a space",
            Self::Check => "Type [] and a space",
            Self::Quote => "Type > and a space",
        }
    }

    pub fn look(self) -> Look {
        match self {
            Self::Heading => Look::new()
                .text_lg()
                .line_height(rems(1.75))
                .font_weight(FontWeight::SEMIBOLD),
            Self::Subheading => Look::new()
                .text_size(px(15.0))
                .line_height(rems(1.5))
                .font_weight(FontWeight::SEMIBOLD),
            Self::Quote => Look::new()
                .text_sm()
                .line_height(rems(1.5))
                .text_color(theme().muted_foreground),
            _ => Look::new().text_sm().line_height(rems(1.5)),
        }
    }

    fn follows(self) -> Self {
        match self {
            Self::Bullet | Self::Number | Self::Check => self,
            _ => Self::Text,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    pub id: u32,
    pub kind: BlockKind,
    pub text: String,
    pub is_done: bool,
}

impl Block {
    pub fn new(id: u32, kind: BlockKind, text: &str) -> Self {
        Self {
            id,
            kind,
            text: text.to_string(),
            is_done: false,
        }
    }

    pub fn done(self) -> Self {
        Self {
            is_done: true,
            ..self
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    pub text: String,
    pub is_bold: bool,
    pub is_italic: bool,
    pub is_code: bool,
}

impl Span {
    /// Its words, for a sentence that breaks inside it too.
    pub fn words(&self) -> Vec<AnyElement> {
        let is_marked = self.is_code || self.is_bold || self.is_italic;
        if is_marked {
            return html::words(&self.text, self.look());
        }
        vec![SharedString::from(self.text.clone()).into_any_element()]
    }

    pub fn look(&self) -> Look {
        match (self.is_code, self.is_bold, self.is_italic) {
            (true, _, _) => Look::new()
                .bg(theme().foreground.opacity(0.06))
                .rounded(theme().radius_sm)
                .px_1()
                .py_0p5()
                .font_family(MONO)
                .using(|look, vars| look.text_size(vars.em(0.9))),
            (_, true, true) => Look::new().font_weight(FontWeight::SEMIBOLD).italic(),
            (_, true, false) => Look::new().font_weight(FontWeight::SEMIBOLD),
            (_, false, true) => Look::new().italic(),
            _ => Look::new(),
        }
    }
}

#[derive(Clone)]
struct Mark {
    marker: &'static str,
    start: usize,
    end: usize,
}

fn mark_of(text: &str, marker: &'static str) -> Option<Mark> {
    let start = text.find(marker)?;
    let inner_start = start + marker.len();
    let length = text[inner_start..].find(marker)?;
    if length == 0 {
        return None;
    }
    Some(Mark {
        marker,
        start,
        end: inner_start + length,
    })
}

fn push_spans(text: &str, look: &Span, spans: &mut Vec<Span>) {
    if text.is_empty() {
        return;
    }
    let marks = MARKERS.iter().filter_map(|marker| mark_of(text, marker));
    let first = marks.min_by_key(|mark| mark.start);
    let Some(mark) = first.filter(|_| !look.is_code) else {
        spans.push(Span {
            text: text.to_string(),
            ..look.clone()
        });
        return;
    };
    let size = mark.marker.len();
    let inner_look = Span {
        is_bold: look.is_bold || mark.marker == BOLD,
        is_italic: look.is_italic || mark.marker == ITALIC,
        is_code: mark.marker == CODE,
        ..look.clone()
    };
    push_spans(&text[..mark.start], look, spans);
    push_spans(&text[mark.start + size..mark.end], &inner_look, spans);
    push_spans(&text[mark.end + size..], look, spans);
}

pub fn spans_of(text: &str) -> Vec<Span> {
    let plain = Span {
        text: String::new(),
        is_bold: false,
        is_italic: false,
        is_code: false,
    };
    let mut spans = Vec::new();
    push_spans(text, &plain, &mut spans);
    spans
}

pub fn plain_text_of(text: &str) -> String {
    let spans = spans_of(text);
    spans.into_iter().map(|span| span.text).collect()
}

pub fn units_of(text: &str) -> usize {
    text.encode_utf16().count()
}

pub fn byte_index_of(text: &str, units: usize) -> usize {
    let mut counted = 0;
    for (index, letter) in text.char_indices() {
        if counted >= units {
            return index;
        }
        counted += letter.len_utf16();
    }
    text.len()
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextEdit {
    pub text: String,
    pub start: usize,
    pub end: usize,
}

pub fn is_marked(text: &str, start: usize, end: usize, marker: &str) -> bool {
    let from = byte_index_of(text, start);
    let to = byte_index_of(text, end);
    let opens = text[..from].ends_with(marker);
    let closes = text[to..].starts_with(marker);
    opens && closes
}

pub fn toggle_mark(text: &str, start: usize, end: usize, marker: &str) -> TextEdit {
    let from = byte_index_of(text, start);
    let to = byte_index_of(text, end);
    let size = marker.len();
    let chosen = &text[from..to];
    if is_marked(text, start, end, marker) {
        let head = &text[..from - size];
        let tail = &text[to + size..];
        return TextEdit {
            text: format!("{head}{chosen}{tail}"),
            start: start - size,
            end: end - size,
        };
    }
    let head = &text[..from];
    let tail = &text[to..];
    TextEdit {
        text: format!("{head}{marker}{chosen}{marker}{tail}"),
        start: start + size,
        end: end + size,
    }
}

const PREFIXES: [(&str, BlockKind); 6] = [
    ("# ", BlockKind::Heading),
    ("## ", BlockKind::Subheading),
    ("- ", BlockKind::Bullet),
    ("1. ", BlockKind::Number),
    ("[] ", BlockKind::Check),
    ("> ", BlockKind::Quote),
];

fn typed_kind_of(text: &str) -> Option<(BlockKind, &str)> {
    PREFIXES.iter().find_map(|(prefix, kind)| {
        let rest = text.strip_prefix(prefix)?;
        Some((*kind, rest))
    })
}

pub fn index_of(blocks: &[Block], id: u32) -> Option<usize> {
    blocks.iter().position(|block| block.id == id)
}

pub fn next_id_of(blocks: &[Block]) -> u32 {
    let highest = blocks.iter().map(|block| block.id).max();
    highest.unwrap_or(0) + 1
}

pub fn write_text(blocks: &mut [Block], id: u32, text: &str) -> bool {
    let found = blocks.iter_mut().find(|block| block.id == id);
    let Some(block) = found else {
        return false;
    };
    let is_plain = block.kind == BlockKind::Text;
    let typed = typed_kind_of(text).filter(|_| is_plain);
    if let Some((kind, rest)) = typed {
        block.kind = kind;
        block.text = rest.to_string();
        return true;
    }
    block.text = text.to_string();
    false
}

pub fn set_kind(blocks: &mut [Block], id: u32, kind: BlockKind) {
    let found = blocks.iter_mut().find(|block| block.id == id);
    if let Some(block) = found {
        block.kind = kind;
        block.is_done = false;
    }
}

pub fn toggled_kind_of(current: BlockKind, picked: BlockKind) -> BlockKind {
    if current == picked {
        return BlockKind::Text;
    }
    picked
}

pub fn split_block(blocks: &mut Vec<Block>, id: u32, start: usize, end: usize) -> Option<u32> {
    let index = index_of(blocks, id)?;
    let new_id = next_id_of(blocks);
    let block = blocks.get_mut(index)?;
    let is_empty_item = block.text.is_empty() && block.kind != BlockKind::Text;
    if is_empty_item {
        block.kind = BlockKind::Text;
        return None;
    }
    let from = byte_index_of(&block.text, start);
    let to = byte_index_of(&block.text, end);
    let rest = block.text[to..].to_string();
    block.text.truncate(from);
    let kind = block.kind.follows();
    let next = Block::new(new_id, kind, &rest);
    blocks.insert(index + 1, next);
    Some(new_id)
}

pub fn merge_back(blocks: &mut Vec<Block>, id: u32) -> Option<(u32, usize)> {
    let index = index_of(blocks, id)?;
    let block = blocks.get_mut(index)?;
    if block.kind != BlockKind::Text {
        block.kind = BlockKind::Text;
        return Some((id, 0));
    }
    if index == 0 {
        return None;
    }
    let removed = blocks.remove(index);
    let previous = blocks.get_mut(index - 1)?;
    let caret = units_of(&previous.text);
    previous.text.push_str(&removed.text);
    Some((previous.id, caret))
}

pub fn number_of(blocks: &[Block], id: u32) -> usize {
    let Some(index) = index_of(blocks, id) else {
        return 1;
    };
    let before = blocks[..index].iter().rev();
    let run = before.take_while(|block| block.kind == BlockKind::Number);
    run.count() + 1
}

pub fn word_count_of(blocks: &[Block]) -> usize {
    blocks
        .iter()
        .map(|block| plain_text_of(&block.text).split_whitespace().count())
        .sum()
}
