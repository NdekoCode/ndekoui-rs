//! The pages of ndekoui's Safari page, one picture each, as
//! `app/docs/safari/safari-pages.tsx` draws it.

use dioxus::prelude::*;

use crate::components::core::safari::Safari;
use crate::components::ui::toggle::{ToggleSize, ToggleVariant};
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

struct Page {
    id: &'static str,
    label: &'static str,
    url: &'static str,
    src: &'static str,
}

const PAGES: [Page; 3] = [
    Page {
        id: "home",
        label: "Home",
        url: "tidewell.studio",
        src: "/images/scenes/scene-01.svg",
    },
    Page {
        id: "pricing",
        label: "Pricing",
        url: "tidewell.studio/pricing",
        src: "/images/scenes/scene-03.svg",
    },
    Page {
        id: "changelog",
        label: "Changelog",
        url: "tidewell.studio/changelog",
        src: "/images/scenes/scene-08.svg",
    },
];

fn page_of(id: &str) -> &'static Page {
    let found = PAGES.iter().find(|page| page.id == id);
    found.unwrap_or(&PAGES[0])
}

fn label_of(page: &Page) -> String {
    let name = page.label;
    format!("The {name} page of Tidewell Studio in a browser")
}

#[component]
pub fn SafariPages() -> Element {
    let mut page_id = use_signal(|| PAGES[0].id.to_string());
    let pressed = page_id();
    let page = page_of(&pressed);
    let select_page = move |values: Vec<String>| {
        let Some(next) = values.into_iter().next() else {
            return;
        };
        page_id.set(next);
    };

    rsx! {
        div { class: "flex w-full max-w-2xl flex-col items-center gap-6 px-4 py-10",
            Safari { url: page.url, image_src: page.src, label: label_of(page) }
            ToggleGroup {
                travel: true,
                variant: ToggleVariant::Outline,
                size: ToggleSize::Sm,
                aria_label: "Page",
                value: vec![pressed],
                on_value_change: select_page,
                for option in &PAGES {
                    ToggleGroupItem { key: "{option.id}", value: option.id, {option.label} }
                }
            }
        }
    }
}
