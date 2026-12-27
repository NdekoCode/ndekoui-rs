use dioxus::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

use super::model::{BatchRow, Shelf, Studio};
use super::picture_view::PictureTile;

const PICTURES: &str = "grid grid-cols-2 items-start gap-2 @2xl:grid-cols-4";

#[component]
fn BatchSection(row: BatchRow, on_open: EventHandler<u32>) -> Element {
    rsx! {
        section { "aria-label": "{row.prompt}", class: "flex flex-col gap-2.5",
            div { class: "flex flex-col gap-0.5",
                h2 { class: "text-sm font-medium text-pretty", "{row.prompt}" }
                p { class: "text-muted-foreground text-xs tabular-nums", "{row.line}" }
            }
            div { class: PICTURES, "aria-busy": "{row.is_running}",
                for picture in row.pictures {
                    PictureTile { key: "{picture.id}", picture, on_open }
                }
            }
        }
    }
}

#[component]
pub fn Generations(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let rows = studio.read().batch_rows();
    let is_empty = rows.is_empty();
    rsx! {
        div { class: "flex flex-col gap-8",
            if is_empty {
                p { class: "text-muted-foreground py-24 text-center text-[13px]", "Nothing drawn yet. Describe a picture below." }
            }
            for row in rows {
                BatchSection {
                    key: "{row.id}",
                    row,
                    on_open: move |id: u32| studio.write().show(id),
                }
            }
        }
    }
}

#[component]
pub fn Collection(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let pictures = studio.read().saved_pictures();
    if pictures.is_empty() {
        return rsx! {
            div { class: "flex flex-col items-center gap-1 py-24 text-center",
                p { class: "text-sm font-medium", "The collection is empty" }
                p { class: "text-muted-foreground max-w-72 text-xs text-pretty", "Open a picture and save it to find it here." }
                Button {
                    variant: ButtonVariant::Outline,
                    class: "mt-3",
                    onclick: move |_| studio.write().show_shelf(Shelf::Generations.label()),
                    "See generations"
                }
            }
        };
    }
    rsx! {
        div { class: PICTURES,
            for picture in pictures {
                PictureTile {
                    key: "{picture.id}",
                    picture,
                    on_open: move |id: u32| studio.write().show(id),
                }
            }
        }
    }
}
