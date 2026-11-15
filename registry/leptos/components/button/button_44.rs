use leptos::prelude::*;
use ndekoui_leptos::icons::StarIcon;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::Button;

const BASE_STARS: i32 = 729;

/// A primary star button with a quiet count.
#[component]
pub fn Button44() -> impl IntoView {
    let is_starred = RwSignal::new(false);
    let own_star = move || i32::from(is_starred.get());
    let star_count = move || BASE_STARS + own_star();
    let star_count_value = Signal::derive(move || f64::from(star_count()));
    let toggle_star = move |_| is_starred.update(|current| *current = !*current);
    view! {
        <Button attr:aria-pressed=move || is_starred.get().to_string() on_click=toggle_star>
            <StarIcon
                class="-ms-1 opacity-60 transition-opacity duration-150 group-aria-pressed/button:opacity-100"
            />
            <span class="flex items-baseline gap-2">
                "Star"
                <span class="text-primary-foreground/70 relative flex text-xs tabular-nums">
                    <span class="flex" aria-hidden="true">
                        <MotionNumber value=star_count_value />
                    </span>
                    <span class="sr-only">{star_count} " stars"</span>
                </span>
            </span>
        </Button>
    }
}
