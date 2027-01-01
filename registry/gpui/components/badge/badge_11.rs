use ndekoui_gpui::checkbox::{Checkbox, CheckboxIndicator};
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::focus_ring;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::badge::{BadgeVariant, badge_variants};

fn mark_look() -> Look {
    Look::new()
        .flex()
        .transition(Moves::MOVE | Moves::OPACITY, 150, Curve::OutStrong)
        .starting(|look| look.scale(0.6).opacity(0.0))
        .ending(|look| look.scale(0.6).opacity(0.0).transition_duration(100))
}

fn unchecked_look() -> Look {
    Look::new()
        .cursor_pointer()
        .transition(Moves::COLORS, 150, Curve::Default)
        .select_none()
        .when_data("unchecked", |look| {
            look.bg(theme().foreground.opacity(0.06))
                .text_color(theme().muted_foreground)
        })
}

pub struct Badge11 {
    key: Key,
}

component!(Badge11);
ndekoui_gpui::default_new!(Badge11);

#[allow(dead_code)]
impl Badge11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Badge11 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let badge_look = badge_variants(BadgeVariant::Default);
        let look = cn([badge_look, unchecked_look(), focus_ring()]);
        Checkbox::new().look(look).default_checked(true).child(
            AnimatedSize::new()
                .axis(SizeAxis::Width)
                .r#as(AnimatedSizeAs::Span)
                .content_look(Look::new().flex().items_center().gap_1())
                .child(
                    CheckboxIndicator::new()
                        .look(mark_look())
                        .child(CheckIcon::new().stroke_width(2.5)),
                )
                .child("Remote"),
        )
    }
}
