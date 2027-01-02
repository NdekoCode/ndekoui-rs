use ndekoui_gpui::html;
use ndekoui_gpui::icons::EclipseIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::focus_ring;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

pub struct Banner03 {
    key: Key,
}

component!(Banner03);
ndekoui_gpui::default_new!(Banner03);

#[allow(dead_code)]
impl Banner03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Banner03 {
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
                    .look(Look::new().flex().items_center().justify_center().gap_3())
                    .child(
                        StatusOrb::new()
                            .tone(StatusOrbTone::Brand)
                            .size(StatusOrbSize::Sm)
                            .glyph(EclipseIcon::new().stroke_width(2.25).into_any_element()),
                    )
                    .child(
                        html::inline()
                            .look(Look::new().text_size(px(13.0)))
                            .child("Get real-time updates and analytics on the Team plan")
                            .child(" ")
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .data("aria-hidden", true)
                                    .child("·"),
                            )
                            .child(" ")
                            .child(html::anchor().look(look).href("#").child("Upgrade")),
                    ),
            )
    }
}
