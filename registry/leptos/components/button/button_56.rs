use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ArrowUpRightIcon;

use crate::components::ui::button::Button;

const TRAVEL: &str = "transition-[translate] ease-(--ease-out-strong)";

const LEAVING_ARROW: &str = "duration-250 group-hover/button:translate-x-5 group-hover/button:-translate-y-5 group-hover/button:duration-200";

const ARRIVING_ARROW: &str = "absolute -translate-x-5 translate-y-5 duration-200 group-hover/button:translate-x-0 group-hover/button:translate-y-0 group-hover/button:duration-250";

/// The arrow in the cap leaves to the top right on hover while the next one
/// arrives from the bottom left.
#[component]
pub fn Button56() -> impl IntoView {
    let icon_class = cn(&[TRAVEL, LEAVING_ARROW]);
    let icon_class_2 = cn(&[TRAVEL, ARRIVING_ARROW]);
    view! {
        <Button class="pe-1">
            "Read the guide"
            <span
                aria-hidden="true"
                class="bg-primary-foreground/15 relative flex size-6 items-center justify-center overflow-hidden rounded-full"
            >
                <ArrowUpRightIcon class=icon_class />
                <ArrowUpRightIcon class=icon_class_2 />
            </span>
        </Button>
    }
}
