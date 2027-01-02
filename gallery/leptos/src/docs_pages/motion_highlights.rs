use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowRightIcon;

use super::content::docs_path_of;
use super::introduction::{HIGHLIGHTS, Highlight};
use crate::docs::docs_example_at;
use crate::docs::motion::motion_example_path_of;
use crate::site::tray::{Tray, TrayCell};

const LINK: &str = "group focus-visible:ring-ring/25 flex w-fit items-center gap-1 rounded-md text-base font-medium outline-none focus-visible:ring-[3px]";

fn highlight_view(highlight: &'static Highlight) -> Option<impl IntoView> {
    let slug = highlight.slug;
    let example = highlight.example;
    let example_path = motion_example_path_of(slug, example)?;
    let entry = docs_example_at(&example_path)?;
    let page_path = docs_path_of(slug);
    Some(view! {
        <TrayCell class="flex flex-col p-5">
            <a href=page_path class=LINK>
                {highlight.name}
                <ArrowRightIcon class="text-muted-foreground size-3.5 transition-transform duration-150 group-hover:translate-x-0.5" />
            </a>
            <p class="text-muted-foreground text-[13px]">{highlight.motion}</p>
            <div class="flex h-36 items-center justify-center">{(entry.demo)()}</div>
        </TrayCell>
    })
}

#[component]
pub fn MotionHighlights() -> impl IntoView {
    let highlights = HIGHLIGHTS.iter().filter_map(highlight_view);
    let highlights = highlights.collect_view();
    view! {
        <Tray class="sm:grid-cols-2 lg:grid-cols-3">
            {highlights}
        </Tray>
    }
}
