use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::StarIcon;
use ndekoui_leptos::use_id;

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

const STARS: [usize; 5] = [1, 2, 3, 4, 5];

const STAR: &str = "size-6 transition-[color,scale] duration-150 group-hover:scale-110";

const STAR_OPTION: &str = "group relative cursor-pointer rounded-md p-0.5 outline-none has-focus-visible:ring-[3px] has-focus-visible:ring-ring/25";

fn stars_label_of(stars: i32) -> String {
    if stars == 1 {
        return "1 star".to_string();
    }
    format!("{stars} stars")
}

fn shown_rating_of(hover_rating: i32, rating: i32) -> i32 {
    if hover_rating > 0 {
        return hover_rating;
    }
    rating
}

fn star_tone_of(star: i32, shown_rating: i32) -> &'static str {
    if star <= shown_rating {
        return "text-warning";
    }
    "text-foreground/15"
}

fn star_of(
    star: usize,
    rating: RwSignal<i32>,
    hover_rating: RwSignal<i32>,
) -> impl IntoView + use<> {
    let shown_rating = move || shown_rating_of(hover_rating.get(), rating.get());
    let tone = move || star_tone_of(star as i32, shown_rating());
    let value = star.to_string();
    let text = stars_label_of(star as i32);
    view! {
        <label class=STAR_OPTION on:mouseenter=move |_| hover_rating.set(star as i32)>
            <RadioGroupItem value=value class="sr-only" />
            <StarIcon fill="currentColor" class=Signal::derive(move || cn(&[STAR, tone()])) />
            <span class="sr-only">{text}</span>
        </label>
    }
}

/// Five stars that light up under the pointer and keep the chosen rating.
#[component]
pub fn Radio16() -> impl IntoView {
    let rating = RwSignal::new(0);
    let hover_rating = RwSignal::new(0);
    let caption_id = use_id();
    let stars = {
        move || {
            let stars = STARS
                .into_iter()
                .map(|entry| star_of(entry, rating, hover_rating));
            stars.collect_view()
        }
    };
    let clear_hover_rating = move |_| hover_rating.set(0);
    view! {
        <div class="flex flex-col gap-3">
            <span
                id=caption_id.clone()
                class="text-foreground text-[13px] leading-none font-medium"
            >
                "Rate your experience"
            </span>
            <RadioGroup
                attr:aria-labelledby=caption_id.clone()
                on_value_change=move |value: String| { if let Ok(number) = value.parse::<i32>() { rating.set(number) } }
                on_mouse_leave=clear_hover_rating
                class="inline-flex gap-0"
            >
                {stars}
            </RadioGroup>
        </div>
    }
}
