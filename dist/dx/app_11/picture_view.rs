use dioxus::prelude::*;
use ndekoui_dioxus::icons::BookmarkIcon;

use super::model::Picture;
use super::picture::{Ratio, shapes_of};

const TILE: &str = "group bg-foreground/[0.04] focus-visible:ring-ring/40 relative block w-full cursor-pointer overflow-hidden rounded-lg outline-none focus-visible:ring-[3px] disabled:cursor-default";

fn view_box_of(ratio: Ratio) -> String {
    let (width, height) = ratio.size();
    format!("0 0 {width} {height}")
}

fn label_of(picture: &Picture) -> String {
    if picture.progress < 100 {
        return format!("Drawing {}", picture.prompt);
    }
    format!("Open {}", picture.prompt)
}

#[component]
pub fn Drawing(picture: Picture, #[props(into)] class: Option<String>) -> Element {
    let shapes = shapes_of(picture.seed, &picture.recipe);
    let ready = shapes.len() * picture.progress as usize / 100;
    rsx! {
        svg {
            "viewBox": view_box_of(picture.recipe.ratio),
            "aria-hidden": "true",
            class,
            for (index , shape) in shapes.into_iter().take(ready).enumerate() {
                path {
                    key: "{index}",
                    "d": shape.path,
                    style: shape.fill,
                    class: "transition-opacity duration-200 starting:opacity-0 motion-reduce:transition-none",
                }
            }
        }
    }
}

#[component]
pub fn PictureTile(picture: Picture, on_open: EventHandler<u32>) -> Element {
    let id = picture.id;
    let is_running = picture.progress < 100;
    let is_saved = picture.is_saved;
    let label = label_of(&picture);
    rsx! {
        button {
            r#type: "button",
            "aria-label": label,
            "data-picture": "{id}",
            disabled: is_running,
            onclick: move |_| on_open.call(id),
            class: TILE,
            Drawing {
                picture,
                class: "block w-full transition-transform duration-200 ease-(--ease-out-strong) group-active:scale-[0.98] motion-reduce:transition-none",
            }
            if is_saved {
                span { class: "bg-card text-primary-ink absolute end-1.5 top-1.5 flex size-6 items-center justify-center rounded-full",
                    BookmarkIcon { class: "size-3.5" }
                    span { class: "sr-only", "In the collection" }
                }
            }
        }
    }
}
