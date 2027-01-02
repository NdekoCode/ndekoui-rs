use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::focus_ring;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};

pub struct Tooltip10 {
    key: Key,
}

component!(Tooltip10);
ndekoui_gpui::default_new!(Tooltip10);

#[allow(dead_code)]
impl Tooltip10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tooltip10 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = cn([Look::new().flex().rounded_full(), focus_ring()]);
        HoverCard::new()
            .child(
                HoverCardTrigger::new()
                    .look(look)
                    .href("#")
                    .aria_label("Lumen Studio profile")
                    .child(
                        Avatar::new()
                            .look(Look::new().size_10())
                            .seed("Lumen Studio"),
                    ),
            )
            .child(
                HoverCardContent::new()
                    .look(Look::new().flex().w_72().items_start().gap_3())
                    .child(
                        Avatar::new()
                            .look(Look::new().size_10())
                            .data("aria-hidden", true)
                            .seed("Lumen Studio"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("@lumen_studio"),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child("Interface kits for small teams who ship every week."),
                            ),
                    ),
            )
    }
}
