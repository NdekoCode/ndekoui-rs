use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    ArrowUpDownIcon, ChevronRightIcon, FolderPlusIcon, FoldersIcon, MenuIcon, SearchIcon,
    TrashIcon, UploadIcon, XIcon,
};
use ndekoui_leptos::position::Align;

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

fn crumb(store: Store, folder: u32, is_last: bool) -> impl IntoView {
    let name = move || store.with(|cabinet| cabinet.name_of(folder));
    let is_inside = folder != HOME;
    let arrow = is_inside.then(|| {
        view! { <ChevronRightIcon class="text-muted-foreground size-3.5 shrink-0" /> }
    });
    view! {
        <li class="flex min-w-0 items-center">
            {arrow}
            <button
                type="button"
                class=CRUMB
                aria-current=is_last.then_some("page")
                on:click=move |_| act(store, |cabinet| cabinet.go_to(Place::Folder(folder)))
            >
                {name}
            </button>
        </li>
    }
}

#[component]
fn Trail(store: Store) -> impl IntoView {
    let has_trail = Memo::new(move |_| {
        store.with(|cabinet| {
            let is_searching = !cabinet.query.trim().is_empty();
            let is_starred = cabinet.place == Place::Starred;
            !is_searching && !is_starred
        })
    });
    let trail = Memo::new(move |_| {
        let trail = store.with(|cabinet| cabinet.trail());
        let last = trail.last().copied();
        let trail = trail.into_iter();
        trail
            .map(|folder| (folder, Some(folder) == last))
            .collect::<Vec<(u32, bool)>>()
    });
    let title = move || {
        view! {
            <p class="truncate px-1.5 text-sm font-medium">
                {move || store.with(|cabinet| cabinet.title())}
            </p>
        }
    };
    view! {
        <nav aria-label="Where you are" class="min-w-0 flex-1">
            <Show when=move || has_trail.get() fallback=title>
                <ol class="flex min-w-0 items-center">
                    <For
                        each=move || trail.get()
                        key=|part| *part
                        children=move |(folder, is_last)| crumb(store, folder, is_last)
                    />
                </ol>
            </Show>
        </nav>
    }
}

#[component]
fn SearchField(store: Store) -> impl IntoView {
    let query = Signal::derive(move || store.with(|cabinet| cabinet.query.clone()));
    let press = move |event: ev::KeyboardEvent| {
        hold_typing(&event);
        if event.key() == "Escape" {
            act(store, |cabinet| cabinet.search(String::new()));
        }
    };
    view! {
        <div class="relative w-full @6xl:w-56">
            <SearchIcon class="text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" />
            <Input
                attr:r#type="search"
                attr:data-file-search="true"
                attr:aria-label="Search all files"
                attr:placeholder="Search all files"
                class="h-9 ps-8"
                value=query
                on_value_change=move |query: String| {
                    act(store, |cabinet| cabinet.search(query));
                }
                on:keydown=press
            />
        </div>
    }
}

#[component]
fn OrderMenu(store: Store) -> impl IntoView {
    let trigger = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let order = Signal::derive(move || {
        let order = store.with(|cabinet| cabinet.order);
        order_name_of(order).to_string()
    });
    let change = move |value: String| {
        let order = order_from(&value);
        act(store, |cabinet| cabinet.order = order);
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger attr:aria-label="Sort the files">
                <ArrowUpDownIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="w-44">
                <DropdownMenuRadioGroup value=order on_value_change=change>
                    <DropdownMenuRadioItem value="name">"By name"</DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="kind">"By kind"</DropdownMenuRadioItem>
                    <DropdownMenuRadioItem value="largest">"Largest first"</DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
fn Selection(store: Store) -> impl IntoView {
    let count = move || {
        let count = store.with(|cabinet| cabinet.selected.len());
        format!("{count} selected")
    };
    view! {
        <span class="min-w-0 flex-1 truncate px-1.5 text-[13px] tabular-nums">{count}</span>
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::Sm
            on_click=move |_: ev::MouseEvent| act(store, |cabinet| cabinet.start_moving())
        >
            <FoldersIcon />
            "Move"
        </Button>
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::Sm
            on_click=move |_: ev::MouseEvent| delete_selected(store)
        >
            <TrashIcon />
            "Delete"
        </Button>
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            attr:aria-label="Clear the selection"
            on_click=move |_: ev::MouseEvent| act(store, |cabinet| cabinet.clear_selection())
        >
            <XIcon />
        </Button>
    }
}

#[component]
fn LookBar(store: Store) -> impl IntoView {
    let count = move || {
        let count = store.with(|cabinet| cabinet.shown().len());
        count_of(count, "item", None)
    };
    let value = Signal::derive(move || {
        let look = store.with(|cabinet| cabinet.look);
        look_name_of(look).to_string()
    });
    let segments = vec![Segment::new("grid", "Grid"), Segment::new("list", "List")];
    let change = move |value: String| {
        let look = look_from(&value);
        act(store, |cabinet| cabinet.look = look);
    };
    view! {
        <span class="text-muted-foreground flex-1 px-1.5 text-[13px] tabular-nums">{count}</span>
        <OrderMenu store=store />
        <Segments label="Show files as" value=value segments=segments on_value_change=change />
    }
}

#[component]
pub fn Toolbar(store: Store) -> impl IntoView {
    let has_several = Memo::new(move |_| store.with(|cabinet| cabinet.selected.len() > 1));
    let look_bar = move || view! { <LookBar store=store /> };
    view! {
        <header class="flex shrink-0 flex-col gap-2 px-3 pt-3 pb-2 @4xl:px-4">
            <div class="flex flex-wrap items-center gap-2 @6xl:flex-nowrap">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    class="@4xl:hidden"
                    attr:aria-label="Open the folders"
                    attr:data-sheet-open="folders"
                    on_click=move |_: ev::MouseEvent| open_nav(store)
                >
                    <MenuIcon />
                </Button>
                <Trail store=store />
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=move |_: ev::MouseEvent| add_folder(store)
                >
                    <FolderPlusIcon />
                    "New folder"
                </Button>
                <Button
                    size=ButtonSize::Sm
                    on_click=move |_: ev::MouseEvent| {
                        act(store, |cabinet| cabinet.start_upload());
                    }
                >
                    <UploadIcon />
                    "Upload"
                </Button>
                <SearchField store=store />
            </div>
            <div class="flex h-9 items-center gap-1">
                <Show when=move || has_several.get() fallback=look_bar>
                    <Selection store=store />
                </Show>
            </div>
        </header>
    }
}
