use leptos::prelude::*;
use ndekoui_leptos::icons::{EllipsisIcon, FilesIcon, FilmIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const SEGMENT: &str = "rounded-none first:rounded-s-full last:rounded-e-full focus-visible:z-10";

/// Files, media and a more button joined into one pill.
#[component]
pub fn Button33() -> impl IntoView {
    view! {
        <div class="inline-flex -space-x-px">
            <Button variant=ButtonVariant::Outline class=SEGMENT>
                <FilesIcon class="-ms-1 opacity-60" />
                "Files"
            </Button>
            <Button variant=ButtonVariant::Outline class=SEGMENT>
                <FilmIcon class="-ms-1 opacity-60" />
                "Media"
            </Button>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                attr:aria-label="More options"
                class=SEGMENT
            >
                <EllipsisIcon />
            </Button>
        </div>
    }
}
