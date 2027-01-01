use gpui::prelude::*;
use gpui::{App, FontWeight, IntoElement, RenderOnce, SharedString, Window, div, px};

use ndekoui_gpui::theme::{Theme, ring};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Outline,
}

#[derive(IntoElement)]
pub struct Badge {
    text: SharedString,
    variant: BadgeVariant,
}

impl Badge {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            variant: BadgeVariant::default(),
        }
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let badge = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .h(px(20.0))
            .px(px(6.0))
            .rounded(px(8.0))
            .text_size(px(12.0))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .child(self.text);
        match self.variant {
            BadgeVariant::Default => badge
                .bg(theme.primary.opacity(0.1))
                .text_color(theme.primary_ink),
            BadgeVariant::Secondary => badge
                .bg(theme.foreground.opacity(0.06))
                .text_color(theme.muted_foreground),
            BadgeVariant::Outline => badge
                .bg(theme.card)
                .text_color(theme.foreground)
                .shadow(vec![ring(theme.border, px(1.0))]),
        }
    }
}
