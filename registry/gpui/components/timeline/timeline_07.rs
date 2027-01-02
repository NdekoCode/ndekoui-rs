use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::timeline::{
    Timeline, TimelineContent, TimelineHeader, TimelineIndicator, TimelineItem, TimelineSeparator,
    TimelineTitle,
};

use super::parts::ago_time::AgoTime;
use super::parts::markers::{marker_look, marker_rail_look, marker_row_look};

#[derive(Clone)]
struct Remark {
    author: &'static str,
    action: &'static str,
    text: &'static str,
    at: &'static str,
}

const REVIEW_THREAD: [Remark; 4] = [
    Remark {
        author: "Noor Rahimi",
        action: "shared round two",
        text: "Three label options for the cocoa tin. Option B keeps the oat stalk from the old pack.",
        at: "2026-11-12T11:55:00",
    },
    Remark {
        author: "Tobias Lindqvist",
        action: "left a note",
        text: "B reads best from the shelf. The weight line gets hard to read under 40 mm though.",
        at: "2026-11-12T13:10:00",
    },
    Remark {
        author: "Wanjiru Kamau",
        action: "asked you to check it",
        text: "Can you look at the clear zone around the barcode before Thursday?",
        at: "2026-11-12T14:15:00",
    },
    Remark {
        author: "Idris Okoye",
        action: "approved option B",
        text: "Approved with the larger weight line. It goes to the printer tonight.",
        at: "2026-11-12T14:50:00",
    },
];

fn row_spacing_look() -> Look {
    Look::new().group_data("timeline", "orientation=vertical", |look| {
        look.not_last(|look| look.pb_8())
    })
}

fn bubble_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .text_color(theme().foreground)
        .mt_2()
        .rounded(theme().radius_xl)
        .px_3()
        .py_2p5()
}

fn row_looks() -> Look {
    cn([marker_row_look(), row_spacing_look()])
}

fn portrait_frame_looks() -> Look {
    cn([
        marker_look(),
        Look::new().border_0().bg(transparent_black()),
    ])
}

pub struct Timeline07 {
    key: Key,
}

component!(Timeline07);
ndekoui_gpui::default_new!(Timeline07);

#[allow(dead_code)]
impl Timeline07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Timeline07 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Timeline::new()
            .look(
                Look::new()
                    .w_full()
                    .max_w(rems(28.0))
                    .var("marker", rems(1.5)),
            )
            .role(Role::List)
            .aria_label("Review of the Oatfield label")
            .children(REVIEW_THREAD.iter().zip(1u32..).map(|(remark, step)| {
                TimelineItem::new()
                    .key(remark.at)
                    .look(row_looks())
                    .step(step)
                    .role(Role::ListItem)
                    .child(
                        TimelineHeader::new()
                            .child(
                                TimelineIndicator::new().look(portrait_frame_looks()).child(
                                    Avatar::new()
                                        .look(
                                            Look::new()
                                                .using(|look, vars| look.size(vars.px("marker"))),
                                        )
                                        .seed(remark.author),
                                ),
                            )
                            .child(TimelineSeparator::new().look(marker_rail_look()))
                            .child(
                                TimelineTitle::new()
                                    .look(Look::new().mt_0p5())
                                    .child(format!("{} ", remark.author))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .font_weight(FontWeight::NORMAL),
                                            )
                                            .child(remark.action),
                                    ),
                            ),
                    )
                    .child(
                        TimelineContent::new()
                            .look(bubble_look())
                            .child(remark.text)
                            .child(AgoTime::new().look(Look::new().mt_1()).at(remark.at)),
                    )
            }))
    }
}
