use ndekoui_gpui::icons::StarIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

const STAR_POSITIONS: [usize; 5] = [1, 2, 3, 4, 5];

#[derive(Clone)]
struct RatingFilter {
    rating: i32,
    count: &'static str,
}

const RATING_FILTERS: [RatingFilter; 5] = [
    RatingFilter {
        rating: 5,
        count: "5,168",
    },
    RatingFilter {
        rating: 4,
        count: "4,726",
    },
    RatingFilter {
        rating: 3,
        count: "3,234",
    },
    RatingFilter {
        rating: 2,
        count: "1,842",
    },
    RatingFilter {
        rating: 1,
        count: "452",
    },
];

fn count_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(relative(1.0))
        .font_weight(FontWeight::NORMAL)
        .tabular()
}

fn stars_label_of(rating: i32) -> String {
    if rating == 1 {
        return "1 star".to_string();
    }
    format!("{rating} stars")
}

fn star_tone_of(position: i32, rating: i32) -> Look {
    if position <= rating {
        return Look::new().text_color(theme().warning);
    }
    Look::new().text_color(theme().foreground.opacity(0.15))
}

struct Stars {
    key: Key,
    rating: i32,
}

component!(Stars);

impl Stars {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            rating: 0,
        }
    }

    pub fn rating(mut self, rating: i32) -> Self {
        self.rating = rating;
        self
    }
}

impl RenderOnce for Stars {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { rating, .. } = self;

        div()
            .look(Look::new().flex().items_center())
            .data("aria-hidden", true)
            .children(STAR_POSITIONS.into_iter().map(|position| {
                let tone = star_tone_of(position as i32, rating);
                StarIcon::new()
                    .key(position)
                    .look(cn([Look::new().size_4(), tone]))
                    .filled()
                    .into_any_element()
            }))
    }
}

pub struct Radio06 {
    key: Key,
}

component!(Radio06);
ndekoui_gpui::default_new!(Radio06);

#[allow(dead_code)]
impl Radio06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let all_id = format!("{id}-all");
        RadioGroup::new()
            .default_value("all")
            .aria_label("Filter reviews")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(RadioGroupItem::new().value("all").id(all_id.clone()))
                    .child(
                        Label::new()
                            .r#for(all_id)
                            .child("All reviews")
                            .child(div().look(count_look()).child("(12,921)")),
                    ),
            )
            .children(RATING_FILTERS.iter().map(|filter| {
                let value = filter.rating.to_string();
                let item_id = format!("{id}-{value}");
                div()
                    .id(value.clone())
                    .look(Look::new().flex().items_center().gap_2())
                    .child(RadioGroupItem::new().value(value).id(item_id.clone()))
                    .child(
                        Label::new()
                            .look(Look::new().gap_1())
                            .r#for(item_id)
                            .child(Stars::new().rating(filter.rating))
                            .child(
                                div()
                                    .look(Look::new().sr_only())
                                    .child(stars_label_of(filter.rating)),
                            )
                            .child(
                                div()
                                    .look(count_look())
                                    .child(format!("({})", filter.count)),
                            ),
                    )
                    .into_any_element()
            }))
    }
}
