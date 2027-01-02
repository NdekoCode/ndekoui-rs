pub mod activity_card;
pub mod dashboard_card;
pub mod data;
pub mod motion_parts;
pub mod people;
pub mod working_cards;

use ndekoui_gpui::prelude::*;

use self::activity_card::ActivityCard;
use self::working_cards::{OpenTasksCard, TeamCard};

pub struct EmptyStates03 {
    key: Key,
}

component!(EmptyStates03);
ndekoui_gpui::default_new!(EmptyStates03);

#[allow(dead_code)]
impl EmptyStates03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for EmptyStates03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .min_h(vh(100.0))
                    .px_4()
                    .py_8()
                    .sm(|look| look.px_8().py_10()),
            )
            .child(
                div()
                    .look(Look::new().mx_auto().max_w(rems(56.0)))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("This week"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Mossline Web · Nov 2 to Nov 8"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mt_5()
                                    .grid()
                                    .gap_4()
                                    .at_container(px(768.0), |look| look.grid_cols(2)),
                            )
                            .child(OpenTasksCard::new())
                            .child(TeamCard::new())
                            .child(ActivityCard::new().look(
                                Look::new().at_container(px(768.0), |look| look.col_span(2)),
                            )),
                    ),
            )
    }
}
