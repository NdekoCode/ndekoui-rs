use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const SHORT_SUMMARY: &str = "Three pages ship with the redesign.";

const FULL_SUMMARY: &str = concat!(
    "Three pages ship with the redesign: pricing, docs and the changelog.",
    " ",
    "Pricing gets one plan per row, docs get a search that reads the whole site, and the changelog groups entries by month.",
);

fn summary_of(is_expanded: bool) -> &'static str {
    if is_expanded {
        return FULL_SUMMARY;
    }
    SHORT_SUMMARY
}

fn toggle_label_of(is_expanded: bool) -> &'static str {
    if is_expanded {
        return "Show less";
    }
    "Read the full summary"
}

pub struct AnimatedSizeDemo {
    key: Key,
}

component!(AnimatedSizeDemo);
ndekoui_gpui::default_new!(AnimatedSizeDemo);

#[allow(dead_code)]
impl AnimatedSizeDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AnimatedSizeDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_expanded = use_signal(window, cx, || false);
        let summary = summary_of(is_expanded());
        let toggle_label = toggle_label_of(is_expanded());
        let toggle_summary = move |_| {
            let current = is_expanded();
            is_expanded.set(!current);
        };

        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w_80()
                    .flex_col()
                    .items_start()
                    .gap_3(),
            )
            .child(
                AnimatedSize::new().look(Look::new().w_full()).child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_size(px(13.0))
                                .line_height(relative(1.625)),
                        )
                        .child(summary),
                ),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(toggle_summary)
                    .child(toggle_label),
            )
    }
}
