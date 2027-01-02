use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::core::lens::{Lens, LensPosition};

#[derive(Clone)]
struct Line {
    label: &'static str,
    amount: &'static str,
}

const LINES: [Line; 4] = [
    Line {
        label: "Workspace seats, 12 at $8",
        amount: "$96.00",
    },
    Line {
        label: "Extra storage, 200 GB",
        amount: "$14.00",
    },
    Line {
        label: "Annual discount, 10%",
        amount: "-$11.00",
    },
    Line {
        label: "Tax, 16%",
        amount: "$15.84",
    },
];

const FIRST_POSITION: LensPosition = LensPosition { x: 250.0, y: 92.0 };

fn line_row_of(line: Line) -> AnyElement {
    div()
        .look(
            Look::new()
                .text_color(theme().muted_foreground)
                .flex()
                .justify_between()
                .gap_4()
                .text_size(px(9.0))
                .tabular(),
        )
        .child(div().child(line.label))
        .child(
            div()
                .look(Look::new().text_color(theme().foreground))
                .child(line.amount),
        )
        .into_any_element()
}

pub struct LensFinePrint {
    key: Key,
}

component!(LensFinePrint);
ndekoui_gpui::default_new!(LensFinePrint);

#[allow(dead_code)]
impl LensFinePrint {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for LensFinePrint {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().look(Look::new().w_full().max_w_96().p_4()).child(
            Lens::new()
                .look(
                    Look::new()
                        .bg(theme().card)
                        .ring(theme().hairline, theme().border)
                        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                            .blur_radius(px(2.0))]),
                )
                .zoom(2.2)
                .size(140.0)
                .always_visible(true)
                .default_position(FIRST_POSITION)
                .label("Magnifier over the lines of an invoice")
                .content(move || {
                    div()
                        .look(Look::new().p_4())
                        .child(
                            div()
                                .look(Look::new().flex().items_baseline().justify_between())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_sm()
                                                .line_height(rems(1.25))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Invoice 2026-114"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(9.0)),
                                        )
                                        .child("Illustrative"),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().mt_3().flex().flex_col().gap_1p5())
                                .role(Role::List)
                                .children(LINES.into_iter().map(|item| line_row_of(item))),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .mt_3()
                                        .flex()
                                        .justify_between()
                                        .text_size(px(11.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .tabular(),
                                )
                                .child(div().child("Total due"))
                                .child(div().child("$114.84")),
                        )
                }),
        )
    }
}
