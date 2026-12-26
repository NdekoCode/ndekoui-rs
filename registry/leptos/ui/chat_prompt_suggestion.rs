use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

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

fn shown_text_of(text: String) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    Some(text)
}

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

#[component]
pub fn PromptSuggestion(
    #[prop(into, optional)] highlight: MaybeProp<String>,
    #[prop(into, optional)] text: MaybeProp<String>,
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
