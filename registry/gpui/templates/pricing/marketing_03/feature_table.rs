use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use super::data::FEATURE_GROUPS;

pub struct FeatureTable {
    key: Key,
}

component!(FeatureTable);
ndekoui_gpui::default_new!(FeatureTable);

#[allow(dead_code)]
impl FeatureTable {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FeatureTable {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        html::table()
            .look(Look::new().w_full().text_size(px(13.0)))
            .child(
                html::caption()
                    .look(Look::new().sr_only())
                    .child("What the Studio plan includes"),
            )
            .child(
                html::table_part().child(
                    html::table_row()
                        .look(
                            Look::new()
                                .hairline_b()
                                .border_color(theme().border)
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(
                            html::table_cell()
                                .look(
                                    Look::new()
                                        .pb_3()
                                        .text_left()
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Feature"),
                        )
                        .child(
                            html::table_cell()
                                .look(
                                    Look::new()
                                        .pb_3()
                                        .text_right()
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("In the Studio plan"),
                        ),
                ),
            )
            .children(FEATURE_GROUPS.iter().map(|group| {
                html::table_part()
                    .key(group.title)
                    .child(
                        html::table_row().child(
                            html::table_cell()
                                .look(
                                    Look::new()
                                        .pt_7()
                                        .pb_2()
                                        .text_left()
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .colspan(2)
                                .child(group.title),
                        ),
                    )
                    .children(group.rows.iter().map(|row| {
                        html::table_row()
                            .key(row.feature)
                            .look(Look::new().hairline_b().border_color(theme().border))
                            .child(
                                html::table_cell()
                                    .look(
                                        Look::new()
                                            .py_3()
                                            .pr_4()
                                            .text_left()
                                            .font_weight(FontWeight::NORMAL),
                                    )
                                    .child(row.feature),
                            )
                            .child(
                                html::table_cell()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .py_3()
                                            .text_right(),
                                    )
                                    .child(row.value),
                            )
                    }))
            }))
    }
}
