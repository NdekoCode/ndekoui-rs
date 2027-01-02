use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};

const PERSON: &str = "Lena Fischer";

pub struct HoverCardDemo {
    key: Key,
}

component!(HoverCardDemo);
ndekoui_gpui::default_new!(HoverCardDemo);

#[allow(dead_code)]
impl HoverCardDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for HoverCardDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        html::inline()
            .look(Look::new().text_color(theme().muted_foreground).text_size(px(13.0)))
            .child("Assigned to ")
            .child(
                HoverCard::new()
                    .child(
                        HoverCardTrigger::new()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .rounded(theme().radius_sm)
                                    .font_weight(FontWeight::MEDIUM)
                                    .hover(|look| look.underline())
                                    .focus_visible(|look| {
                                        look.ring(px(3.0), theme().ring.opacity(0.25))
                                    }),
                            )
                            .href("#lena-fischer")
                            .child(PERSON),
                    )
                    .child(
                        HoverCardContent::new()
                            .look(Look::new().flex().flex_col().gap_3())
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_3())
                                    .child(
                                        Avatar::new()
                                            .look(Look::new().size_10())
                                            .seed(PERSON),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_0p5())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(PERSON),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child("Product designer"),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(
                                        "Leads the design system and the onboarding flow at Atlas Studio.",
                                    ),
                            ),
                    ),
            )
    }
}
