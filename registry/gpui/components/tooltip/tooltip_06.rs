use ndekoui_gpui::icons::LayersIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};

fn link_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .rounded(theme().radius_sm)
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.underline())
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

pub struct Tooltip06 {
    key: Key,
}

component!(Tooltip06);
ndekoui_gpui::default_new!(Tooltip06);

#[allow(dead_code)]
impl Tooltip06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tooltip06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        HoverCard::new()
            .child(
                HoverCardTrigger::new()
                    .look(link_look())
                    .href("#")
                    .child("What's new in 2.4"),
            )
            .child(
                HoverCardContent::new()
                    .look(Look::new().flex().w_72().flex_col().gap_3().p_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.04))
                                    .flex()
                                    .aspect_ratio(16.0 / 9.0)
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg),
                            )
                            .data("aria-hidden", true)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .gem_plate(theme().primary)
                                            .flex()
                                            .size_10()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_xl),
                                    )
                                    .child(LayersIcon::new().look(Look::new().size_5())),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child("Saved views"),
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
                                        "Keep any mix of filters and sorting as a view, then share it with your team in one link.",
                                    ),
                            ),
                    ),
            )
    }
}
