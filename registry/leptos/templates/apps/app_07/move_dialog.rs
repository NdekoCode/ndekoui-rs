use leptos::prelude::*;
use ndekoui_leptos::icons::FolderIcon;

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

fn folder_choice(store: Store, id: u32, depth: usize) -> impl IntoView {
    let name = move || store.with(|cabinet| cabinet.name_of(id));
    let is_blocked = move || store.with(|cabinet| !cabinet.can_move_to(id));
    view! {
        <li>
            <button
                type="button"
                class=CHOICE
                style=indent_of(depth)
                disabled=is_blocked
                on:click=move |_| move_selected(store, id)
            >
                <FolderIcon class="text-primary-ink size-4 shrink-0" />
                <span class="truncate">{name}</span>
            </button>
        </li>
    }
}

#[component]
pub fn MoveDialog(store: Store) -> impl IntoView {
    let is_open = Memo::new(move |_| store.with(|cabinet| cabinet.is_moving));
    let folders = Memo::new(move |_| store.with(|cabinet| cabinet.folder_tree()));
    let title = move || {
        let count = store.with(|cabinet| cabinet.moving.len());
        let items = count_of(count, "item", None);
        format!("Move {items}")
    };
    let change = move |is_open: bool| act(store, |cabinet| cabinet.is_moving = is_open);
    view! {
        <Dialog open=is_open on_open_change=change>
            <DialogContent class="sm:max-w-sm">
                <div class="flex flex-col gap-4">
                    <DialogHeader>
                        <DialogTitle>{title}</DialogTitle>
                        <DialogDescription>"Choose the folder to move to."</DialogDescription>
                    </DialogHeader>
                    <ul class="-mx-2 flex max-h-72 flex-col gap-px overflow-y-auto p-1">
                        <For
                            each=move || folders.get()
                            key=|folder| *folder
                            children=move |(id, depth)| folder_choice(store, id, depth)
                        />
                    </ul>
                </div>
            </DialogContent>
        </Dialog>
    }
}
