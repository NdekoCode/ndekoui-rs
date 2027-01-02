pub mod data;
pub mod mark_shape;

use gpui::Role;
use ndekoui_gpui::prelude::*;

use self::data::{MARKS, SECTION};
use self::mark_shape::MarkShape;

pub struct LogoClouds02 {
    key: Key,
}

component!(LogoClouds02);
ndekoui_gpui::default_new!(LogoClouds02);

#[allow(dead_code)]
impl LogoClouds02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for LogoClouds02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .px_4()
                    .py_12()
                    .sm(|look| look.px_6().py_16())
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
                            .gap_6(),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().gap_8().lg(|look| {
                                look.grid_columns(&[Track::Rem(13.0), Track::Fr(1.0)])
                                    .items_center()
                                    .gap_12()
                            }))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM)
                                            .balance(),
                                    )
                                    .child(SECTION.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .grid()
                                            .grid_cols(2)
                                            .gap_x_6()
                                            .gap_y_8()
                                            .sm(|look| look.grid_cols(3))
                                            .lg(|look| {
                                                look.flex().items_center().justify_between()
                                            }),
                                    )
                                    .role(Role::List)
                                    .children(MARKS.iter().map(|mark| {
                                        div()
                                            .id(mark.name)
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground.opacity(0.55))
                                                    .flex()
                                                    .items_center()
                                                    .gap_2(),
                                            )
                                            .child(MarkShape::new(mark.shape))
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .whitespace_nowrap(),
                                                    )
                                                    .child(mark.name),
                                            )
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(SECTION.note),
                    ),
            )
    }
}
