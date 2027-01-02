use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowRightIcon, CalendarCheckIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_motion::Fold;

use super::data::FEATURE;

pub struct FeatureNote {
    key: Key,
    id: String,
    is_open: bool,
}

component!(FeatureNote);
ndekoui_gpui::default_new!(FeatureNote);

#[allow(dead_code)]
impl FeatureNote {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            is_open: false,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }
}

impl RenderOnce for FeatureNote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { id, is_open, .. } = self;

        Fold::new().open(is_open).id(id).child(
            div().look(Look::new().pt_6()).child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .flex()
                            .items_start()
                            .gap_3()
                            .rounded(theme().radius_xl)
                            .p_4(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .keycap_3d()
                                    .text_color(theme().primary_ink)
                                    .flex()
                                    .size_9()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg),
                            )
                            .child(CalendarCheckIcon::new()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_col()
                                    .items_start()
                                    .gap_1(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(FEATURE.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25)),
                                    )
                                    .child(FEATURE.text),
                            )
                            .child(
                                html::anchor()
                                    .look(
                                        Look::new()
                                            .text_color(theme().primary_ink)
                                            .mx_neg_1()
                                            .mt_1()
                                            .flex()
                                            .items_center()
                                            .gap_1()
                                            .rounded(theme().radius_sm)
                                            .px_1()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .hover(|look| look.underline())
                                            .focus_visible(|look| {
                                                look.ring(px(3.0), theme().ring.opacity(0.25))
                                            }),
                                    )
                                    .href(FEATURE.href)
                                    .child(FEATURE.link_label)
                                    .child(ArrowRightIcon::new().look(Look::new().size_3p5())),
                            ),
                    ),
            ),
        )
    }
}
