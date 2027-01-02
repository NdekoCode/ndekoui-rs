use gpui::prelude::*;
use gpui::{App, SharedString, Window, div};
use ndekoui_gpui::theme::theme;

use crate::components::ui::badge::{Badge, BadgeVariant};

#[derive(IntoElement)]
pub struct PriceTag {
    amount: SharedString,
    before: Option<SharedString>,
}

impl PriceTag {
    pub fn new(amount: impl Into<SharedString>) -> Self {
        Self {
            amount: amount.into(),
            before: None,
        }
    }

    /// The amount before a discount, struck through.
    pub fn before(mut self, before: impl Into<SharedString>) -> Self {
        self.before = Some(before.into());
        self
    }
}

impl RenderOnce for PriceTag {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let badge = Badge::new()
            .variant(BadgeVariant::Success)
            .child(self.amount);
        let before = self.before.map(|before| {
            div()
                .text_xs()
                .line_through()
                .text_color(theme().muted_foreground)
                .child(before)
        });
        div()
            .flex()
            .items_center()
            .gap_1p5()
            .child(badge)
            .children(before)
    }
}
