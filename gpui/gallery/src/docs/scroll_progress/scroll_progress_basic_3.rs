use ndekoui_gpui::motion::{SpringOptions, use_scroll_container};
use ndekoui_gpui::prelude::*;

use crate::components::core::scroll_progress::ScrollProgress;

const ARTICLE: [&str; 10] = [
    "Harbor Lane started as a spreadsheet. Three volunteers kept the stall bookings for the Saturday market in one shared file, and every Friday night someone overwrote someone else.",
    "When the market grew to sixty stalls, the file stopped working. Traders called to ask whether their pitch was confirmed, and the answer was often a guess.",
    "We spent the first week watching. Léa sat at the welcome desk with a notebook and wrote down every question a trader asked before nine in the morning.",
    "Most questions were the same four: where is my pitch, can I swap with a neighbour, when do I pay, and who do I call if it rains.",
    "The new booking page answers those four questions on one screen. A trader sees the map of the street, their pitch in the brand colour and the neighbours on either side.",
    "Swapping became a request instead of a phone call. The other trader gets a message, accepts or declines, and the map updates for both of them.",
    "Payment moved to the end of the week. Kofi argued for it after noticing that most traders waited for the weather forecast before committing.",
    "The rain plan is a single switch for the organisers. When it is on, every trader gets the covered pitch assigned to them and a short note with the new time.",
    "We kept the spreadsheet as an export. The volunteers still like to print it on Saturday morning, and nothing about the new tool should take that away from them.",
    "Six weeks in, the Friday night calls have stopped. The welcome desk now hands out coffee instead of answers.",
];

const BOUNCY_SPRING: SpringOptions = SpringOptions {
    stiffness: Some(280.0),
    damping: Some(18.0),
    mass: Some(0.3),
    ..SpringOptions::NONE
};

pub struct ScrollProgressBasic3 {
    key: Key,
}

component!(ScrollProgressBasic3);
ndekoui_gpui::default_new!(ScrollProgressBasic3);

#[allow(dead_code)]
impl ScrollProgressBasic3 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ScrollProgressBasic3 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let container_ref = use_scroll_container(window, cx);
        let paragraphs = ARTICLE.into_iter().map(|paragraph| {
            div()
                .id(paragraph)
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .pb_4()
                        .text_sm()
                        .line_height(rems(1.25)),
                )
                .child(paragraph)
                .into_any_element()
        });

        let article = div()
            .id("scroller")
            .track_scroll(&container_ref.handle())
            .look(
                Look::new()
                    .h(px(350.0))
                    .overflow_y_scroll()
                    .px_8()
                    .pt_16()
                    .pb_16(),
            )
            .children(paragraphs);

        div()
            .look(Look::new().relative().w_full())
            .child(article)
            .child(
                div().look(
                    Look::new()
                        .gradient(
                            180.0,
                            &[(theme().card, 0.0), (theme().card.opacity(0.0), 1.0)],
                        )
                        .pointer_events_none()
                        .absolute()
                        .top_0()
                        .left_0()
                        .h_24()
                        .w_full(),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .pointer_events_none()
                            .absolute()
                            .top_0()
                            .left_0()
                            .w_full(),
                    )
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.05))
                                .absolute()
                                .top_0()
                                .left_0()
                                .h_0p5()
                                .w_full(),
                        ),
                    )
                    .child(
                        ScrollProgress::new()
                            .look(
                                Look::new()
                                    .gradient(
                                        90.0,
                                        &[
                                            (theme().foreground.opacity(0.0), 0.0),
                                            (theme().foreground, 0.75),
                                            (theme().foreground, 1.0),
                                        ],
                                    )
                                    .absolute()
                                    .top_0()
                                    .h_0p5(),
                            )
                            .container_ref(container_ref)
                            .spring_options(BOUNCY_SPRING),
                    ),
            )
    }
}
