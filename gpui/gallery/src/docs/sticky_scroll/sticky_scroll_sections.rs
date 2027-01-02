use ndekoui_gpui::prelude::*;

use crate::components::core::sticky_scroll::{StickySection, StickySections};

#[derive(Clone)]
struct Moment {
    time: &'static str,
    title: &'static str,
    text: &'static str,
}

const MOMENTS: [Moment; 3] = [
    Moment {
        time: "06:30",
        title: "Set up",
        text: "Traders unload on the closed street. Each pitch is chalked on the ground with its number, and the covered stalls go up first.",
    },
    Moment {
        time: "09:00",
        title: "Doors open",
        text: "The welcome desk hands out coffee and the printed map. Most questions are about the bakery, which sells out before eleven.",
    },
    Moment {
        time: "14:00",
        title: "Pack up",
        text: "Stalls come down in reverse order. By three the street is swept and the tables are back in the hall for next Saturday.",
    },
];

fn surface_of(index: usize) -> Look {
    let is_even = index.is_multiple_of(2);
    if is_even {
        return Look::new().bg(theme().card);
    }
    Look::new().bg(theme().muted)
}

fn corners_of(index: usize) -> Look {
    if index == 0 {
        return Look::new();
    }
    Look::new().rounded_t(theme().radius_2xl)
}

fn moment_section((index, moment): (usize, Moment)) -> AnyElement {
    let section_look = cn([
        Look::new()
            .h(px(400.0))
            .justify_center()
            .gap_3()
            .px_8()
            .sm(|look| look.px_12()),
        surface_of(index),
        corners_of(index),
    ]);

    StickySection::new()
        .key(moment.time)
        .look(section_look)
        .aria_label(moment.title)
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_size(px(13.0))
                        .tabular(),
                )
                .child(moment.time),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().foreground)
                        .text_2xl()
                        .line_height(rems(2.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .balance(),
                )
                .child(moment.title),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .max_w(rems(28.0))
                        .text_sm()
                        .line_height(rems(1.25)),
                )
                .child(moment.text),
        )
        .into_any_element()
}

pub struct StickyScrollSections {
    key: Key,
}

component!(StickyScrollSections);
ndekoui_gpui::default_new!(StickyScrollSections);

#[allow(dead_code)]
impl StickyScrollSections {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for StickyScrollSections {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let moments = MOMENTS.into_iter().enumerate();

        div()
            .look(
                Look::new()
                    .relative()
                    .h(px(400.0))
                    .w_full()
                    .overflow_y_scroll()
                    .rounded(theme().radius_xl),
            )
            .child(StickySections::new().children(moments.map(moment_section)))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .h(px(200.0))
                            .items_center()
                            .justify_center()
                            .text_size(px(13.0)),
                    )
                    .child("See you next Saturday"),
            )
    }
}
