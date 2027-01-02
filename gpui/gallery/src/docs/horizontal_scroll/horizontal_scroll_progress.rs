use ndekoui_gpui::icons::{BellIcon, CalendarIcon, CreditCardIcon, Icon, StoreIcon, UsersIcon};
use ndekoui_gpui::motion::use_scroll_container;
use ndekoui_gpui::prelude::*;

use crate::components::core::horizontal_scroll::HorizontalScroll;

#[derive(Clone, Copy)]
struct Step {
    title: &'static str,
    description: &'static str,
    icon: Icon,
}

const STEPS: [Step; 5] = [
    Step {
        title: "Draw the street",
        description: "Place every pitch on the map of the street, with its size and whether it is covered",
        icon: StoreIcon,
    },
    Step {
        title: "Pick the Saturdays",
        description: "Choose the market days of the season and the time traders can set up",
        icon: CalendarIcon,
    },
    Step {
        title: "Invite the traders",
        description: "Send one link to last season’s traders, who keep their usual pitch",
        icon: UsersIcon,
    },
    Step {
        title: "Collect the fees",
        description: "Traders pay at the end of the week, once they have seen the forecast",
        icon: CreditCardIcon,
    },
    Step {
        title: "Plan for rain",
        description: "One switch moves everyone to a covered pitch and sends them the new time",
        icon: BellIcon,
    },
];

fn step_card((index, step): (usize, Step)) -> AnyElement {
    let number = index + 1;
    let total = STEPS.len();
    let position = format!("Step {number} of {total}");

    div()
        .id(step.title)
        .look(
            Look::new()
                .bg(theme().foreground.opacity(0.04))
                .flex()
                .h(px(220.0))
                .w(px(232.0))
                .flex_shrink_0()
                .flex_col()
                .justify_between()
                .rounded(theme().radius_xl)
                .p_4(),
        )
        .child(
            div()
                .look(Look::new().flex().items_center().justify_between())
                .child(
                    div()
                        .look(
                            Look::new()
                                .gem_plate(theme().primary)
                                .size_8()
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .rounded(theme().radius_md),
                        )
                        .child(
                            (step.icon)
                                .draw()
                                .look(Look::new().size_4())
                                .into_any_element(),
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
                        .child(position),
                ),
        )
        .child(
            div()
                .look(Look::new().flex().flex_col().gap_1())
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().foreground)
                                .text_sm()
                                .line_height(rems(1.25))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(step.title),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_size(px(13.0)),
                        )
                        .child(step.description),
                ),
        )
        .into_any_element()
}

pub struct HorizontalScrollProgress {
    key: Key,
}

component!(HorizontalScrollProgress);
ndekoui_gpui::default_new!(HorizontalScrollProgress);

#[allow(dead_code)]
impl HorizontalScrollProgress {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for HorizontalScrollProgress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let container_ref = use_scroll_container(window, cx);
        let steps = STEPS.into_iter().enumerate();

        div()
            .id("scroller")
            .track_scroll(&container_ref.handle())
            .look(
                Look::new()
                    .relative()
                    .h(px(440.0))
                    .w_full()
                    .overflow_y_scroll()
                    .rounded(theme().radius_xl),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h(px(200.0))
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
                            .child("Open a market season in five steps"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("Harbor Lane organisers set it up on a Sunday evening"),
                    ),
            )
            .child(
                HorizontalScroll::new()
                    .container_ref(container_ref)
                    .frame_look(Look::new().h(px(440.0)))
                    .show_progress(true)
                    .aria_label("Steps to open a market season")
                    .children(steps.map(step_card)),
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
                    .child("The season is open"),
            )
    }
}
