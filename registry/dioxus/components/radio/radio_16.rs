use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::StarIcon;
use ndekoui_dioxus::use_id;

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

/// Five stars that light up under the pointer and keep the chosen rating.
#[component]
pub fn Radio16() -> Element {
    let mut rating = use_signal(|| 0);
    let mut hover_rating = use_signal(|| 0);
    let caption_id = use_id();
    let shown_rating = shown_rating_of(hover_rating(), rating());
    let clear_hover_rating = move |_| hover_rating.set(0);
    rsx! {
        div { class: "flex flex-col gap-3",
            span {
                id: "{caption_id}",
                class: "text-foreground text-[13px] leading-none font-medium",
                "Rate your experience"
            }
            RadioGroup {
                aria_labelledby: "{caption_id}",
                on_value_change: move |value: String| {
                    if let Ok(number) = value.parse::<i32>() {
                        rating.set(number)
                    }
                },
                onmouseleave: clear_hover_rating,
                class: "inline-flex gap-0",
                {
                    STARS
                        .into_iter()
                        .map(|star| {
                            let tone = star_tone_of(star as i32, shown_rating);
                            rsx! {
                                label {
                                    key: "{star}",
                                    class: STAR_OPTION,
                                    onmouseenter: move |_| hover_rating.set(star as i32),
                                    RadioGroupItem { value: star.to_string(), class: "sr-only" }
                                    StarIcon { fill: "currentColor", class: cn(&[STAR, tone]) }
                                    span { class: "sr-only", {stars_label_of(star as i32)} }
                                }
                            }
                        })
                }
            }
        }
    }
}
