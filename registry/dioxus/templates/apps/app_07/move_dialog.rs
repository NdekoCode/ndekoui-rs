use dioxus::prelude::*;
use ndekoui_dioxus::icons::FolderIcon;

use crate::components::lib::words::count_of;
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};

use super::parts::move_selected;
use super::store::{Store, act};

const CHOICE: &str = "hover:bg-foreground/[0.05] focus-visible:ring-ring/40 flex h-9 w-full cursor-pointer items-center gap-2 rounded-md px-2 text-start text-sm outline-none transition-colors duration-150 focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-45";

fn indent_of(depth: usize) -> String {
    format!("padding-inline-start:{}rem", depth as f64 + 0.5)
}

#[component]
pub fn MoveDialog(store: Store) -> Element {
    let cabinet = store.read();
    let items = count_of(cabinet.moving.len(), "item", None);
    rsx! {
        Dialog {
            open: cabinet.is_moving,
            on_open_change: move |is_open: bool| act(store, |cabinet| cabinet.is_moving = is_open),
            DialogContent { class: "sm:max-w-sm",
                div { class: "flex flex-col gap-4",
                    DialogHeader {
                        DialogTitle { "Move {items}" }
                        DialogDescription { "Choose the folder to move to." }
                    }
                    ul { class: "-mx-2 flex max-h-72 flex-col gap-px overflow-y-auto p-1",
                        for (id, depth) in cabinet.folder_tree() {
                            li { key: "{id}",
                                button {
                                    r#type: "button",
                                    class: CHOICE,
                                    style: indent_of(depth),
                                    disabled: !cabinet.can_move_to(id),
                                    onclick: move |_| move_selected(store, id),
                                    FolderIcon { class: "text-primary-ink size-4 shrink-0" }
                                    span { class: "truncate", {cabinet.name_of(id)} }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
