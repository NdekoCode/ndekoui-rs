use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowRightIcon, EclipseIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::focus_ring;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

pub struct Banner04 {
    key: Key,
}

component!(Banner04);
ndekoui_gpui::default_new!(Banner04);

#[allow(dead_code)]
impl Banner04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Banner04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([
            Look::new()
                .group("group")
                .text_color(theme().primary_ink)
                .flex()
                .w_fit()
                .items_center()
                .gap_1()
                .rounded(theme().radius_sm)
                .text_size(px(13.0))
                .line_height(rems(1.25))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap(),
            focus_ring(),
        ]);
        div()
            .look(
                Look::new()
                    .bg(theme().primary.opacity(0.06))
                    .ring(theme().hairline, theme().primary.opacity(0.15))
                    .container()
                    .w_full()
                    .rounded(theme().radius_xl)
                    .px_4()
                    .py_3()
                    .dark(|look| look.bg(theme().primary.opacity(0.1))),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_3())
                    .child(
                        StatusOrb::new()
                            .tone(StatusOrbTone::Brand)
                            .size(StatusOrbSize::Sm)
                            .glyph(
                                EclipseIcon::new().stroke_width(2.25).into_any_element(),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_grow_1()
                                    .flex_col()
                                    .justify_between()
                                    .gap_2()
                                    .py_0p5()
                                    .at_container(
                                        px(576.0),
                                        |look| look.flex_row().items_center(),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().text_size(px(13.0)).line_height(rems(1.25)),
                                    )
                                    .child(
                                        "Saved views are here: keep your filters and reopen them in one click.",
                                    ),
                            )
                            .child(
                                html::anchor()
                                    .look(look)
                                    .href("#")
                                    .child("Learn more")
                                    .child(
                                        ArrowRightIcon::new()
                                            .look(
                                                Look::new()
                                                    .size_4()
                                                    .opacity(0.6)
                                                    .transition(Moves::MOVE, 150, Curve::Default)
                                                    .group_hover("group", |look| look.translate_x(rems(0.125))),
                                            ),
                                    ),
                            ),
                    ),
            )
    }
}
