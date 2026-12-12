use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::BookmarkIcon;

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
pub fn Button24() -> impl IntoView {
    let is_bookmarked = RwSignal::new(false);
    let toggle_classes = toggle_variants(ToggleVariant::Default, ToggleSize::Default);
    let class = cn(&[&toggle_classes, BOOKMARK_TOGGLE]);
    let pressed = move || is_bookmarked.get().to_string();
    let pressed_mark = move || pressed_mark_of(is_bookmarked.get());
    let hint = move || bookmark_hint_of(is_bookmarked.get());
    let toggle_bookmark = move |_event: ev::MouseEvent| {
        is_bookmarked.update(|current| *current = !*current);
    };
    view! {
        <Tooltip>
            <TooltipTrigger
                class=class
                on_click=toggle_bookmark
                attr:aria-label="Bookmark this"
                attr:aria-pressed=pressed
                attr:data-pressed=pressed_mark
            >
                <BookmarkIcon />
            </TooltipTrigger>
            <TooltipContent>{hint}</TooltipContent>
        </Tooltip>
    }
}
