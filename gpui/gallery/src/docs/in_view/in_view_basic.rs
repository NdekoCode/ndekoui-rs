use ndekoui_gpui::html;
use ndekoui_gpui::motion::{CubicBezier, InViewOptions, Target, Transition};
use ndekoui_gpui::prelude::*;

use crate::components::core::in_view::{InView, InViewVariants};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const RISE: InViewVariants = InViewVariants {
    hidden: Target {
        opacity: Some(0.0),
        y: Some(100.0),
        blur: Some(4.0),
        ..Target::NONE
    },
    visible: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        blur: Some(0.0),
        ..Target::NONE
    },
};

pub struct InViewBasic {
    key: Key,
}

component!(InViewBasic);
ndekoui_gpui::default_new!(InViewBasic);

#[allow(dead_code)]
impl InViewBasic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for InViewBasic {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let view_options = InViewOptions {
            margin: Some("0px 0px -200px 0px"),
            ..InViewOptions::default()
        };

        div()
            .look(Look::new().h(px(350.0)).w_full().overflow_y_scroll())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .py_12()
                            .text_center()
                            .text_size(px(13.0)),
                    )
                    .child("Scroll down"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h(px(500.0))
                            .items_end()
                            .justify_center()
                            .px_4()
                            .pb_24(),
                    )
                    .child(
                        InView::new()
                            .variants(RISE)
                            .view_options(view_options)
                            .transition(Transition::tween(0.3, EASE_OUT_STRONG))
                            .child(
                                div()
                                    .look(Look::new().max_w_96())
                                    .child(
                                        html::inline()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_sm()
                                                    .line_height(rems(1.25)),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        cn([
                                                            Look::new().font_weight(FontWeight::BOLD),
                                                            Look::new()
                                                                .text_color(theme().foreground)
                                                                .font_weight(FontWeight::MEDIUM),
                                                        ]),
                                                    )
                                                    .child("Motion components for product teams."),
                                            )
                                            .child(
                                                " ndekoui ships the small movements that tell people the interface heard them: a press that gives, a label that becomes its next state, a panel that grows to fit. Copy a component and keep the code.",
                                            ),
                                    ),
                            ),
                    ),
            )
    }
}
