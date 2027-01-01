use std::ops::Range;

use gpui::{HighlightStyle, StyledText};
use ndekoui_gpui::json::{JsonTokenKind, JsonValue};
#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_gpui::json::{json_text_of, json_tokens_of};
use ndekoui_gpui::prelude::*;

fn json_view() -> Look {
    let theme = theme();
    let ink = theme.foreground;
    Look::new()
        .overflow_x_scroll()
        .rounded(theme.radius_lg)
        .bg(ink.opacity(0.03))
        .p_2p5()
        .font_family(MONO)
        .text_size(rems(0.75))
        .line_height(relative(1.625))
        .whitespace_nowrap()
        .dark(move |look| look.bg(ink.opacity(0.05)))
}

fn ink_of(kind: JsonTokenKind) -> Option<Hsla> {
    let theme = theme();
    match kind {
        JsonTokenKind::Key => Some(theme.foreground),
        JsonTokenKind::String => Some(theme.primary_ink),
        JsonTokenKind::Number => Some(theme.muted_foreground),
        JsonTokenKind::Literal => Some(theme.muted_foreground),
        JsonTokenKind::Mark => Some(theme.muted_foreground.opacity(0.6)),
        JsonTokenKind::Space => None,
    }
}

fn inks_of(source: &str) -> Vec<(Range<usize>, HighlightStyle)> {
    let mut inks = Vec::new();
    let mut start = 0;
    for token in json_tokens_of(source) {
        let end = start + token.text.len();
        if let Some(ink) = ink_of(token.kind) {
            inks.push((start..end, ink.into()));
        }
        start = end;
    }
    inks
}

pub struct JsonView {
    key: Key,
    value: Option<JsonValue>,
    look: Look,
}

component!(JsonView);

#[allow(dead_code, reason = "a project uses only some of them")]
impl JsonView {
    #[track_caller]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: None,
            look: Look::new(),
        }
    }

    pub fn value(mut self, value: impl Into<Option<JsonValue>>) -> Self {
        self.value = value.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for JsonView {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let source = json_text_of(self.value.as_ref());
        let inks = inks_of(&source);
        let code = StyledText::new(source).with_highlights(inks);
        div()
            .id("json-view")
            .look(cn([json_view(), self.look]))
            .child(div().flex_shrink_0().child(code))
    }
}
