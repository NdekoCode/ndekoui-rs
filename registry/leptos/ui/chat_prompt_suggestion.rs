// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
//! A prompt to start from, as a pill or as a list row that marks the typed
//! match.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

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

/// A text as a text only when it has one: Leptos writes an empty text as a
/// space on the server.
fn shown_text_of(text: String) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    Some(text)
}

/// The suggestion's text with the typed match marked.
fn highlighted_text(content: String, highlight: &str) -> AnyView {
    let parts = highlight_parts_of(&content, highlight);
    let Some(parts) = parts else {
        return view! {
            <span class="text-muted-foreground whitespace-pre-wrap">{shown_text_of(content)}</span>
        }
        .into_any();
    };

    view! {
        <span class="whitespace-pre-wrap">
            <span class="text-muted-foreground">{shown_text_of(parts.before)}</span>
            <span class="text-primary-ink font-medium">{shown_text_of(parts.matched)}</span>
            <span class="text-muted-foreground">{shown_text_of(parts.after)}</span>
        </span>
    }
    .into_any()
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

/// A prompt to start from. With `highlight`, the pill turns into a list
/// row; a row with `text` marks where the typed text matches in it.
/// Attributes added with `attr:` land on the button.
#[component]
pub fn PromptSuggestion(
    /// Turns the pill into a list row that marks where the typed text
    /// matches.
    #[prop(into, optional)]
    highlight: MaybeProp<String>,
    /// The suggestion as text, where React takes a text child: the row
    /// marks the typed match in it. Other content goes in the children.
    #[prop(into, optional)]
    text: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<ButtonVariant>,
    #[prop(into, optional)] size: MaybeProp<ButtonSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let trimmed_highlight = Memo::new(move |_| trimmed_highlight_of(highlight.get()));
    let look = Memo::new(move |_| {
        let is_highlight_mode = trimmed_highlight.with(|highlight| !highlight.is_empty());
        let is_text_content = text.with(Option::is_some);
        look_of(is_highlight_mode, is_text_content)
    });
    let chosen_variant = Signal::derive(move || variant_of(look.get(), variant.get()));
    let chosen_size = Signal::derive(move || size_of(look.get(), size.get()));
    let classes = Signal::derive(move || class_of(look.get(), class.get()));
    let text_content = move || {
        let content = text.get()?;
        let is_text_row = look.get() == SuggestionLook::TextRow;
        if !is_text_row {
            return Some(shown_text_of(content).into_any());
        }
        let highlight = trimmed_highlight.get();
        Some(highlighted_text(content, &highlight))
    };
    let child_content = children.map(|children| children());

    view! {
        <Button
            r#type="button"
            variant=chosen_variant
            size=chosen_size
            class=classes
            disabled=disabled
            nostrip:on_click=on_click
        >
            {child_content}
            {text_content}
        </Button>
    }
}
