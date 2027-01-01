use std::ops::Range;

use gpui::Role;
use ndekoui_gpui::frames::use_page_scroll;
use ndekoui_gpui::letters::{LetterMove, LetterPart, Letters, letter_parts};
use ndekoui_gpui::motion::{Carry, ScrollContainer, ScrollOffset, map_range, use_scroll_through};
use ndekoui_gpui::prelude::*;

const DEFAULT_OFFSET: ScrollOffset = ["start 0.85", "end 0.5"];

const DIMMED: f64 = 0.18;

const HIGHLIGHT_INSET: f32 = 0.1;

#[allow(dead_code, reason = "an app uses only some of the modes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollTextMode {
    #[default]
    Word,
    Character,
    Highlight,
}

#[allow(dead_code, reason = "an app uses only some of the tags")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollTextTag {
    #[default]
    P,
    H1,
    H2,
    H3,
    H4,
    Blockquote,
    Div,
    Span,
}

impl ScrollTextTag {
    fn role(self) -> Role {
        match self {
            Self::P => Role::Paragraph,
            Self::H1 | Self::H2 | Self::H3 | Self::H4 => Role::Heading,
            Self::Blockquote => Role::Blockquote,
            Self::Div | Self::Span => Role::Label,
        }
    }

    fn level(self) -> Option<usize> {
        match self {
            Self::H1 => Some(1),
            Self::H2 => Some(2),
            Self::H3 => Some(3),
            Self::H4 => Some(4),
            _ => None,
        }
    }
}

fn word_parts(text: &str) -> Vec<Range<usize>> {
    let mut parts = Vec::new();
    let mut start = 0;
    for word in text.split(' ') {
        let end = start + word.len();
        parts.push(start..end);
        start = end + 1;
    }
    parts
}

fn character_parts(text: &str) -> Vec<Range<usize>> {
    let mut parts = letter_parts(text);
    parts.retain(|part| &text[part.clone()] != " ");
    parts
}

/// Each piece has its turn while the page scrolls.
fn turn_of(index: usize, count: usize) -> [f64; 2] {
    let start = index as f64 / count as f64;
    let end = (index + 1) as f64 / count as f64;
    [start, end]
}

fn lit_text(text: SharedString, parts: Vec<Range<usize>>, progress: f64) -> Letters {
    let count = parts.len();
    let draw = move |part: LetterPart| {
        let opacity = map_range(progress, turn_of(part.index, count), [DIMMED, 1.0]);
        LetterMove {
            opacity: opacity as f32,
            ..LetterMove::REST
        }
    };
    Letters::new(text, parts, draw)
}

fn highlighted_text(text: &str, progress: f64) -> impl IntoElement {
    let words: Vec<&str> = text.split(' ').collect();
    let count = words.len();
    let mut row = div().flex().flex_wrap();
    for (index, word) in words.into_iter().enumerate() {
        let share = map_range(progress, turn_of(index, count), [0.0, 1.0]);
        let mark = Look::new()
            .absolute()
            .left_0()
            .w(relative(share as f32))
            .bg(theme().primary.opacity(0.15))
            .using(|look, vars| {
                let inset = vars.em(HIGHLIGHT_INSET);
                look.top(inset).bottom(inset)
            });
        let is_last = index + 1 == count;
        let mut shown = word.to_string();
        if !is_last {
            shown.push(' ');
        }
        let word = div()
            .relative()
            .child(div().look(mark))
            .child(div().relative().child(shown));
        row = row.child(word);
    }
    row
}

pub struct ScrollText {
    key: Key,
    text: SharedString,
    mode: ScrollTextMode,
    r#as: ScrollTextTag,
    offset: ScrollOffset,
    container_ref: Option<ScrollContainer>,
    look: Look,
}

component!(ScrollText);
ndekoui_gpui::default_new!(ScrollText);

impl ScrollText {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: SharedString::default(),
            mode: ScrollTextMode::default(),
            r#as: ScrollTextTag::default(),
            offset: DEFAULT_OFFSET,
            container_ref: None,
            look: Look::new(),
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    pub fn mode(mut self, mode: ScrollTextMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn r#as(mut self, tag: ScrollTextTag) -> Self {
        self.r#as = tag;
        self
    }

    pub fn offset(mut self, offset: ScrollOffset) -> Self {
        self.offset = offset;
        self
    }

    pub fn container_ref(mut self, container: ScrollContainer) -> Self {
        self.container_ref = Some(container);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ScrollText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let container = use_page_scroll(window, cx, self.container_ref);
        let through = use_scroll_through(window, cx, container, self.offset);
        let mut progress = through.progress();
        if should_reduce_motion {
            progress = 1.0;
        }
        let words: Vec<&str> = self.text.split_whitespace().collect();
        let text = SharedString::from(words.join(" "));
        let content = match self.mode {
            ScrollTextMode::Word => {
                let parts = word_parts(&text);
                lit_text(text, parts, progress).into_any_element()
            }
            ScrollTextMode::Character => {
                let parts = character_parts(&text);
                lit_text(text, parts, progress).into_any_element()
            }
            ScrollTextMode::Highlight => highlighted_text(&text, progress).into_any_element(),
        };
        div()
            .id("scroll-text")
            .role(self.r#as.role())
            .aria_label(self.text)
            .when_some(self.r#as.level(), |root, level| root.aria_level(level))
            .look(self.look)
            .child(content)
            .carried(through)
    }
}
