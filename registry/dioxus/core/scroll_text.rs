use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    ScrollContainer, ScrollOffset, offset_literal, scroll_script, use_page_script,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

const DEFAULT_OFFSET: ScrollOffset = ["start 0.85", "end 0.5"];

/// Lights up the pieces of the text one after the other: each one takes an
/// even share of the scroll. Under reduced motion they are all lit.
const LIGHT_UP: &str = r#"
const reducesMotion = __REDUCED__;
const mode = '__MODE__';
const offset = __OFFSET__;
const words = [...element.lastElementChild.children];
let pieces = words;
if (mode === 'character') {
  pieces = words.flatMap((word) => [...word.children]);
}
if (mode === 'highlight') {
  pieces = words.map((word) => word.firstElementChild);
}
function light(piece, index, progress) {
  const range = [index / pieces.length, (index + 1) / pieces.length];
  if (mode === 'highlight') {
    const scale = mapRange(progress, range, [0, 1]);
    piece.style.transform = scaleTransform('scaleX', scale);
    return;
  }
  piece.style.opacity = mapRange(progress, range, [0.18, 1]);
}
function draw(progress) {
  pieces.forEach((piece, index) => light(piece, index, progress));
}
if (reducesMotion) {
  draw(1);
} else {
  followScroll(container, () => draw(progressThrough(element, offset)));
}
"#;

/// What lights up as the text is scrolled through.
#[allow(dead_code, reason = "an app uses only some of the modes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollTextMode {
    /// One word after the other.
    #[default]
    Word,
    /// One character after the other.
    Character,
    /// A highlight drawn behind each word.
    Highlight,
}

impl ScrollTextMode {
    /// The mode as the script knows it.
    fn name(self) -> &'static str {
        match self {
            Self::Word => "word",
            Self::Character => "character",
            Self::Highlight => "highlight",
        }
    }
}

/// The element that holds the text.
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

/// A word, with the space that follows it.
#[derive(Clone, PartialEq)]
struct Word {
    text: String,
    trailing_space: String,
}

impl Word {
    fn with_space(&self) -> String {
        format!("{}{}", self.text, self.trailing_space)
    }
}

/// The words of a text.
fn words_of(text: &str) -> Vec<Word> {
    let mut words = Vec::new();
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        let word_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let (word, after) = rest.split_at(word_end);
        let next = after.trim_start();
        let space_length = after.len() - next.len();
        words.push(Word {
            text: word.to_string(),
            trailing_space: after[..space_length].to_string(),
        });
        rest = next;
    }
    words
}

/// A word at the start of the scroll, which the script lights up.
#[component]
fn DrawnWord(word: Word, mode: ScrollTextMode) -> Element {
    match mode {
        ScrollTextMode::Word => rsx! {
            span { style: "opacity:0.18", {word.with_space()} }
        },
        ScrollTextMode::Highlight => rsx! {
            span { class: "relative",
                span {
                    class: "bg-primary/15 absolute inset-x-0 inset-y-[0.1em] -z-10 origin-left",
                    style: "transform:scaleX(0)",
                }
                {word.with_space()}
            }
        },
        ScrollTextMode::Character => rsx! {
            span {
                for (index , character) in word.text.chars().enumerate() {
                    span { key: "{index}", style: "opacity:0.18", "{character}" }
                }
                {word.trailing_space}
            }
        },
    }
}

/// A text that lights up word by word, or character by character, as it is
/// scrolled through. Screen readers get it whole. Under reduced motion it
/// is drawn lit.
#[component]
pub fn ScrollText(
    /// The text.
    #[props(into)]
    text: String,
    #[props(default)] mode: ScrollTextMode,
    /// The element that holds the text: a paragraph by default.
    #[props(default)]
    r#as: ScrollTextTag,
    /// Where in the scrolling area the text starts and ends lighting up.
    #[props(default = DEFAULT_OFFSET)]
    offset: ScrollOffset,
    /// The scrolling area to follow, instead of the page.
    container_ref: Option<ScrollContainer>,
    #[props(into)] class: Option<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduced = should_reduce_motion().to_string();
    let words = words_of(&text);
    let body = LIGHT_UP.replace("__REDUCED__", &reduced);
    let body = body.replace("__MODE__", mode.name());
    let body = body.replace("__OFFSET__", &offset_literal(offset));
    // The script finds the words once, so new words start a new one.
    let word_count = words.len();
    let character_count = text.chars().count();
    let body = format!("// {word_count} words, {character_count} characters{body}");
    let source = scroll_script(container_ref, &body);
    let page = use_page_script(&source, |_: ()| {});
    let mark = page.mark();
    let onmounted = move |event| page.on_mounted(event);
    let caller_class = class.unwrap_or_default();
    let class = cn(&["isolate", &caller_class]);
    let content = rsx! {
        span { class: "sr-only", {text} }
        span { "aria-hidden": "true",
            for (index , word) in words.into_iter().enumerate() {
                DrawnWord { key: "{index}", word, mode }
            }
        }
    };

    match r#as {
        ScrollTextTag::P => rsx! {
            p { "data-ndekoui-script": mark, onmounted, class, {content} }
        },
        ScrollTextTag::H1 => rsx! {
            h1 { "data-ndekoui-script": mark, onmounted, class, {content} }
        },
        ScrollTextTag::H2 => rsx! {
            h2 { "data-ndekoui-script": mark, onmounted, class, {content} }
        },
        ScrollTextTag::H3 => rsx! {
            h3 { "data-ndekoui-script": mark, onmounted, class, {content} }
        },
        ScrollTextTag::H4 => rsx! {
            h4 { "data-ndekoui-script": mark, onmounted, class, {content} }
        },
        ScrollTextTag::Blockquote => rsx! {
            blockquote { "data-ndekoui-script": mark, onmounted, class, {content} }
        },
        ScrollTextTag::Div => rsx! {
            div { "data-ndekoui-script": mark, onmounted, class, {content} }
        },
        ScrollTextTag::Span => rsx! {
            span { "data-ndekoui-script": mark, onmounted, class, {content} }
        },
    }
}
