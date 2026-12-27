use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FolderOpenIcon, SearchIcon};
use ndekoui_dioxus::motion::use_measured_size;

use super::dom::has_command;
use super::file_item::{FileItem, focus_file};
use super::model::{Look, Place};
use super::store::{Store, act};

const TILE_PX: f64 = 144.0;

const GAP_PX: f64 = 8.0;

fn list_look_of(look: Look) -> &'static str {
    match look {
        Look::Grid => "grid grid-cols-[repeat(auto-fill,minmax(9rem,1fr))] gap-2",
        Look::List => "flex flex-col gap-px",
    }
}

fn columns_of(look: Look, width: f64) -> i32 {
    match look {
        Look::Grid => {
            let columns = ((width + GAP_PX) / (TILE_PX + GAP_PX)).floor();
            columns.max(1.0) as i32
        }
        Look::List => 1,
    }
}

fn step_of(key: &Key, columns: i32) -> Option<i32> {
    match key {
        Key::ArrowLeft => Some(-1),
        Key::ArrowRight => Some(1),
        Key::ArrowUp => Some(-columns),
        Key::ArrowDown => Some(columns),
        _ => None,
    }
}

#[component]
fn Nothing(store: Store) -> Element {
    let query = store.read().query.trim().to_string();
    let place = store.read().place;
    let (title, hint) = match place {
        Place::Starred => ("Nothing starred yet", "Add a star from the menu of a file."),
        Place::Folder(_) => ("This folder is empty", "Upload files or move some here."),
    };
    rsx! {
        div { class: "text-muted-foreground flex flex-1 flex-col items-center justify-center gap-1 p-6 text-center",
            if query.is_empty() {
                FolderOpenIcon { class: "mb-2 size-6" }
                p { class: "text-foreground text-sm font-medium", "{title}" }
                p { class: "text-[13px]", "{hint}" }
            } else {
                SearchIcon { class: "mb-2 size-6" }
                p { class: "text-foreground text-sm font-medium", "No file called {query}" }
                p { class: "text-[13px]", "Try a shorter word." }
            }
        }
    }
}

#[component]
pub fn FileList(store: Store, is_narrow: bool) -> Element {
    let measured = use_measured_size();
    let cabinet = store.read();
    let items = cabinet.shown();
    let look = cabinet.look;
    let press = move |event: KeyboardEvent| {
        let is_ignored = has_command(&event) || event.modifiers().alt();
        if is_ignored {
            return;
        }
        let width = measured.size().map_or(0.0, |size| size.width);
        let columns = columns_of(look, width);
        let Some(step) = step_of(&event.key(), columns) else {
            return;
        };
        event.prevent_default();
        let mut next = None;
        act(store, |cabinet| next = cabinet.step(step));
        if let Some(id) = next {
            focus_file(id);
        }
    };
    rsx! {
        div { class: "flex min-h-0 flex-1 flex-col overflow-y-auto px-2 pb-24 @4xl:px-3",
            if items.is_empty() {
                Nothing { store }
            } else {
                ul {
                    aria_label: cabinet.title(),
                    class: list_look_of(look),
                    onresize: move |event| measured.measure(event),
                    onkeydown: press,
                    for item in items {
                        FileItem { key: "{item.id}", store, item, look, is_narrow }
                    }
                }
            }
        }
    }
}
