use std::ops::Range;

use gpui::{ClickEvent, HighlightStyle, StyledText};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn row_look() -> Look {
    Look::new()
        .h_auto()
        .w_full()
        .justify_start()
        .py_2()
        .text_left()
        .font_weight(FontWeight::NORMAL)
}

fn end_of_characters(text: &str, count: usize) -> Option<usize> {
    let starts = text.char_indices().map(|(index, _)| index);
    let mut boundaries = starts.chain(std::iter::once(text.len()));
    boundaries.nth(count)
}

fn matched_range_of(content: &str, highlight: &str) -> Option<Range<usize>> {
    let lower_highlight = highlight.to_lowercase();
    let length = highlight.chars().count();
    for (start, _) in content.char_indices() {
        let rest = &content[start..];
        let end = end_of_characters(rest, length)?;
        let is_match = rest[..end].to_lowercase() == lower_highlight;
        if is_match {
            return Some(start..start + end);
        }
    }
    None
}

fn highlighted_text(content: SharedString, highlight: &str) -> impl IntoElement {
    let matched = matched_range_of(&content, highlight);
    let accent = HighlightStyle {
        color: Some(theme().primary_ink),
        font_weight: Some(FontWeight::MEDIUM),
        ..HighlightStyle::default()
    };
    let highlights = matched.map(|range| (range, accent));
    let text = StyledText::new(content).with_highlights(highlights);
    div()
        .min_w_0()
        .text_color(theme().muted_foreground)
        .child(text)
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

impl SuggestionLook {
    fn variant(self) -> ButtonVariant {
        if self == Self::Pill {
            return ButtonVariant::Outline;
        }
        ButtonVariant::Ghost
    }

    fn size(self) -> ButtonSize {
        if self == Self::Pill {
            return ButtonSize::Default;
        }
        ButtonSize::Sm
    }

    fn look(self) -> Look {
        match self {
            Self::Pill => Look::new().font_weight(FontWeight::NORMAL),
            Self::Row => row_look(),
            Self::TextRow => row_look().gap_0(),
        }
    }
}

pub struct PromptSuggestion {
    key: Key,
    highlight: Option<SharedString>,
    text: Option<SharedString>,
    variant: Option<ButtonVariant>,
    size: Option<ButtonSize>,
    look: Look,
    disabled: bool,
    on_click: Option<Callback<ClickEvent>>,
    children: Vec<AnyElement>,
}

component!(PromptSuggestion);
ndekoui_gpui::default_new!(PromptSuggestion);

impl PromptSuggestion {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            highlight: None,
            text: None,
            variant: None,
            size: None,
            look: Look::new(),
            disabled: false,
            on_click: None,
            children: Vec::new(),
        }
    }

    pub fn highlight(mut self, highlight: impl Into<SharedString>) -> Self {
        self.highlight = Some(highlight.into());
        self
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    pub fn variant(mut self, variant: impl Into<Option<ButtonVariant>>) -> Self {
        self.variant = variant.into();
        self
    }

    pub fn size(mut self, size: impl Into<Option<ButtonSize>>) -> Self {
        self.size = size.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_click = Some(Callback::new(on_click));
        self
    }
}

impl ParentElement for PromptSuggestion {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PromptSuggestion {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let highlight = self.highlight.unwrap_or_default();
        let highlight = highlight.trim();
        let is_highlight_mode = !highlight.is_empty();
        let look = look_of(is_highlight_mode, self.text.is_some());
        let is_text_row = look == SuggestionLook::TextRow;
        let text = self.text.map(|text| {
            if is_text_row {
                return highlighted_text(text, highlight).into_any_element();
            }
            text.into_any_element()
        });
        let on_click = self.on_click;
        Button::new()
            .r#type("button")
            .variant(self.variant.unwrap_or(look.variant()))
            .size(self.size.unwrap_or(look.size()))
            .disabled(self.disabled)
            .look(cn([look.look(), self.look]))
            .when_some(on_click, |button, on_click| {
                button.on_click(move |event| on_click.call(event))
            })
            .children(self.children)
            .children(text)
    }
}
