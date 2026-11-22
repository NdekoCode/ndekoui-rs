use dioxus::prelude::*;
use ndekoui_dioxus::icons::StarIcon;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::Button;

const BASE_STARS: i32 = 729;

/// A primary star button with a quiet count.
#[component]
pub fn Button44() -> Element {
    let mut is_starred = use_signal(|| false);
    let own_star = i32::from(is_starred());
    let star_count = BASE_STARS + own_star;
    let star_count_value = f64::from(star_count);
    let toggle_star = move |_| is_starred.toggle();
    rsx! {
        Button { aria_pressed: "{is_starred()}", onclick: toggle_star,
            StarIcon { class: "-ms-1 opacity-60 transition-opacity duration-150 group-aria-pressed/button:opacity-100" }
            span { class: "flex items-baseline gap-2",
                "Star"
                span { class: "text-primary-foreground/70 relative flex text-xs tabular-nums",
                    span { class: "flex", aria_hidden: "true",
                        MotionNumber { value: star_count_value }
                    }
                    span { class: "sr-only",
                        "{star_count}"
                        " stars"
                    }
                }
            }
        }
    }
}
