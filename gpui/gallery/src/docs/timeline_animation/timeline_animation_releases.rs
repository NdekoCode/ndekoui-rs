use ndekoui_gpui::motion::use_scroll_container;
use ndekoui_gpui::prelude::*;

use crate::components::core::timeline_animation::{TimelineAnimation, TimelineAnimationItem};
use crate::components::ui::chip::Chip;

#[derive(Clone)]
struct Release {
    version: &'static str,
    date: &'static str,
    title: &'static str,
    text: &'static str,
}

const RELEASES: [Release; 6] = [
    Release {
        version: "v2.4",
        date: "October 2026",
        title: "Shared notebooks",
        text: "Invite people to a notebook and see where they are typing. Comments stay in the margin.",
    },
    Release {
        version: "v2.0",
        date: "June 2026",
        title: "A new editor",
        text: "Tables, checklists and code blocks in the same note. Older notes open exactly as they were.",
    },
    Release {
        version: "v1.6",
        date: "February 2026",
        title: "Offline first",
        text: "Notes save on the device and sync when the connection comes back, even after a week.",
    },
    Release {
        version: "v1.2",
        date: "September 2025",
        title: "Search inside images",
        text: "The text in photos of whiteboards and receipts can now be searched like any other note.",
    },
    Release {
        version: "v1.0",
        date: "April 2025",
        title: "First public release",
        text: "Notebooks, tags and a quick capture window that opens from anywhere on the desktop.",
    },
    Release {
        version: "v0.4",
        date: "November 2024",
        title: "Private beta",
        text: "Two hundred people used Quillnote every day for a month and told us what was missing.",
    },
];

fn chip_color_of(index: usize) -> Hsla {
    if index == 0 {
        return theme().primary;
    }
    theme().muted_foreground
}

fn release_item((index, release): (usize, Release)) -> AnyElement {
    TimelineAnimationItem::new()
        .key(release.version)
        .child(
            div()
                .look(Look::new().flex().items_center().gap_2())
                .child(
                    Chip::new()
                        .look(Look::new().tabular())
                        .color(chip_color_of(index))
                        .child(release.version),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(release.date),
                ),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().foreground)
                        .mt_2()
                        .text_sm()
                        .line_height(rems(1.25))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(release.title),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .mt_1()
                        .text_size(px(13.0)),
                )
                .child(release.text),
        )
        .into_any_element()
}

pub struct TimelineAnimationReleases {
    key: Key,
}

component!(TimelineAnimationReleases);
ndekoui_gpui::default_new!(TimelineAnimationReleases);

#[allow(dead_code)]
impl TimelineAnimationReleases {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TimelineAnimationReleases {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let container_ref = use_scroll_container(window, cx);
        let releases = RELEASES.into_iter().enumerate();

        div()
            .id("scroller")
            .track_scroll(&container_ref.handle())
            .look(
                Look::new()
                    .relative()
                    .h(px(460.0))
                    .w_full()
                    .overflow_y_scroll()
                    .rounded(theme().radius_xl)
                    .px_6()
                    .sm(|look| look.px_10()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h(px(180.0))
                            .flex_col()
                            .justify_end()
                            .gap_1()
                            .pb_8(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .text_base()
                                    .line_height(rems(1.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child("Quillnote release history"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("Two years of notes, newest first"),
                    ),
            )
            .child(
                TimelineAnimation::new()
                    .look(Look::new().max_w(rems(28.0)))
                    .container_ref(container_ref)
                    .children(releases.map(release_item)),
            )
            .child(div().look(Look::new().h(px(240.0))))
    }
}
