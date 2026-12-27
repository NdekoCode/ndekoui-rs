use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    EllipsisIcon, FolderOpenIcon, FoldersIcon, PencilIcon, StarIcon, TrashIcon,
};
use ndekoui_dioxus::position::Align;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;

use super::dom::{focus_later, has_command, hold_typing};
use super::model::{Item, Kind, Look, size_words_of};
use super::parts::{Picture, delete_selected};
use super::store::{Store, act};

const HIT: &str = "focus-visible:ring-ring/40 absolute inset-0 cursor-pointer rounded-xl outline-none focus-visible:ring-[3px]";

const TILE: &str = "group/file hover:bg-foreground/[0.03] data-chosen:bg-primary/10 relative flex flex-col gap-2 rounded-xl p-2 transition-colors duration-150";

const ROW: &str = "group/file hover:bg-foreground/[0.03] data-chosen:bg-primary/10 relative flex min-h-12 items-center gap-3 rounded-xl px-2 py-1.5 transition-colors duration-150";

const MENU: &str = "text-muted-foreground size-7 shrink-0 opacity-0 group-hover/file:opacity-100 focus-visible:opacity-100 data-popup-open:opacity-100 pointer-coarse:opacity-100";

fn star_name_of(is_starred: bool) -> &'static str {
    if is_starred {
        return "Remove the star";
    }
    "Add a star"
}

pub fn start_renaming(store: Store) {
    act(store, |cabinet| cabinet.start_renaming());
    focus_later("[data-rename]".to_string());
}

fn open_item(store: Store, id: u32) {
    act(store, |cabinet| cabinet.open(id));
    focus_later("[data-sheet-close=\"preview\"]".to_string());
}

pub fn focus_file(id: u32) {
    focus_later(format!("[data-file=\"{id}\"]"));
}

pub fn weight_words(store: Store, item: &Item) -> String {
    if item.kind == Kind::Folder {
        let count = store.read().count_in(item.id);
        return count_of(count, "item", None);
    }
    size_words_of(item.size)
}

#[component]
fn RenameField(store: Store, id: u32, name: String) -> Element {
    let mut typed = use_signal(|| name);
    let problem = store.read().name_problem(id, &typed.read());
    let commit = move || {
        let is_renaming = store.peek().renaming == Some(id);
        if !is_renaming {
            return;
        }
        let name = typed.peek().clone();
        let has_problem = store.peek().name_problem(id, &name).is_some();
        if has_problem {
            return;
        }
        act(store, |cabinet| cabinet.rename(id, &name));
        focus_file(id);
    };
    let leave = move |_: FocusEvent| {
        commit();
        act(store, |cabinet| cabinet.renaming = None);
    };
    let press = move |event: KeyboardEvent| {
        hold_typing(&event);
        if event.is_composing() {
            return;
        }
        match event.key() {
            Key::Enter => commit(),
            Key::Escape => {
                act(store, |cabinet| cabinet.renaming = None);
                focus_file(id);
            }
            _ => {}
        }
    };
    rsx! {
        div { class: "pointer-events-auto relative z-10 flex min-w-0 flex-1 flex-col gap-1",
            Input {
                "data-rename": "true",
                aria_label: "New name",
                aria_invalid: "{problem.is_some()}",
                class: "h-7 px-2 text-[13px]",
                value: typed(),
                on_value_change: move |name: String| typed.set(name),
                onkeydown: press,
                onblur: leave,
            }
            if let Some(text) = problem {
                p { role: "alert", class: "text-destructive-ink text-xs", "{text}" }
            }
        }
    }
}

#[component]
fn ItemMenu(store: Store, item: Item, class: &'static str) -> Element {
    let id = item.id;
    let trigger = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let choose = move || act(store, |cabinet| cabinet.select(id, false));
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: cn(&[&trigger, MENU, class]), aria_label: "More for {item.name}",
                EllipsisIcon {}
            }
            DropdownMenuContent { align: Align::End, class: "w-48",
                DropdownMenuItem { onclick: move |_| open_item(store, id),
                    FolderOpenIcon {}
                    "Open"
                }
                DropdownMenuItem {
                    onclick: move |_| {
                        choose();
                        start_renaming(store);
                    },
                    PencilIcon {}
                    "Rename"
                }
                DropdownMenuItem {
                    onclick: move |_| {
                        choose();
                        act(store, |cabinet| cabinet.start_moving());
                    },
                    FoldersIcon {}
                    "Move to folder"
                }
                DropdownMenuItem { onclick: move |_| act(store, |cabinet| cabinet.toggle_star(id)),
                    StarIcon {}
                    {star_name_of(item.is_starred)}
                }
                DropdownMenuSeparator {}
                DropdownMenuItem {
                    variant: DropdownMenuItemVariant::Destructive,
                    onclick: move |_| {
                        choose();
                        delete_selected(store);
                    },
                    TrashIcon {}
                    "Delete"
                }
            }
        }
    }
}

#[component]
fn ItemName(store: Store, item: Item) -> Element {
    let is_renaming = store.read().renaming == Some(item.id);
    rsx! {
        if is_renaming {
            RenameField { store, id: item.id, name: item.name }
        } else {
            span { class: "flex min-w-0 flex-1 items-center gap-1.5 text-[13px] font-medium",
                span { class: "truncate", "{item.name}" }
                if item.is_starred {
                    StarIcon { class: "text-warning-foreground size-3 shrink-0 fill-current" }
                }
            }
        }
    }
}

#[component]
pub fn FileItem(store: Store, item: Item, look: Look, is_narrow: bool) -> Element {
    let id = item.id;
    let is_chosen = store.read().is_selected(id);
    let weight = weight_words(store, &item);
    let press = move |event: MouseEvent| {
        let modifiers = event.modifiers();
        let adds = modifiers.ctrl() || modifiers.meta() || modifiers.shift();
        if is_narrow && !adds {
            open_item(store, id);
            return;
        }
        act(store, |cabinet| cabinet.select(id, adds));
    };
    let press_key = move |event: KeyboardEvent| {
        let opens = event.key() == Key::Enter && !has_command(&event);
        if opens {
            event.prevent_default();
            open_item(store, id);
        }
    };
    let hit = rsx! {
        button {
            r#type: "button",
            "data-file": "{id}",
            class: HIT,
            aria_label: "{item.name}, {item.kind.name()}, {weight}",
            aria_pressed: "{is_chosen}",
            onclick: press,
            ondoubleclick: move |_| open_item(store, id),
            onkeydown: press_key,
        }
    };
    match look {
        Look::Grid => rsx! {
            li { class: TILE, "data-chosen": is_chosen.then_some("true"),
                {hit}
                div { class: "pointer-events-none",
                    Picture { item: item.clone(), class: "aspect-[4/3] w-full [&>svg]:size-8" }
                }
                div { class: "pointer-events-none flex min-w-0 items-start gap-1 ps-1",
                    div { class: "flex min-w-0 flex-1 flex-col",
                        ItemName { store, item: item.clone() }
                        span { class: "text-muted-foreground truncate text-xs tabular-nums", "{weight}" }
                    }
                    ItemMenu { store, item, class: "pointer-events-auto relative z-10" }
                }
            }
        },
        Look::List => rsx! {
            li { class: ROW, "data-chosen": is_chosen.then_some("true"),
                {hit}
                div { class: "pointer-events-none flex min-w-0 flex-1 items-center gap-3",
                    Picture { item: item.clone(), class: "size-9 shrink-0 [&>svg]:size-4.5" }
                    ItemName { store, item: item.clone() }
                    span { class: "text-muted-foreground w-24 shrink-0 text-xs @max-5xl:hidden", {item.kind.name()} }
                    span { class: "text-muted-foreground w-20 shrink-0 text-xs @max-5xl:hidden", {item.changed} }
                    span { class: "text-muted-foreground w-16 shrink-0 text-end text-xs tabular-nums", "{weight}" }
                }
                ItemMenu { store, item, class: "relative z-10" }
            }
        },
    }
}
