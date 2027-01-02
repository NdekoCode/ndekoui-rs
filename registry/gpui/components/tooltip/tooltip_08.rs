use ndekoui_gpui::prelude::*;

use crate::components::ui::chip::Chip;
use crate::components::ui::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};

fn link_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_2()
        .rounded(theme().radius_sm)
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().foreground)
        .hover(|look| look.underline())
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

#[derive(Clone)]
struct Stat {
    label: &'static str,
    value: &'static str,
}

const STATS: [Stat; 3] = [
    Stat {
        label: "Code coverage",
        value: "94.3%",
    },
    Stat {
        label: "Last deploy",
        value: "Today at 15:42",
    },
    Stat {
        label: "Performance score",
        value: "98/100",
    },
];

pub struct Tooltip08 {
    key: Key,
}

component!(Tooltip08);
ndekoui_gpui::default_new!(Tooltip08);

#[allow(dead_code)]
impl Tooltip08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tooltip08 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        HoverCard::new()
            .child(
                HoverCardTrigger::new()
                    .look(link_look())
                    .href("#")
                    .child(
                        div()
                            .look(Look::new().bg(theme().success).size_2().rounded_full())
                            .data("aria-hidden", true),
                    )
                    .child("Production")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .font_weight(FontWeight::NORMAL)
                                    .tabular(),
                            )
                            .child("4f2a9c1"),
                    ),
            )
            .child(
                HoverCardContent::new()
                    .look(Look::new().w_56().p_3())
                    .child(
                        div()
                            .look(Look::new().grid().gap_3().text_xs().line_height(rems(1.0)))
                            .child(
                                div()
                                    .look(Look::new().grid().gap_1())
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child("Status"),
                                    )
                                    .child(div().child(
                                        Chip::new().color(theme().success).child("Completed"),
                                    )),
                            )
                            .children(STATS.iter().map(|stat| {
                                div()
                                    .id(stat.label)
                                    .look(Look::new().grid().gap_0p5())
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child(stat.label),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(stat.value),
                                    )
                            })),
                    ),
            )
    }
}
