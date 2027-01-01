use ndekoui_gpui::html;
use ndekoui_gpui::icons::MailIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::focus_ring;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

pub struct Banner11 {
    key: Key,
}

component!(Banner11);
ndekoui_gpui::default_new!(Banner11);

#[allow(dead_code)]
impl Banner11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Banner11 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([
            Look::new()
                .text_color(theme().primary_ink)
                .rounded(theme().radius_sm)
                .font_weight(FontWeight::MEDIUM)
                .underline()
                .hover(|look| look.text_decoration_none()),
            focus_ring(),
        ]);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .w_full()
                    .rounded(theme().radius_xl)
                    .px_4()
                    .py_2p5()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_center().gap_3())
                    .child(
                        StatusOrb::new()
                            .tone(StatusOrbTone::Brand)
                            .size(StatusOrbSize::Sm)
                            .glyph(MailIcon::new().stroke_width(2.25).into_any_element()),
                    )
                    .child(
                        html::inline()
                            .look(Look::new().text_size(px(13.0)))
                            .child("Subscribe to our newsletter and get 10% off your first order")
                            .child(" ")
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground).mx_1())
                                    .data("aria-hidden", true)
                                    .child("·"),
                            )
                            .child(" ")
                            .child(html::anchor().look(look).href("#").child("Subscribe")),
                    ),
            )
    }
}
