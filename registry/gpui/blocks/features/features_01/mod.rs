pub mod data;
pub mod feature_media;

use gpui::Role;
use ndekoui_gpui::icons::ChevronRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

use self::data::{ROWS, SECTION};
use self::feature_media::FeatureMedia;

fn is_media_first(index: i32) -> bool {
    index % 2 == 1
}

fn look_when(is_set: bool, look: Look) -> Look {
    if is_set {
        return look;
    }
    Look::new()
}

pub struct Features01 {
    key: Key,
}

component!(Features01);
ndekoui_gpui::default_new!(Features01);

#[allow(dead_code)]
impl Features01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Features01 {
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
                            .gap(rems(3.5))
                            .sm(|look| look.gap_20()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().max_w(rems(42.0)).flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .sm(|look| look.text_3xl().line_height(rems(2.25))),
                                    )
                                    .child(SECTION.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(SECTION.description),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_16()
                                    .sm(|look| look.gap_24()),
                            )
                            .role(Role::List)
                            .children((0..).zip(ROWS.iter()).map(|(index, row)| {
                                div()
                                    .id(index)
                                    .look(
                                        Look::new()
                                            .grid()
                                            .items_center()
                                            .gap_8()
                                            .lg(|look| look.grid_cols(2).gap_16()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new().flex().flex_col().items_start().gap_4(),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .keycap_3d()
                                                            .text_color(theme().muted_foreground)
                                                            .flex()
                                                            .size_9()
                                                            .items_center()
                                                            .justify_center()
                                                            .rounded(theme().radius_lg),
                                                    )
                                                    .child((row.icon).draw().into_any_element()),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_xl()
                                                            .line_height(rems(1.75))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .balance(),
                                                    )
                                                    .child(row.title),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .max_w(rems(28.0))
                                                            .text_sm()
                                                            .line_height(relative(1.625)),
                                                    )
                                                    .child(row.description),
                                            )
                                            .child(
                                                Button::new()
                                                    .look(Look::new().h_auto().px_0())
                                                    .variant(ButtonVariant::Link)
                                                    .href("#")
                                                    .child(row.link_label)
                                                    .child(
                                                        ChevronRightIcon::new()
                                                            .look(Look::new().size_3p5()),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(look_when(
                                                is_media_first(index),
                                                Look::new().lg(|look| look.order(-9999)),
                                            ))
                                            .child(FeatureMedia::new(row.id)),
                                    )
                            })),
                    ),
            )
    }
}
