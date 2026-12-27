use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    EllipsisIcon, FolderOpenIcon, FoldersIcon, PencilIcon, StarIcon, TrashIcon,
};
use ndekoui_leptos::position::Align;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;

use super::dom::{focus_later, has_command, hold_typing};
use super::model::{Item, Kind, Look, size_words_of};
use super::parts::{delete_selected, picture};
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
        let count = store.with(|cabinet| cabinet.count_in(item.id));
        return count_of(count, "item", None);
    }
    size_words_of(item.size)
}

#[component]
fn RenameField(store: Store, id: u32, name: String) -> impl IntoView {
    let typed = RwSignal::new(name);
    let problem = Memo::new(move |_| {
        let name = typed.get();
        store.with(|cabinet| cabinet.name_problem(id, &name))
    });
    let commit = move || {
        let is_renaming = store.with_untracked(|cabinet| cabinet.renaming == Some(id));
        if !is_renaming {
            return;
        }
        let has_problem = problem.get_untracked().is_some();
        if has_problem {
            return;
        }
        let name = typed.get_untracked();
        act(store, |cabinet| cabinet.rename(id, &name));
        focus_file(id);
    };
    let leave = move |_: ev::FocusEvent| {
        let is_renaming = store.with_untracked(|cabinet| cabinet.renaming == Some(id));
        if is_renaming {
            commit();
            act(store, |cabinet| cabinet.renaming = None);
        }
    };
    let press = move |event: ev::KeyboardEvent| {
        hold_typing(&event);
        if event.is_composing() {
            return;
        }
        match event.key().as_str() {
            "Enter" => commit(),
            "Escape" => {
                act(store, |cabinet| cabinet.renaming = None);
                focus_file(id);
            }
            _ => {}
        }
    };
    let alert = move || {
        let text = problem.get()?;
        Some(view! {
            <p role="alert" class="text-destructive-ink text-xs">
                {text}
            </p>
        })
    };
    view! {
        <div class="pointer-events-auto relative z-10 flex min-w-0 flex-1 flex-col gap-1">
            <Input
                attr:data-rename="true"
                attr:aria-label="New name"
                attr:aria-invalid=move || problem.get().is_some().to_string()
                class="h-7 px-2 text-[13px]"
                value=typed
                on_value_change=move |name: String| typed.set(name)
                on:keydown=press
                on:blur=leave
            />
            {alert}
        </div>
    }
}

#[component]
fn ItemMenu(store: Store, id: u32, item: Memo<Option<Item>>, class: &'static str) -> impl IntoView {
    let trigger = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let choose = move || act(store, |cabinet| cabinet.select(id, false));
    let label = move || {
        let name = item.with(|item| item.as_ref().map(|item| item.name.clone()));
        name.map(|name| format!("More for {name}"))
    };
    let star_name = move || {
        let is_starred = item.with(|item| item.as_ref().is_some_and(|item| item.is_starred));
        star_name_of(is_starred)
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=cn(&[&trigger, MENU, class]) attr:aria-label=label>
                <EllipsisIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="w-48">
                <DropdownMenuItem on_click=move |_: ev::MouseEvent| {
                    open_item(store, id);
                }>
                    <FolderOpenIcon />
                    "Open"
                </DropdownMenuItem>
                <DropdownMenuItem on_click=move |_: ev::MouseEvent| {
                    choose();
                    start_renaming(store);
                }>
                    <PencilIcon />
                    "Rename"
                </DropdownMenuItem>
                <DropdownMenuItem on_click=move |_: ev::MouseEvent| {
                    choose();
                    act(store, |cabinet| cabinet.start_moving());
                }>
                    <FoldersIcon />
                    "Move to folder"
                </DropdownMenuItem>
                <DropdownMenuItem on_click=move |_: ev::MouseEvent| {
                    act(store, |cabinet| cabinet.toggle_star(id));
                }>
                    <StarIcon />
                    {star_name}
                </DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem
                    variant=DropdownMenuItemVariant::Destructive
                    on_click=move |_: ev::MouseEvent| {
                        choose();
                        delete_selected(store);
                    }
                >
                    <TrashIcon />
                    "Delete"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

fn item_name(item: Item) -> impl IntoView {
    let star = item.is_starred.then(|| {
        view! { <StarIcon class="text-warning-foreground size-3 shrink-0 fill-current" /> }
    });
    view! {
        <span class="flex min-w-0 flex-1 items-center gap-1.5 text-[13px] font-medium">
            <span class="truncate">{item.name}</span>
            {star}
        </span>
    }
}

#[component]
fn ItemName(store: Store, id: u32, item: Memo<Option<Item>>) -> impl IntoView {
    let is_renaming = Memo::new(move |_| store.with(|cabinet| cabinet.renaming == Some(id)));
    move || {
        if !is_renaming.get() {
            return item.get().map(item_name).into_any();
        }
        let name = item.with_untracked(|item| item.as_ref().map(|item| item.name.clone()));
        let name = name.unwrap_or_default();
        view! { <RenameField store=store id=id name=name /> }.into_any()
    }
}

#[component]
pub fn FileItem(
    store: Store,
    id: u32,
    look: Look,
    #[prop(into)] is_narrow: Signal<bool>,
) -> impl IntoView {
    let item = Memo::new(move |_| store.with(|cabinet| cabinet.item(id).cloned()));
    let is_chosen = Memo::new(move |_| store.with(|cabinet| cabinet.is_selected(id)));
    let chosen_mark = move || is_chosen.get().then_some("true");
    let weight = Memo::new(move |_| {
        let weight = item.with(|item| item.as_ref().map(|item| weight_words(store, item)));
        weight.unwrap_or_default()
    });
    let label = move || {
        item.with(|item| {
            let item = item.as_ref()?;
            let name = &item.name;
            let kind = item.kind.name();
            Some(format!("{name}, {kind}, {}", weight.get()))
        })
    };
    let press = move |event: ev::MouseEvent| {
        let adds = event.ctrl_key() || event.meta_key() || event.shift_key();
        if is_narrow.get_untracked() && !adds {
            open_item(store, id);
            return;
        }
        act(store, |cabinet| cabinet.select(id, adds));
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let opens = event.key() == "Enter" && !has_command(&event);
        if opens {
            event.prevent_default();
            open_item(store, id);
        }
    };
    let kind = item.with_untracked(|item| item.as_ref().map(|item| item.kind));
    let changed = move || item.with(|item| item.as_ref().map(|item| item.changed));
    let hit = view! {
        <button
            type="button"
            data-file=id.to_string()
            class=HIT
            aria-label=label
            aria-pressed=move || is_chosen.get().to_string()
            on:click=press
            on:dblclick=move |_| open_item(store, id)
            on:keydown=press_key
        ></button>
    };
    match look {
        Look::Grid => {
            let face = kind.map(|kind| picture(id, kind, "aspect-[4/3] w-full [&>svg]:size-8"));
            view! {
                <li class=TILE data-chosen=chosen_mark>
                    {hit}
                    <div class="pointer-events-none">{face}</div>
                    <div class="pointer-events-none flex min-w-0 items-start gap-1 ps-1">
                        <div class="flex min-w-0 flex-1 flex-col">
                            <ItemName store=store id=id item=item />
                            <span class="text-muted-foreground truncate text-xs tabular-nums">
                                {move || weight.get()}
                            </span>
                        </div>
                        <ItemMenu store=store id=id item=item class="pointer-events-auto relative z-10" />
                    </div>
                </li>
            }
            .into_any()
        }
        Look::List => {
            let face = kind.map(|kind| picture(id, kind, "size-9 shrink-0 [&>svg]:size-4.5"));
            view! {
                <li class=ROW data-chosen=chosen_mark>
                    {hit}
                    <div class="pointer-events-none flex min-w-0 flex-1 items-center gap-3">
                        {face}
                        <ItemName store=store id=id item=item />
                        <span class="text-muted-foreground w-24 shrink-0 text-xs @max-5xl:hidden">
                            {kind.map(Kind::name)}
                        </span>
                        <span class="text-muted-foreground w-20 shrink-0 text-xs @max-5xl:hidden">
                            {changed}
                        </span>
                        <span class="text-muted-foreground w-16 shrink-0 text-end text-xs tabular-nums">
                            {move || weight.get()}
                        </span>
                    </div>
                    <ItemMenu store=store id=id item=item class="relative z-10" />
                </li>
            }
            .into_any()
        }
    }
}
