use ndekoui_gpui::prelude::*;

use crate::components::core::carousel::{
    Carousel, CarouselContent, CarouselItem, CarouselNavigation,
};

#[derive(Clone)]
struct Day {
    day: &'static str,
    date: u32,
    meetings: u32,
}

const DAYS: [Day; 7] = [
    Day {
        day: "Mon",
        date: 12,
        meetings: 3,
    },
    Day {
        day: "Tue",
        date: 13,
        meetings: 1,
    },
    Day {
        day: "Wed",
        date: 14,
        meetings: 4,
    },
    Day {
        day: "Thu",
        date: 15,
        meetings: 2,
    },
    Day {
        day: "Fri",
        date: 16,
        meetings: 1,
    },
    Day {
        day: "Sat",
        date: 17,
        meetings: 0,
    },
    Day {
        day: "Sun",
        date: 18,
        meetings: 0,
    },
];

fn meetings_label(count: u32) -> String {
    if count == 0 {
        return "Free".to_string();
    }
    if count == 1 {
        return "1 meeting".to_string();
    }
    format!("{count} meetings")
}

pub struct CarouselCustomSizes {
    key: Key,
}

component!(CarouselCustomSizes);
ndekoui_gpui::default_new!(CarouselCustomSizes);

#[allow(dead_code)]
impl CarouselCustomSizes {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CarouselCustomSizes {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().relative().w_full().max_w_80())
            .child(
                Carousel::new()
                    .child(CarouselContent::new().children(DAYS.iter().map(|day| {
                        CarouselItem::new()
                            .key(day.day)
                            .look(Look::new().flex_basis(relative(0.3333)).px_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.04))
                                            .flex()
                                            .w_full()
                                            .aspect_square()
                                            .flex_col()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_lg),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(day.day),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .text_lg()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .tabular(),
                                            )
                                            .child(day.date.to_string()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(meetings_label(day.meetings)),
                                    ),
                            )
                    })))
                    .child(CarouselNavigation::new()),
            )
    }
}
