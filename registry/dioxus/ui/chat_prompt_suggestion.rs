// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
//! A prompt to start from, as a pill or as a list row that marks the typed
//! match.

use dioxus::core::HasAttributes;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::button::{Button, ButtonProps, ButtonSize, ButtonVariant};

const ROW: &str = "h-auto w-full justify-start py-2 text-start font-normal";

/// A suggestion's text cut around the first place that holds the typed
/// text, whatever its case.
struct HighlightParts {
    before: String,
    matched: String,
    after: String,
}

/// The byte where the first `count` characters of `text` end, or none when
/// it has fewer.
fn end_of_characters(text: &str, count: usize) -> Option<usize> {
    let starts = text.char_indices().map(|(index, _)| index);
    let mut boundaries = starts.chain(std::iter::once(text.len()));
    boundaries.nth(count)
}

/// `content` cut around the first place that holds `highlight`, comparing
/// in lower case, or none when it never does.
fn highlight_parts_of(content: &str, highlight: &str) -> Option<HighlightParts> {
    let lower_highlight = highlight.to_lowercase();
    let length = highlight.chars().count();
    for (start, _) in content.char_indices() {
        let rest = &content[start..];
        let end = end_of_characters(rest, length)?;
        let (window, after) = rest.split_at(end);
        let is_match = window.to_lowercase() == lower_highlight;
        if !is_match {
            continue;
        }
        return Some(HighlightParts {
            before: content[..start].to_string(),
            matched: window.to_string(),
            after: after.to_string(),
        });
    }
    None
}

fn trimmed_highlight_of(highlight: Option<String>) -> String {
    let highlight = highlight.unwrap_or_default();
    highlight.trim().to_string()
}

/// The suggestion's text with the typed match marked.
#[component]
fn HighlightedText(content: String, highlight: String) -> Element {
    let parts = highlight_parts_of(&content, &highlight);
    let Some(parts) = parts else {
        return rsx! {
            span { class: "text-muted-foreground whitespace-pre-wrap", "{content}" }
        };
    };

    rsx! {
        span { class: "whitespace-pre-wrap",
            span { class: "text-muted-foreground", "{parts.before}" }
            span { class: "text-primary-ink font-medium", "{parts.matched}" }
            span { class: "text-muted-foreground", "{parts.after}" }
        }
    }
}

/// The way a suggestion shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SuggestionLook {
    /// A pill, with no highlight.
    Pill,
    /// A list row around other content.
    Row,
    /// A list row that marks the typed match in its text.
    TextRow,
}

fn look_of(is_highlight_mode: bool, is_text_content: bool) -> SuggestionLook {
    if !is_highlight_mode {
        return SuggestionLook::Pill;
    }
    if !is_text_content {
        return SuggestionLook::Row;
    }
    SuggestionLook::TextRow
}

fn variant_of(look: SuggestionLook, variant: Option<ButtonVariant>) -> ButtonVariant {
    if let Some(variant) = variant {
        return variant;
    }
    if look == SuggestionLook::Pill {
        return ButtonVariant::Outline;
    }
    ButtonVariant::Ghost
}

fn size_of(look: SuggestionLook, size: Option<ButtonSize>) -> ButtonSize {
    if let Some(size) = size {
        return size;
    }
    if look == SuggestionLook::Pill {
        return ButtonSize::Default;
    }
    ButtonSize::Sm
}

fn class_of(look: SuggestionLook, caller_class: Option<String>) -> String {
    let caller_classes = caller_class.unwrap_or_default();
    match look {
        SuggestionLook::Pill => cn(&["font-normal", &caller_classes]),
        SuggestionLook::Row => cn(&[ROW, &caller_classes]),
        SuggestionLook::TextRow => cn(&[ROW, "gap-0", &caller_classes]),
    }
}

/// The suggestion's text, with the typed match marked in a text row.
fn text_view_of(text: Option<String>, look: SuggestionLook, highlight: String) -> Element {
    let Some(content) = text else {
        return rsx! {};
    };
    let is_text_row = look == SuggestionLook::TextRow;
    if is_text_row {
        return rsx! {
            HighlightedText { content, highlight }
        };
    }
    rsx! { "{content}" }
}

/// A prompt to start from. With `highlight`, the pill turns into a list
/// row; a row with `text` marks where the typed text matches in it.
/// Attributes the caller adds land on the button.
#[component]
pub fn PromptSuggestion(
    /// Turns the pill into a list row that marks where the typed text
    /// matches.
    #[props(into)]
    highlight: Option<String>,
    /// The suggestion as text, where React takes a text child: the row
    /// marks the typed match in it. Other content goes in the children.
    #[props(into)]
    text: Option<String>,
    variant: Option<ButtonVariant>,
    size: Option<ButtonSize>,
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let trimmed_highlight = trimmed_highlight_of(highlight);
    let is_highlight_mode = !trimmed_highlight.is_empty();
    let is_text_content = text.is_some();
    let look = look_of(is_highlight_mode, is_text_content);
    let chosen_variant = variant_of(look, variant);
    let chosen_size = size_of(look, size);
    let classes = class_of(look, class);
    let text_view = text_view_of(text, look, trimmed_highlight);
    let content = rsx! {
        {children}
        {text_view}
    };
    // A component call takes no attribute spread, so the button's props
    // are built here to carry the caller's attributes.
    let mut builder = ButtonProps::builder()
        .r#type("button")
        .variant(chosen_variant)
        .size(chosen_size)
        .class(classes)
        .disabled(disabled)
        .onclick(onclick)
        .children(content);
    for attribute in attributes {
        builder = builder.push_attribute(
            attribute.name,
            attribute.namespace,
            attribute.value,
            attribute.volatile,
        );
    }
    let button = builder.build();

    rsx! {
        Button { ..button }
    }
}
