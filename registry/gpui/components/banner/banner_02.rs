use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowRightIcon, MailIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::focus_ring;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

pub struct Banner02 {
    key: Key,
}

component!(Banner02);
ndekoui_gpui::default_new!(Banner02);

#[allow(dead_code)]
impl Banner02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Banner02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([
            Look::new()
                .group("group")
                .flex()
                .items_center()
                .gap_2p5()
                .rounded(theme().radius_md),
            focus_ring(),
        ]);
        div()
            .look(
                Look::new()
                    .bg(theme().primary.opacity(0.06))
                    .ring(theme().hairline, theme().primary.opacity(0.15))
                    .w_full()
                    .rounded(theme().radius_xl)
                    .px_4()
                    .py_2p5()
                    .dark(|look| look.bg(theme().primary.opacity(0.1))),
            )
            .child(
                div()
                    .look(Look::new().flex().justify_center().text_size(px(13.0)))
                    .child(
                        html::anchor()
                            .look(look)
                            .href("#")
                            .child(
                                StatusOrb::new()
                                    .tone(StatusOrbTone::Brand)
                                    .size(StatusOrbSize::Sm)
                                    .glyph(MailIcon::new().stroke_width(2.25).into_any_element()),
                            )
                            .child("Introducing transactional and marketing emails")
                            .child(
                                ArrowRightIcon::new().look(
                                    Look::new()
                                        .size_4()
                                        .flex_shrink_0()
                                        .opacity(0.6)
                                        .transition(Moves::MOVE, 150, Curve::Default)
                                        .group_hover("group", |look| look.translate_x(rems(0.125))),
                                ),
                            ),
                    ),
            )
    }
}
