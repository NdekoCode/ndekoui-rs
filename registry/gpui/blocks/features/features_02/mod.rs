pub mod data;

use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::kbd::Kbd;

use self::data::{FEATURES, SECTION};

pub struct Features02 {
    key: Key,
}

component!(Features02);
ndekoui_gpui::default_new!(Features02);

#[allow(dead_code)]
impl Features02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Features02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .px_4()
                    .py_16()
                    .sm(|look| look.px_6().py_24())
                    .lg(|look| look.px_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_12()
                            .sm(|look| look.gap_16()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .gap_4()
                                    .md(|look| look.grid_cols(2).items_end().gap_12()),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_3())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().primary_ink)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(SECTION.eyebrow),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_2xl()
                                                    .line_height(rems(2.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance()
                                                    .sm(|look| {
                                                        look.text_3xl().line_height(rems(2.25))
                                                    }),
                                            )
                                            .child(SECTION.title),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .max_w(rems(28.0))
                                            .text_base()
                                            .line_height(rems(1.5))
                                            .md(|look| look.ml_auto()),
                                    )
                                    .child(SECTION.description),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .gap_x_10()
                                    .gap_y_10()
                                    .sm(|look| look.grid_cols(2))
                                    .lg(|look| look.grid_cols(3)),
                            )
                            .role(Role::List)
                            .children(FEATURES.iter().map(|feature| {
                                div()
                                    .id(feature.title)
                                    .look(Look::new().flex().flex_col().gap_3())
                                    .child(
                                        div()
                                            .look(Look::new().flex().items_center().gap_3())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .keycap_3d()
                                                            .text_color(theme().muted_foreground)
                                                            .flex()
                                                            .size_9()
                                                            .flex_shrink_0()
                                                            .items_center()
                                                            .justify_center()
                                                            .rounded(theme().radius_lg),
                                                    )
                                                    .child(
                                                        (feature.icon).draw().into_any_element(),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(feature.title),
                                            )
                                            .when_some(feature.shortcut, |parent, shortcut| {
                                                parent.child(
                                                    Kbd::new()
                                                        .look(Look::new().ml_auto())
                                                        .child(
                                                            div()
                                                                .look(Look::new().sr_only())
                                                                .child("Shortcut"),
                                                        )
                                                        .child(shortcut),
                                                )
                                            }),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0))
                                                    .line_height(relative(1.625)),
                                            )
                                            .child(feature.description),
                                    )
                            })),
                    ),
            )
    }
}
