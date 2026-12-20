//! The pages of ndekoui's Safari page, one picture each, as
//! `app/docs/safari/safari-pages.tsx` draws it.

use leptos::prelude::*;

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
pub fn SafariPages() -> impl IntoView {
    let page_id = RwSignal::new(PAGES[0].id.to_string());
    let page = move || page_id.with(|id| page_of(id));
    let pressed = Signal::derive(move || Some(vec![page_id.get()]));
    let url = Signal::derive(move || page().url.to_string());
    let src = Signal::derive(move || Some(page().src.to_string()));
    let label = Signal::derive(move || Some(label_of(page())));
    let select_page = move |values: Vec<String>| {
        let Some(next) = values.into_iter().next() else {
            return;
        };
        page_id.set(next);
    };
    let options = move || {
        let items = PAGES.iter().map(
            |option| view! { <ToggleGroupItem value=option.id>{option.label}</ToggleGroupItem> },
        );
        items.collect_view()
    };

    view! {
        <div class="flex w-full max-w-2xl flex-col items-center gap-6 px-4 py-10">
            <Safari url=url image_src=src label=label />
            <ToggleGroup
                travel=true
                variant=ToggleVariant::Outline
                size=ToggleSize::Sm
                attr:aria-label="Page"
                value=pressed
                on_value_change=select_page
            >
                {options}
            </ToggleGroup>
        </div>
    }
}
