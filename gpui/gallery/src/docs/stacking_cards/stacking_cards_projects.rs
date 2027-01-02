use ndekoui_gpui::motion::use_scroll_container;
use ndekoui_gpui::prelude::*;

use crate::components::core::stacking_cards::{StackingCard, StackingCards};

#[derive(Clone)]
struct Project {
    client: &'static str,
    title: &'static str,
    summary: &'static str,
    year: &'static str,
    image: &'static str,
}

const PROJECTS: [Project; 4] = [
    Project {
        client: "Tidewell ferries",
        title: "Timetables riders read at a glance",
        summary: "Every crossing of the day on one screen, with the next boat first and the last one marked before it is too late.",
        year: "2026",
        image: "/images/scenes/scene-05.svg",
    },
    Project {
        client: "Brightmoor library",
        title: "A catalogue search that forgives typos",
        summary: "Readers find the book they half remember. Loans went up in the first month, and the desk gets fewer calls.",
        year: "2025",
        image: "/images/scenes/scene-04.svg",
    },
    Project {
        client: "Ashgrove clinic",
        title: "Booking a visit in three taps",
        summary: "Patients pick a reason, a day and a doctor. The receptionist sees the morning fill up before the phones ring.",
        year: "2025",
        image: "/images/scenes/scene-02.svg",
    },
    Project {
        client: "Fernhill farm shop",
        title: "Weekly boxes ordered by Thursday",
        summary: "Customers swap what they do not want and the farm knows how much to pick on Friday morning.",
        year: "2024",
        image: "/images/scenes/scene-06.svg",
    },
];

fn project_card(project: Project, is_narrow: bool) -> AnyElement {
    StackingCard::new()
        .key(project.client)
        .look(
            Look::new()
                .bg(theme().card)
                .ring(theme().hairline, theme().border)
                .max_w(rems(36.0))
                .rounded(theme().radius_2xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ]),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .grid()
                        .h(px(320.0))
                        .grid_lines(&[Track::Fr(1.0), Track::Auto])
                        .sm(|look| look.h(px(280.0)).grid_cols(2).grid_rows(1)),
                )
                .child(
                    // The picture follows the height of its line, which its own would push.
                    div().look(Look::new().relative().min_h_0()).child(
                        img(project.image)
                            .look(
                                Look::new()
                                    .absolute()
                                    .inset_0()
                                    .size_full()
                                    .object_fit(ObjectFit::Cover),
                            )
                            .aria_label(""),
                    ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col()
                                .justify_between()
                                .gap_3()
                                .p_5(),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_1p5())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(project.client),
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
                                        .child(project.title),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .when(is_narrow, |look| look.line_clamp(3))
                                                .text_size(px(13.0)),
                                        )
                                        .child(project.summary),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(project.year),
                        ),
                ),
        )
        .into_any_element()
}

pub struct StackingCardsProjects {
    key: Key,
}

component!(StackingCardsProjects);
ndekoui_gpui::default_new!(StackingCardsProjects);

#[allow(dead_code)]
impl StackingCardsProjects {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for StackingCardsProjects {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let container_ref = use_scroll_container(window, cx);
        let is_narrow = window.viewport_size().width < px(640.0);
        let cards = PROJECTS
            .into_iter()
            .map(|project| project_card(project, is_narrow));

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
                    .px_4()
                    .sm(|look| look.px_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h(px(140.0))
                            .flex_col()
                            .justify_end()
                            .gap_1()
                            .pb_2()
                            .text_center(),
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
                            .child("Selected work"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("Four projects from the Quillstone studio"),
                    ),
            )
            .child(
                StackingCards::new()
                    .container_ref(container_ref)
                    .frame_look(Look::new().h(px(460.0)))
                    .children(cards),
            )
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
                    .child("More work on request"),
            )
    }
}
