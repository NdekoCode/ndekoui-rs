use ndekoui_gpui::motion::use_scroll_container;
use ndekoui_gpui::prelude::*;

use crate::components::core::horizontal_scroll::HorizontalScroll;

#[derive(Clone)]
struct Stop {
    name: &'static str,
    distance: &'static str,
    note: &'static str,
    image: &'static str,
}

const STOPS: [Stop; 8] = [
    Stop {
        name: "Gull Point",
        distance: "0 km",
        note: "Start at the car park above the dunes",
        image: "/images/scenes/scene-01.svg",
    },
    Stop {
        name: "Saltmarsh Inlet",
        distance: "3.4 km",
        note: "A boardwalk over the reed beds",
        image: "/images/scenes/scene-02.svg",
    },
    Stop {
        name: "Heron Cliffs",
        distance: "6.1 km",
        note: "The steepest climb of the day",
        image: "/images/scenes/scene-03.svg",
    },
    Stop {
        name: "Old Signal House",
        distance: "8.8 km",
        note: "Water tap and a bench facing west",
        image: "/images/scenes/scene-04.svg",
    },
    Stop {
        name: "Fernbay",
        distance: "11.2 km",
        note: "Harbour café, open until four",
        image: "/images/scenes/scene-05.svg",
    },
    Stop {
        name: "Pine Ridge",
        distance: "14.0 km",
        note: "A shaded path through the pines",
        image: "/images/scenes/scene-06.svg",
    },
    Stop {
        name: "Night ferry",
        distance: "16.5 km",
        note: "The last crossing leaves at nine",
        image: "/images/scenes/scene-07.svg",
    },
    Stop {
        name: "Larkspur Sound",
        distance: "18.3 km",
        note: "End of the path, bus back to town",
        image: "/images/scenes/scene-08.svg",
    },
];

fn stop_card(stop: Stop) -> AnyElement {
    div()
        .id(stop.name)
        .look(
            Look::new()
                .bg(theme().foreground.opacity(0.04))
                .w(px(248.0))
                .flex_shrink_0()
                .rounded(theme().radius_xl)
                .p_1p5()
                .sm(|look| look.w(px(288.0))),
        )
        .child(
            img(stop.image)
                .look(
                    Look::new()
                        .aspect_ratio(3.0 / 2.0)
                        .w_full()
                        .rounded(theme().radius_lg)
                        .object_fit(ObjectFit::Cover),
                )
                .aria_label(""),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .flex()
                        .items_baseline()
                        .justify_between()
                        .gap_3()
                        .px_1p5()
                        .pt_2p5(),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().foreground)
                                .text_sm()
                                .line_height(rems(1.25))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(stop.name),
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
                        .child(stop.distance),
                ),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .px_1p5()
                        .pt_0p5()
                        .pb_1p5()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(stop.note),
        )
        .into_any_element()
}

pub struct HorizontalScrollScenes {
    key: Key,
}

component!(HorizontalScrollScenes);
ndekoui_gpui::default_new!(HorizontalScrollScenes);

#[allow(dead_code)]
impl HorizontalScrollScenes {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for HorizontalScrollScenes {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let container_ref = use_scroll_container(window, cx);

        div()
            .id("scroller")
            .track_scroll(&container_ref.handle())
            .look(
                Look::new()
                    .relative()
                    .h(px(480.0))
                    .w_full()
                    .overflow_y_scroll()
                    .rounded(theme().radius_xl),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h(px(240.0))
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap_1()
                            .px_6()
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
                            .child("Larkspur coast path"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("Eight stops over 18 km, scroll down to walk the route"),
                    ),
            )
            .child(
                HorizontalScroll::new()
                    .container_ref(container_ref)
                    .frame_look(Look::new().h(px(480.0)))
                    .aria_label("Stops on the Larkspur coast path")
                    .children(STOPS.into_iter().map(stop_card)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .h(px(240.0))
                            .items_center()
                            .justify_center()
                            .text_size(px(13.0)),
                    )
                    .child("End of the route"),
            )
    }
}
