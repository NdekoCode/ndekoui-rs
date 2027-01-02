use ndekoui_gpui::prelude::*;

use crate::components::core::safari::Safari;
use crate::components::ui::toggle::{ToggleSize, ToggleVariant};
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

#[derive(Clone)]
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

pub struct SafariPages {
    key: Key,
}

component!(SafariPages);
ndekoui_gpui::default_new!(SafariPages);

#[allow(dead_code)]
impl SafariPages {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SafariPages {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let page_id = use_signal(window, cx, || PAGES[0].id.to_string());
        let pressed = page_id();
        let page = page_of(&pressed);
        let select_page = move |values: Vec<String>| {
            let Some(next) = values.into_iter().next() else {
                return;
            };
            page_id.set(next);
        };

        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(42.0))
                    .flex_col()
                    .items_center()
                    .gap_6()
                    .px_4()
                    .py_10(),
            )
            .child(
                Safari::new()
                    .url(page.url)
                    .image_src(page.src)
                    .label(label_of(page)),
            )
            .child(
                ToggleGroup::new()
                    .travel(true)
                    .variant(ToggleVariant::Outline)
                    .size(ToggleSize::Sm)
                    .aria_label("Page")
                    .value(vec![pressed])
                    .on_value_change(select_page)
                    .children(PAGES.iter().map(|option| {
                        ToggleGroupItem::new()
                            .key(option.id)
                            .value(option.id)
                            .child(option.label)
                    })),
            )
    }
}
