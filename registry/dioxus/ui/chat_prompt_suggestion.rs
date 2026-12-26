use dioxus::core::HasAttributes;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::button::{Button, ButtonProps, ButtonSize, ButtonVariant};

const ROW: &str = "h-auto w-full justify-start py-2 text-start font-normal";

struct HighlightParts {
    before: String,
    matched: String,
    after: String,
}

fn end_of_characters(text: &str, count: usize) -> Option<usize> {
    let starts = text.char_indices().map(|(index, _)| index);
    let mut boundaries = starts.chain(std::iter::once(text.len()));
    boundaries.nth(count)
}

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

#[derive(Clone, Copy, PartialEq, Eq)]
enum SuggestionLook {
    Pill,
    Row,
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

#[component]
pub fn PromptSuggestion(
    #[props(into)] highlight: Option<String>,
    #[props(into)] text: Option<String>,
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
