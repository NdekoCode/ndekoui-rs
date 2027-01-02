use ndekoui_gpui::icons::{ChevronDownIcon, GitForkIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize};

fn segment_look() -> Look {
    Look::new()
        .rounded_none()
        .first(|look| look.rounded_l(theme().radius_md))
        .last(|look| look.rounded_r(theme().radius_md))
        .focus_visible(|look| look.z(10))
}

pub struct Button39 {
    key: Key,
}

component!(Button39);
ndekoui_gpui::default_new!(Button39);

#[allow(dead_code)]
impl Button39 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button39 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .children_look(|look| look.not_first(|look| look.ml_neg_px())),
            )
            .child(
                Button::new()
                    .look(segment_look())
                    .child(GitForkIcon::new().look(Look::new().opacity(0.6)))
                    .child("Fork")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().primary_foreground.opacity(0.15))
                                    .text_color(theme().primary_foreground)
                                    .ml_1()
                                    .mr_neg_1()
                                    .flex()
                                    .h_5()
                                    .min_w_5()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(5.0))
                                    .px_1()
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .child("18"),
                    ),
            )
            .child(
                Button::new()
                    .look(segment_look())
                    .size(ButtonSize::Icon)
                    .aria_label("Options")
                    .child(ChevronDownIcon::new()),
            )
    }
}
