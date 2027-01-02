use ndekoui_gpui::motion::use_scroll_container;
use ndekoui_gpui::prelude::*;

use crate::components::core::sticky_scroll::{StickyScroll, StickyScrollStep};

#[derive(Clone)]
struct Step {
    title: &'static str,
    description: &'static str,
    image: &'static str,
}

const STEPS: [Step; 4] = [
    Step {
        title: "Plan the route at home",
        description: "Draw the walk on the map, see the climbs ahead of time and the places to refill water on the way.",
        image: "/images/scenes/scene-01.svg",
    },
    Step {
        title: "Keep the map offline",
        description: "The route and twenty kilometres around it stay on the phone, for the valleys where the signal drops.",
        image: "/images/scenes/scene-03.svg",
    },
    Step {
        title: "Walk without looking down",
        description: "A short vibration before every turn, so the phone can stay in a pocket for most of the day.",
        image: "/images/scenes/scene-06.svg",
    },
    Step {
        title: "Share the day",
        description: "Distance, time and the three photos you starred, in one card your friends can open without an account.",
        image: "/images/scenes/scene-07.svg",
    },
];

fn scene_frame(image: &'static str) -> AnyElement {
    div()
        .look(
            Look::new()
                .bg(theme().foreground.opacity(0.04))
                .rounded(theme().radius_2xl)
                .p_1p5(),
        )
        .child(
            img(image)
                .look(
                    Look::new()
                        .aspect_ratio(3.0 / 2.0)
                        .w_full()
                        .rounded(theme().radius_2xl + px(-6.0))
                        .object_fit(ObjectFit::Cover),
                )
                .aria_label(""),
        )
        .into_any_element()
}

fn drawn_step(step: Step) -> StickyScrollStep {
    StickyScrollStep {
        title: step.title.into_any_element(),
        description: step.description.into_any_element(),
        media: scene_frame(step.image),
    }
}

pub struct StickyScrollTour {
    key: Key,
}

component!(StickyScrollTour);
ndekoui_gpui::default_new!(StickyScrollTour);

#[allow(dead_code)]
impl StickyScrollTour {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for StickyScrollTour {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let container_ref = use_scroll_container(window, cx);
        let steps = STEPS.map(drawn_step).into();

        div()
            .id("scroller")
            .track_scroll(&container_ref.handle())
            .look(
                Look::new()
                    .relative()
                    .h(px(480.0))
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
                            .h(px(160.0))
                            .flex_col()
                            .justify_end()
                            .gap_1()
                            .pb_4(),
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
                            .child("A day out with Fernpath"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("Four steps, one picture each"),
                    ),
            )
            .child(
                StickyScroll::new()
                    .steps(steps)
                    .container_ref(container_ref)
                    .frame_look(Look::new().h(px(480.0)))
                    .step_look(Look::new().min_h(px(320.0))),
            )
            .child(div().look(Look::new().h(px(200.0))))
    }
}
