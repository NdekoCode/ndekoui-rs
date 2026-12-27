use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{FoldersIcon, PencilIcon, StarIcon, TrashIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::file_item::start_renaming;
use super::model::{Item, Kind, size_words_of};
use super::parts::{delete_selected, picture};
use super::store::{Store, act};

fn fact(label: &'static str, value: String) -> impl IntoView {
    view! {
        <div class="flex items-baseline justify-between gap-3 py-1.5 text-[13px]">
            <dt class="text-muted-foreground">{label}</dt>
            <dd class="min-w-0 truncate tabular-nums">{value}</dd>
        </div>
    }
}

#[component]
fn Actions(store: Store, id: u32) -> impl IntoView {
    let is_starred = move || {
        let is_starred = store.with(|cabinet| cabinet.item(id).is_some_and(|item| item.is_starred));
        is_starred.to_string()
    };
    view! {
        <div class="flex items-center gap-1">
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                class="flex-1"
                on_click=move |_: ev::MouseEvent| {
                    act(store, |cabinet| cabinet.is_preview_open = false);
                    start_renaming(store);
                }
            >
                <PencilIcon />
                "Rename"
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class="aria-pressed:text-warning-foreground aria-pressed:[&>svg]:fill-current"
                attr:aria-label="Star"
                attr:aria-pressed=is_starred
                on_click=move |_: ev::MouseEvent| act(store, |cabinet| cabinet.toggle_star(id))
            >
                <StarIcon />
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Move to folder"
                on_click=move |_: ev::MouseEvent| act(store, |cabinet| cabinet.start_moving())
            >
                <FoldersIcon />
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Delete"
                on_click=move |_: ev::MouseEvent| delete_selected(store)
            >
                <TrashIcon />
            </Button>
        </div>
    }
}

fn facts_of(store: Store, item: &Item) -> impl IntoView + use<> {
    let (weight, inside, parent) = store.with(|cabinet| {
        let weight = size_words_of(cabinet.weight_of(item));
        let inside = count_of(cabinet.count_in(item.id), "item", None);
        (weight, inside, cabinet.name_of(item.parent))
    });
    let is_folder = item.kind == Kind::Folder;
    let changed = item.changed.to_string();
    view! {
        <dl class="divide-border/60 flex flex-col divide-y">
            {fact("Size", weight)}
            {is_folder.then(|| fact("Holds", inside))}
            {fact("Changed", changed)}
            {fact("Kept in", parent)}
        </dl>
    }
}

fn one_item(store: Store, id: u32) -> Option<impl IntoView> {
    let item = Memo::new(move |_| store.with(|cabinet| cabinet.item(id).cloned()));
    let kind = item.with_untracked(|item| item.as_ref().map(|item| item.kind))?;
    let name = move || item.with(|item| item.as_ref().map(|item| item.name.clone()));
    let excerpt = item.with_untracked(|item| item.as_ref().map(|item| item.excerpt));
    let excerpt = excerpt.filter(|excerpt| !excerpt.is_empty());
    let excerpt = excerpt.map(|excerpt| {
        view! {
            <p class="bg-foreground/[0.04] rounded-lg p-3 text-[13px] leading-5 text-pretty">
                {excerpt}
            </p>
        }
    });
    let facts = move || item.with(|item| item.as_ref().map(|item| facts_of(store, item)));
    Some(view! {
        {picture(id, kind, "aspect-[4/3] w-full shrink-0 rounded-xl [&>svg]:size-12")}
        <div class="flex flex-col gap-0.5">
            <h2 class="text-[15px] font-semibold text-balance break-words">{name}</h2>
            <p class="text-muted-foreground text-xs">{kind.name()}</p>
        </div>
        <Actions store=store id=id />
        {excerpt}
        {facts}
    })
}

fn several_items(store: Store, chosen: &[u32]) -> impl IntoView + use<> {
    let count = count_of(chosen.len(), "item", None);
    let weight: u32 = store.with(|cabinet| {
        let items = chosen.iter().filter_map(|id| cabinet.item(*id));
        items.map(|item| cabinet.weight_of(item)).sum()
    });
    view! {
        <h2 class="text-[15px] font-semibold">{count}</h2>
        <p class="text-muted-foreground text-[13px] tabular-nums">
            {format!("{} together", size_words_of(weight))}
        </p>
    }
}

fn nothing() -> impl IntoView {
    view! {
        <h2 class="text-[15px] font-semibold">"Nothing selected"</h2>
        <p class="text-muted-foreground text-[13px] text-balance">
            "Choose a file to see what it holds. Press Enter to open a folder."
        </p>
    }
}

#[component]
pub fn Preview(store: Store) -> impl IntoView {
    let chosen = Memo::new(move |_| store.with(|cabinet| cabinet.selected.clone()));
    let body = move || {
        let chosen = chosen.get();
        match chosen[..] {
            [] => nothing().into_any(),
            [id] => one_item(store, id).into_any(),
            _ => several_items(store, &chosen).into_any(),
        }
    };
    view! {
        <div class="flex min-h-0 w-full flex-1 flex-col gap-4 overflow-y-auto p-1">{body}</div>
    }
}
