use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::DownloadIcon;

use crate::components::ui::button::Button;

const SLIDE: &str = "transition-[translate,opacity] ease-(--ease-out-strong)";

const LABEL_SLIDE: &str = "duration-200 group-hover/button:-translate-x-3 group-hover/button:opacity-0 group-hover/button:duration-150";

const ICON_SLIDE: &str = "translate-x-3 opacity-0 duration-150 group-hover/button:translate-x-0 group-hover/button:opacity-100 group-hover/button:duration-200";

/// On hover the label slides out and a download icon slides in to take its
/// place.
#[component]
pub fn Button55() -> impl IntoView {
    let class = cn(&[SLIDE, LABEL_SLIDE]);
    let class_2 = cn(&[
        SLIDE,
        ICON_SLIDE,
        "absolute inset-0 flex items-center justify-center",
    ]);
    view! {
        <Button class="overflow-hidden">
            <span class=class>"Download"</span>
            <span aria-hidden="true" class=class_2>
                <DownloadIcon />
            </span>
        </Button>
    }
}
