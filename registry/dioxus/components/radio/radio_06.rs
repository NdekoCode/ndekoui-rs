use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::StarIcon;
use ndekoui_dioxus::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

const STAR_POSITIONS: [usize; 5] = [1, 2, 3, 4, 5];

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

const COUNT: &str = "text-muted-foreground text-xs leading-[inherit] font-normal tabular-nums";

fn stars_label_of(rating: i32) -> String {
    if rating == 1 {
        return "1 star".to_string();
    }
    format!("{rating} stars")
}

fn star_tone_of(position: i32, rating: i32) -> &'static str {
    if position <= rating {
        return "text-warning";
    }
    "text-foreground/15"
}

#[component]
fn Stars(rating: i32) -> Element {
    rsx! {
        span { aria_hidden: "true", class: "inline-flex items-center",
            {
                STAR_POSITIONS
                    .into_iter()
                    .map(|position| {
                        let tone = star_tone_of(position as i32, rating);
                        rsx! {
                            StarIcon { key: "{position}", fill: "currentColor", class: cn(&["size-4", tone]) }
                        }
                    })
            }
        }
    }
}

/// Filter reviews by star rating, each option with its count.
#[component]
pub fn Radio06() -> Element {
    let id = use_id();
    let all_id = format!("{id}-all");
    rsx! {
        RadioGroup { default_value: "all", aria_label: "Filter reviews",
            div { class: "flex items-center gap-2",
                RadioGroupItem { value: "all", id: "{all_id}" }
                Label { r#for: "{all_id}",
                    "All reviews "
                    span { class: COUNT, "(12,921)" }
                }
            }
            {
                RATING_FILTERS
                    .iter()
                    .map(|filter| {
                        let value = filter.rating.to_string();
                        let item_id = format!("{id}-{value}");
                        rsx! {
                            div { key: "{value}", class: "flex items-center gap-2",
                                RadioGroupItem { value: "{value}", id: "{item_id}" }
                                Label { r#for: "{item_id}", class: "gap-1",
                                    Stars { rating: filter.rating }
                                    span { class: "sr-only", {stars_label_of(filter.rating)} }
                                    span { class: COUNT,
                                        "("
                                        "{filter.count}"
                                        ")"
                                    }
                                }
                            }
                        }
                    })
            }
        }
    }
}
