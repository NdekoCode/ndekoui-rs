use ndekoui_gpui::html;
use ndekoui_gpui::icons::GlobeIcon;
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

pub struct Tooltip05 {
    key: Key,
}

component!(Tooltip05);
ndekoui_gpui::default_new!(Tooltip05);

#[allow(dead_code)]
impl Tooltip05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tooltip05 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        html::inline()
            .look(Look::new().text_color(theme().muted_foreground).text_size(px(13.0)))
            .child("Workspace data is stored in")
            .child(" ")
            .child(
                HoverCard::new()
                    .child(
                        HoverCardTrigger::new()
                            .look(link_look())
                            .href("#")
                            .child("Frankfurt"),
                    )
                    .child(
                        HoverCardContent::new()
                            .look(Look::new().flex().w_72().gap_3().p_3())
                            .child(
                                GlobeIcon::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .mt_0p5()
                                            .size_4()
                                            .flex_shrink_0(),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1())
                                    .child(
                                        div()
                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                            .child("Data stays in the EU"),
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
                                                "Files, backups and logs are kept in Frankfurt and never copied outside the European Union.",
                                            ),
                                    ),
                            ),
                    ),
            )
            .child(".")
    }
}
