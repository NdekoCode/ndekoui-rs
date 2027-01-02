use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowRightIcon;

use super::content::docs_path_of;
use super::introduction::{HIGHLIGHTS, Highlight};
use crate::docs::docs_example_at;
use crate::docs::motion::motion_example_path_of;
use crate::site::tray::{Tray, TrayCell};

const LINK: &str = "group focus-visible:ring-ring/25 flex w-fit items-center gap-1 rounded-md text-base font-medium outline-none focus-visible:ring-[3px]";

#[component]
fn HighlightCell(highlight: &'static Highlight) -> Element {
    let slug = highlight.slug;
    let example = highlight.example;
    let example_path = motion_example_path_of(slug, example).unwrap_or_default();
    let Some(entry) = docs_example_at(&example_path) else {
        return rsx! {};
    };
    let page_path = docs_path_of(slug);
    let demo = (entry.demo)();
    rsx! {
        TrayCell { class: "flex flex-col p-5",
            a { href: page_path, class: LINK,
                "{highlight.name}"
                ArrowRightIcon { class: "text-muted-foreground size-3.5 transition-transform duration-150 group-hover:translate-x-0.5" }
            }
            p { class: "text-muted-foreground text-[13px]", "{highlight.motion}" }
            div { class: "flex h-36 items-center justify-center", {demo} }
        }
    }
}

#[component]
pub fn MotionHighlights() -> Element {
    rsx! {
        Tray { class: "sm:grid-cols-2 lg:grid-cols-3",
            for highlight in HIGHLIGHTS.iter() {
                HighlightCell { key: "{highlight.slug}", highlight }
            }
        }
    }
}
