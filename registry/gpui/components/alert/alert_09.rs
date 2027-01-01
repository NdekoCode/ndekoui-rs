use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::focus_ring;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

pub struct Alert09 {
    key: Key,
}

component!(Alert09);
ndekoui_gpui::default_new!(Alert09);

#[allow(dead_code)]
impl Alert09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Alert09 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([
            Look::new()
                .group("group")
                .text_color(theme().primary_ink)
                .flex()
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
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .items_start()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .px_4()
                    .py_2p5()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .role(Role::Alert)
            .child(
                StatusOrb::new()
                    .tone(StatusOrbTone::Warning)
                    .size(StatusOrbSize::Sm),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_grow_1()
                            .justify_between()
                            .gap_3()
                            .py_0p5(),
                    )
                    .child(
                        div()
                            .look(Look::new().text_size(px(13.0)).line_height(rems(1.25)))
                            .child("Some details are missing from your profile."),
                    )
                    .child(
                        html::anchor()
                            .look(look)
                            .href("#")
                            .child("Complete profile")
                            .child(
                                ArrowRightIcon::new().look(
                                    Look::new()
                                        .size_4()
                                        .opacity(0.6)
                                        .transition(Moves::MOVE, 150, Curve::Default)
                                        .group_hover("group", |look| look.translate_x(rems(0.125))),
                                ),
                            ),
                    ),
            )
    }
}
