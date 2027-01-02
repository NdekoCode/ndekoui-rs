use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};

fn link_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .rounded(theme().radius_sm)
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.underline())
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

pub struct Tooltip04 {
    key: Key,
}

component!(Tooltip04);
ndekoui_gpui::default_new!(Tooltip04);

#[allow(dead_code)]
impl Tooltip04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tooltip04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        html::inline()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .max_w_80()
                    .text_size(px(13.0)),
            )
            .child("The Team plan bills")
            .child(" ")
            .child(
                HoverCard::new()
                    .child(
                        HoverCardTrigger::new()
                            .look(link_look())
                            .href("#")
                            .child("by build minute"),
                    )
                    .child(
                        HoverCardContent::new()
                            .look(Look::new().flex().flex_col().gap_1().p_3())
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child("Build minutes"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        "Each build is billed for the minutes it runs, rounded up to the next minute. Time spent in the queue is free.",
                                    ),
                            ),
                    ),
            )
            .child(", with the first 400 included every month.")
    }
}
