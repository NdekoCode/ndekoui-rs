use ndekoui_gpui::html;
use ndekoui_gpui::motion::{CubicBezier, InViewOptions, Target, Transition};
use ndekoui_gpui::prelude::*;

use crate::components::core::in_view::{InView, InViewVariants};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const RISE: InViewVariants = InViewVariants {
    hidden: Target {
        opacity: Some(0.0),
        y: Some(30.0),
        scale: Some(0.95),
        blur: Some(4.0),
        ..Target::NONE
    },
    visible: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
};

const SLIDE: InViewVariants = InViewVariants {
    hidden: Target {
        opacity: Some(0.0),
        x: Some(100.0),
        ..Target::NONE
    },
    visible: Target {
        opacity: Some(1.0),
        x: Some(0.0),
        ..Target::NONE
    },
};

const SHRINK: InViewVariants = InViewVariants {
    hidden: Target {
        opacity: Some(0.0),
        scale: Some(1.5),
        ..Target::NONE
    },
    visible: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
};

pub struct InViewBasicMultiple {
    key: Key,
}

component!(InViewBasicMultiple);
ndekoui_gpui::default_new!(InViewBasicMultiple);

#[allow(dead_code)]
impl InViewBasicMultiple {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for InViewBasicMultiple {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let transition = Transition::tween(0.3, EASE_OUT_STRONG);
        let view_options = InViewOptions {
            margin: Some("0px 0px -350px 0px"),
            ..InViewOptions::default()
        };

        div()
            .look(
                Look::new().h(px(350.0)).w_full().overflow_x_hidden().overflow_y_scroll(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mb(rems(9.0))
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
                            .h(px(350.0))
                            .items_end()
                            .justify_center()
                            .px_4()
                            .pb_24(),
                    )
                    .child(
                        InView::new()
                            .variants(RISE)
                            .transition(transition)
                            .view_options(view_options)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.04))
                                            .max_w_96()
                                            .rounded(theme().radius_xl)
                                            .p_4(),
                                    )
                                    .child(
                                        html::inline()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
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
                                                    .child("Athletics."),
                                            )
                                            .child(
                                                " Watch running, jumping and throwing events. Athletes compete in many different activities.",
                                            ),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h(px(350.0))
                            .items_end()
                            .justify_center()
                            .px_4()
                            .pb_24(),
                    )
                    .child(
                        InView::new()
                            .variants(SLIDE)
                            .transition(transition)
                            .view_options(view_options)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground)
                                            .max_w_96()
                                            .rounded(theme().radius_xl)
                                            .p_4(),
                                    )
                                    .child(
                                        html::inline()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().background.opacity(0.7))
                                                    .text_size(px(13.0)),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        cn([
                                                            Look::new().font_weight(FontWeight::BOLD),
                                                            Look::new()
                                                                .text_color(theme().background)
                                                                .font_weight(FontWeight::MEDIUM),
                                                        ]),
                                                    )
                                                    .child("Swimming."),
                                            )
                                            .child(
                                                " See swimmers race in water. They use different styles to swim fast and win medals.",
                                            ),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h(px(350.0))
                            .items_end()
                            .justify_center()
                            .overflow_x_hidden()
                            .px_4()
                            .pb_24(),
                    )
                    .child(
                        InView::new()
                            .variants(SHRINK)
                            .transition(transition)
                            .view_options(view_options)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.04))
                                            .max_w_96()
                                            .rounded(theme().radius_xl)
                                            .p_4(),
                                    )
                                    .child(
                                        html::inline()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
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
                                                    .child("Gymnastics."),
                                            )
                                            .child(
                                                " Gymnasts perform flips and jumps. They show strength and balance in their routines.",
                                            ),
                                    ),
                            ),
                    ),
            )
    }
}
