use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FolderIcon, HouseIcon, IconProps, StarIcon};

use super::data::{HOME, STORAGE_KB};
use super::dom::focus_later;
use super::model::{KINDS, Place, size_words_of};
use super::parts::icon_of;
use super::store::{Store, act};

const LINK: &str = "hover:bg-foreground/[0.04] aria-[current]:bg-primary/10 aria-[current]:text-primary-ink focus-visible:ring-ring/40 flex h-8 w-full min-w-0 cursor-pointer items-center gap-2 rounded-md px-2 text-start text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] [&>svg]:size-4 [&>svg]:shrink-0";

fn indent_of(depth: usize) -> String {
    format!("padding-inline-start:{}rem", depth as f64 * 0.75 + 0.5)
}

fn show_place(store: Store, place: Place) {
    act(store, |cabinet| cabinet.go_to(place));
    focus_later("[data-sheet-open=\"folders\"]".to_string());
}

#[component]
fn PlaceLink(store: Store, place: Place, name: String, depth: usize, children: Element) -> Element {
    let is_here = store.read().place == place;
    rsx! {
        li {
            button {
                r#type: "button",
                class: LINK,
                style: indent_of(depth),
                "aria-current": is_here.then_some("page"),
                onclick: move |_| show_place(store, place),
                {children}
                span { class: "truncate", "{name}" }
            }
        }
    }
}

#[component]
fn Storage(store: Store) -> Element {
    let cabinet = store.read();
    let used = size_words_of(cabinet.used());
    let total = size_words_of(STORAGE_KB);
    rsx! {
        section { class: "bg-card hairline-ring ring-border flex shrink-0 flex-col gap-2.5 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex flex-col",
                h2 { class: "text-[13px] font-medium", "Storage" }
                p { class: "text-muted-foreground text-xs tabular-nums", "{used} of {total} used" }
            }
            div { "aria-hidden": "true", class: "bg-foreground/[0.06] flex h-2 gap-px overflow-hidden rounded-full",
                for kind in KINDS {
                    span {
                        key: "{kind.name()}",
                        class: "h-full",
                        style: "width:{cabinet.share_of(kind):.2}%;background-color:{kind.color()}",
                    }
                }
            }
            ul { class: "flex flex-col gap-1",
                for kind in KINDS {
                    li { key: "{kind.name()}", class: "flex items-center gap-2 text-xs [&>svg]:size-3.5 [&>svg]:text-[var(--kind)]", style: "--kind:{kind.color()}",
                        {(icon_of(kind))(IconProps::default())}
                        span { class: "flex-1", {kind.plural()} }
                        span { class: "text-muted-foreground tabular-nums", {size_words_of(cabinet.used_by(kind))} }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Sidebar(store: Store) -> Element {
    let cabinet = store.read();
    let folders = cabinet.folder_tree().into_iter().skip(1);
    let folders: Vec<(u32, usize)> = folders.collect();
    rsx! {
        div { class: "flex min-h-0 w-full flex-1 flex-col gap-4",
            nav { aria_label: "Folders", class: "min-h-0 flex-1 overflow-y-auto p-1",
                ul { class: "flex flex-col gap-px",
                    PlaceLink { store, place: Place::Folder(HOME), name: "My files", depth: 0, HouseIcon {} }
                    PlaceLink { store, place: Place::Starred, name: "Starred", depth: 0, StarIcon {} }
                }
                h2 { class: "text-muted-foreground px-2 pt-4 pb-1 text-xs font-medium", "Folders" }
                ul { class: "flex flex-col gap-px",
                    for (id, depth) in folders {
                        PlaceLink {
                            key: "{id}",
                            store,
                            place: Place::Folder(id),
                            name: cabinet.name_of(id),
                            depth: depth - 1,
                            FolderIcon {}
                        }
                    }
                }
            }
            Storage { store }
        }
    }
}
