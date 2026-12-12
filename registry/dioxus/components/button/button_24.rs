use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::BookmarkIcon;

use crate::components::ui::toggle::{ToggleSize, ToggleVariant, toggle_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

const BOOKMARK_TOGGLE: &str = "hover:bg-primary/10 hover:text-primary-ink data-pressed:bg-primary/10 data-pressed:text-primary-ink size-8 px-0";

fn bookmark_hint_of(is_bookmarked: bool) -> &'static str {
    if is_bookmarked {
        return "Remove bookmark";
    }
    "Bookmark this"
}

/// `""` while pressed, else no attribute, as a toggle marks itself.
fn pressed_mark_of(is_pressed: bool) -> Option<&'static str> {
    is_pressed.then_some("")
}

/// A bookmark toggle whose tooltip says what a press does next. The
/// tooltip's trigger is drawn as the toggle.
#[component]
pub fn Button24() -> Element {
    let mut is_bookmarked = use_signal(|| false);
    let toggle_classes = toggle_variants(ToggleVariant::Default, ToggleSize::Default);
    let class = cn(&[&toggle_classes, BOOKMARK_TOGGLE]);
    let pressed_mark = pressed_mark_of(is_bookmarked());
    let hint = bookmark_hint_of(is_bookmarked());
    rsx! {
        Tooltip {
            TooltipTrigger {
                class,
                onclick: move |_| is_bookmarked.toggle(),
                aria_label: "Bookmark this",
                aria_pressed: "{is_bookmarked}",
                "data-pressed": pressed_mark,
                BookmarkIcon {}
            }
            TooltipContent { "{hint}" }
        }
    }
}
