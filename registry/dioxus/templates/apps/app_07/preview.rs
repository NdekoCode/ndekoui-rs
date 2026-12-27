use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FoldersIcon, PencilIcon, StarIcon, TrashIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::file_item::start_renaming;
use super::model::{Item, Kind, size_words_of};
use super::parts::{Picture, delete_selected};
use super::store::{Store, act};

#[component]
fn Fact(label: &'static str, value: String) -> Element {
    rsx! {
        div { class: "flex items-baseline justify-between gap-3 py-1.5 text-[13px]",
            dt { class: "text-muted-foreground", "{label}" }
            dd { class: "min-w-0 truncate tabular-nums", "{value}" }
        }
    }
}

#[component]
fn Actions(store: Store, item: Item) -> Element {
    let id = item.id;
    rsx! {
        div { class: "flex items-center gap-1",
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                class: "flex-1",
                onclick: move |_| {
                    act(store, |cabinet| cabinet.is_preview_open = false);
                    start_renaming(store);
                },
                PencilIcon {}
                "Rename"
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: "aria-pressed:text-warning-foreground aria-pressed:[&>svg]:fill-current",
                aria_label: "Star",
                aria_pressed: "{item.is_starred}",
                onclick: move |_| act(store, |cabinet| cabinet.toggle_star(id)),
                StarIcon {}
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Move to folder",
                onclick: move |_| act(store, |cabinet| cabinet.start_moving()),
                FoldersIcon {}
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Delete",
                onclick: move |_| delete_selected(store),
                TrashIcon {}
            }
        }
    }
}

#[component]
fn OneItem(store: Store, item: Item) -> Element {
    let cabinet = store.read();
    let is_folder = item.kind == Kind::Folder;
    let inside = count_of(cabinet.count_in(item.id), "item", None);
    rsx! {
        Picture { item: item.clone(), class: "aspect-[4/3] w-full shrink-0 rounded-xl [&>svg]:size-12" }
        div { class: "flex flex-col gap-0.5",
            h2 { class: "text-[15px] font-semibold text-balance break-words", "{item.name}" }
            p { class: "text-muted-foreground text-xs", {item.kind.name()} }
        }
        Actions { store, item: item.clone() }
        if !item.excerpt.is_empty() {
            p { class: "bg-foreground/[0.04] rounded-lg p-3 text-[13px] leading-5 text-pretty", "{item.excerpt}" }
        }
        dl { class: "divide-border/60 flex flex-col divide-y",
            Fact { label: "Size", value: size_words_of(cabinet.weight_of(&item)) }
            if is_folder {
                Fact { label: "Holds", value: inside }
            }
            Fact { label: "Changed", value: item.changed.to_string() }
            Fact { label: "Kept in", value: cabinet.name_of(item.parent) }
        }
    }
}

#[component]
pub fn Preview(store: Store) -> Element {
    let cabinet = store.read();
    let only = cabinet.only_selected().cloned();
    let count = cabinet.selected.len();
    let chosen = cabinet.selected.iter().filter_map(|id| cabinet.item(*id));
    let weight: u32 = chosen.map(|item| cabinet.weight_of(item)).sum();
    rsx! {
        div { class: "flex min-h-0 w-full flex-1 flex-col gap-4 overflow-y-auto p-1",
            if let Some(item) = only {
                OneItem { store, item }
            } else if count > 1 {
                h2 { class: "text-[15px] font-semibold", {count_of(count, "item", None)} }
                p { class: "text-muted-foreground text-[13px] tabular-nums", "{size_words_of(weight)} together" }
            } else {
                h2 { class: "text-[15px] font-semibold", "Nothing selected" }
                p { class: "text-muted-foreground text-[13px] text-balance", "Choose a file to see what it holds. Press Enter to open a folder." }
            }
        }
    }
}
