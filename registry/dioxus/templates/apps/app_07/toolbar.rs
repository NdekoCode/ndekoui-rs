use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ArrowUpDownIcon, ChevronRightIcon, FolderPlusIcon, FoldersIcon, MenuIcon, SearchIcon,
    TrashIcon, UploadIcon, XIcon,
};
use ndekoui_dioxus::position::Align;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

use super::data::HOME;
use super::dom::{focus_later, hold_typing};
use super::model::{Look, Order, Place};
use super::parts::delete_selected;
use super::store::{Store, act};

const CRUMB: &str = "hover:text-foreground aria-[current]:text-foreground focus-visible:ring-ring/40 text-muted-foreground min-w-0 cursor-pointer truncate rounded-md px-1.5 py-1 text-sm font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px]";

fn look_name_of(look: Look) -> &'static str {
    match look {
        Look::Grid => "grid",
        Look::List => "list",
    }
}

fn look_from(value: &str) -> Look {
    if value == "list" {
        return Look::List;
    }
    Look::Grid
}

fn order_name_of(order: Order) -> &'static str {
    match order {
        Order::Name => "name",
        Order::Kind => "kind",
        Order::Largest => "largest",
    }
}

fn order_from(value: &str) -> Order {
    match value {
        "kind" => Order::Kind,
        "largest" => Order::Largest,
        _ => Order::Name,
    }
}

fn open_nav(store: Store) {
    act(store, |cabinet| cabinet.is_nav_open = true);
    focus_later("[data-sheet-close=\"folders\"]".to_string());
}

pub fn add_folder(store: Store) {
    act(store, |cabinet| cabinet.add_folder());
    focus_later("[data-rename]".to_string());
}

#[component]
fn Trail(store: Store) -> Element {
    let cabinet = store.read();
    let is_searching = !cabinet.query.trim().is_empty();
    let is_starred = cabinet.place == Place::Starred;
    let trail = cabinet.trail();
    let last = trail.last().copied();
    rsx! {
        nav { aria_label: "Where you are", class: "min-w-0 flex-1",
            if is_searching || is_starred {
                p { class: "truncate px-1.5 text-sm font-medium", {cabinet.title()} }
            } else {
                ol { class: "flex min-w-0 items-center",
                    for folder in trail {
                        li { key: "{folder}", class: "flex min-w-0 items-center",
                            if folder != HOME {
                                ChevronRightIcon { class: "text-muted-foreground size-3.5 shrink-0" }
                            }
                            button {
                                r#type: "button",
                                class: CRUMB,
                                "aria-current": (Some(folder) == last).then_some("page"),
                                onclick: move |_| act(store, |cabinet| cabinet.go_to(Place::Folder(folder))),
                                {cabinet.name_of(folder)}
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SearchField(store: Store) -> Element {
    let query = store.read().query.clone();
    let press = move |event: KeyboardEvent| {
        hold_typing(&event);
        if event.key() == Key::Escape {
            act(store, |cabinet| cabinet.search(String::new()));
        }
    };
    rsx! {
        div { class: "relative w-full @6xl:w-56",
            SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" }
            Input {
                r#type: "search",
                "data-file-search": "true",
                aria_label: "Search all files",
                placeholder: "Search all files",
                class: "h-9 ps-8",
                value: query,
                on_value_change: move |query: String| act(store, |cabinet| cabinet.search(query)),
                onkeydown: press,
            }
        }
    }
}

#[component]
fn OrderMenu(store: Store) -> Element {
    let trigger = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let order = store.read().order;
    let change = move |value: String| {
        let order = order_from(&value);
        act(store, |cabinet| cabinet.order = order);
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger, aria_label: "Sort the files", ArrowUpDownIcon {} }
            DropdownMenuContent { align: Align::End, class: "w-44",
                DropdownMenuRadioGroup { value: order_name_of(order), on_value_change: change,
                    DropdownMenuRadioItem { value: "name", "By name" }
                    DropdownMenuRadioItem { value: "kind", "By kind" }
                    DropdownMenuRadioItem { value: "largest", "Largest first" }
                }
            }
        }
    }
}

#[component]
fn Selection(store: Store) -> Element {
    let count = store.read().selected.len();
    rsx! {
        span { class: "min-w-0 flex-1 truncate px-1.5 text-[13px] tabular-nums", "{count} selected" }
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Sm,
            onclick: move |_| act(store, |cabinet| cabinet.start_moving()),
            FoldersIcon {}
            "Move"
        }
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Sm,
            onclick: move |_| delete_selected(store),
            TrashIcon {}
            "Delete"
        }
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            aria_label: "Clear the selection",
            onclick: move |_| act(store, |cabinet| cabinet.clear_selection()),
            XIcon {}
        }
    }
}

#[component]
pub fn Toolbar(store: Store) -> Element {
    let cabinet = store.read();
    let count = count_of(cabinet.shown().len(), "item", None);
    let has_several = cabinet.selected.len() > 1;
    let segments = vec![Segment::new("grid", "Grid"), Segment::new("list", "List")];
    let change = move |value: String| {
        let look = look_from(&value);
        act(store, |cabinet| cabinet.look = look);
    };
    rsx! {
        header { class: "flex shrink-0 flex-col gap-2 px-3 pt-3 pb-2 @4xl:px-4",
            div { class: "flex flex-wrap items-center gap-2 @6xl:flex-nowrap",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    class: "@4xl:hidden",
                    aria_label: "Open the folders",
                    "data-sheet-open": "folders",
                    onclick: move |_| open_nav(store),
                    MenuIcon {}
                }
                Trail { store }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| add_folder(store),
                    FolderPlusIcon {}
                    "New folder"
                }
                Button { size: ButtonSize::Sm, onclick: move |_| act(store, |cabinet| cabinet.start_upload()),
                    UploadIcon {}
                    "Upload"
                }
                SearchField { store }
            }
            div { class: "flex h-9 items-center gap-1",
                if has_several {
                    Selection { store }
                } else {
                    span { class: "text-muted-foreground flex-1 px-1.5 text-[13px] tabular-nums", "{count}" }
                    OrderMenu { store }
                    Segments {
                        label: "Show files as",
                        value: look_name_of(cabinet.look),
                        segments,
                        on_value_change: change,
                    }
                }
            }
        }
    }
}
