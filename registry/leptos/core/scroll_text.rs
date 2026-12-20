use leptos::html::{self, Div};
use leptos::prelude::*;
use ndekoui_leptos::motion::{
    ElementNode, ScrollOffset, map_range, scale_transform, use_scroll_progress,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

const DEFAULT_OFFSET: ScrollOffset = ["start 0.85", "end 0.5"];

const DIMMED_OPACITY: f64 = 0.18;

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
struct Word {
    text: String,
    trailing_space: String,
    /// How many characters come before it.
    first_character: usize,
}

impl Word {
    fn with_space(&self) -> String {
        format!("{}{}", self.text, self.trailing_space)
    }
}

/// The words of a text, and how many characters they have together.
fn words_of(text: &str) -> (Vec<Word>, usize) {
    let mut words = Vec::new();
    let mut character_count = 0;
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        let word_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let (word, after) = rest.split_at(word_end);
        let next = after.trim_start();
        let space_length = after.len() - next.len();
        words.push(Word {
            text: word.to_string(),
            trailing_space: after[..space_length].to_string(),
            first_character: character_count,
        });
        character_count += word.chars().count();
        rest = next;
    }
    (words, character_count)
}

/// The part of the scroll that lights up one piece out of `total`.
fn range_of(index: usize, total: usize) -> [f64; 2] {
    let next_index = index + 1;
    let start = index as f64 / total as f64;
    let end = next_index as f64 / total as f64;
    [start, end]
}

/// Lights its text up while the scroll goes through `range`.
#[component]
fn RevealSpan(
    progress: Signal<f64>,
    range: [f64; 2],
    is_static: Signal<bool>,
    text: String,
) -> impl IntoView {
    let style = move || {
        if is_static.get() {
            return String::new();
        }
        let opacity = map_range(progress.get(), range, [DIMMED_OPACITY, 1.0]);
        format!("opacity:{opacity}")
    };

    view! { <span style=style>{text}</span> }
}

/// Draws a highlight behind its text while the scroll goes through `range`.
#[component]
fn HighlightSpan(
    progress: Signal<f64>,
    range: [f64; 2],
    is_static: Signal<bool>,
    text: String,
) -> impl IntoView {
    let style = move || {
        if is_static.get() {
            return String::new();
        }
        let scale = map_range(progress.get(), range, [0.0, 1.0]);
        let transform = scale_transform("scaleX", scale);
        format!("transform:{transform}")
    };

    view! {
        <span class="relative">
            <span
                class="bg-primary/15 absolute inset-x-0 inset-y-[0.1em] -z-10 origin-left"
                style=style
            ></span>
            {text}
        </span>
    }
}

/// A text that lights up word by word, or character by character, as it is
/// scrolled through. Screen readers get it whole. Under reduced motion it
/// is drawn lit.
#[component]
pub fn ScrollText(
    /// The text.
    #[prop(into)]
    text: String,
    #[prop(optional)] mode: ScrollTextMode,
    /// The element that holds the text: a paragraph by default.
    #[prop(optional)]
    r#as: ScrollTextTag,
    /// Where in the scrolling area the text starts and ends lighting up.
    #[prop(default = DEFAULT_OFFSET)]
    offset: ScrollOffset,
    /// The scrolling area to follow, instead of the page.
    #[prop(optional)]
    container_ref: Option<NodeRef<Div>>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let node = ElementNode::new();
    let is_static = use_prefers_reduced_motion();
    let progress = use_scroll_progress(node, container_ref, offset);
    let (words, character_count) = words_of(&text);
    let word_count = words.len();
    let render_word = move |(index, word): (usize, Word)| {
        let word_range = range_of(index, word_count);
        match mode {
            ScrollTextMode::Word => view! {
                <RevealSpan
                    progress=progress
                    range=word_range
                    is_static=is_static
                    text=word.with_space()
                />
            }
            .into_any(),
            ScrollTextMode::Highlight => view! {
                <HighlightSpan
                    progress=progress
                    range=word_range
                    is_static=is_static
                    text=word.with_space()
                />
            }
            .into_any(),
            ScrollTextMode::Character => {
                let first_character = word.first_character;
                let characters = word.text.chars().enumerate();
                let spans = characters
                    .map(|(character_index, character)| {
                        let global_index = first_character + character_index;
                        let range = range_of(global_index, character_count);
                        view! {
                            <RevealSpan
                                progress=progress
                                range=range
                                is_static=is_static
                                text=character.to_string()
                            />
                        }
                    })
                    .collect_view();
                view! { <span>{spans} {word.trailing_space}</span> }.into_any()
            }
        }
    };
    let drawn_words = words.into_iter().enumerate().map(render_word);
    let content = view! {
        <span class="sr-only">{text}</span>
        <span aria-hidden="true">{drawn_words.collect_view()}</span>
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&["isolate", &caller_class])
    };

    match r#as {
        ScrollTextTag::P => html::p()
            .node_ref(node)
            .class(root_class)
            .child(content)
            .into_any(),
        ScrollTextTag::H1 => html::h1()
            .node_ref(node)
            .class(root_class)
            .child(content)
            .into_any(),
        ScrollTextTag::H2 => html::h2()
            .node_ref(node)
            .class(root_class)
            .child(content)
            .into_any(),
        ScrollTextTag::H3 => html::h3()
            .node_ref(node)
            .class(root_class)
            .child(content)
            .into_any(),
        ScrollTextTag::H4 => html::h4()
            .node_ref(node)
            .class(root_class)
            .child(content)
            .into_any(),
        ScrollTextTag::Blockquote => html::blockquote()
            .node_ref(node)
            .class(root_class)
            .child(content)
            .into_any(),
        ScrollTextTag::Div => html::div()
            .node_ref(node)
            .class(root_class)
            .child(content)
            .into_any(),
        ScrollTextTag::Span => html::span()
            .node_ref(node)
            .class(root_class)
            .child(content)
            .into_any(),
    }
}
