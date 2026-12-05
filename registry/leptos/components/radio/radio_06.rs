use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::StarIcon;
use ndekoui_leptos::use_id;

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

fn position_of(position: usize, rating: i32) -> impl IntoView + use<> {
    let tone = star_tone_of(position as i32, rating);
    let icon_class = cn(&["size-4", tone]);
    view! { <StarIcon fill="currentColor" class=icon_class /> }
}

fn filter_of(filter: &'static RatingFilter, id: String) -> impl IntoView + use<> {
    let value = filter.rating.to_string();
    let item_id = format!("{id}-{value}");
    let rating = filter.rating;
    let text = stars_label_of(filter.rating);
    let text_2 = filter.count;
    view! {
        <div class="flex items-center gap-2">
            <RadioGroupItem value=value.clone() id=item_id.clone() />
            <Label attr:r#for=item_id.clone() class="gap-1">
                <Stars rating=rating />
                <span class="sr-only">{text}</span>
                <span class=COUNT>"(" {text_2} ")"</span>
            </Label>
        </div>
    }
}

#[component]
fn Stars(rating: i32) -> impl IntoView {
    let star_positions = STAR_POSITIONS
        .into_iter()
        .map(|entry| position_of(entry, rating));
    let star_positions = star_positions.collect_view();
    view! { <span aria-hidden="true" class="inline-flex items-center">{star_positions}</span> }
}

/// Filter reviews by star rating, each option with its count.
#[component]
pub fn Radio06() -> impl IntoView {
    let id = use_id();
    let all_id = format!("{id}-all");
    let rating_filters = {
        let id = StoredValue::new(id.clone());
        move || {
            let rating_filters = RATING_FILTERS
                .iter()
                .map(|entry| filter_of(entry, id.get_value()));
            rating_filters.collect_view()
        }
    };
    view! {
        <RadioGroup default_value="all" attr:aria-label="Filter reviews">
            <div class="flex items-center gap-2">
                <RadioGroupItem value="all" id=all_id.clone() />
                <Label attr:r#for=all_id.clone()>
                    "All reviews "
                    <span class=COUNT>"(12,921)"</span>
                </Label>
            </div>
            {rating_filters}
        </RadioGroup>
    }
}
