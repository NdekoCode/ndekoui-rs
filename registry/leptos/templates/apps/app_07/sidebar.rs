use leptos::prelude::*;
use ndekoui_leptos::icons::{FolderIcon, HouseIcon, IconProps, StarIcon};

use super::data::{HOME, STORAGE_KB};
use super::dom::focus_later;
use super::model::{KINDS, Kind, Place, size_words_of};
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
fn PlaceLink(
    store: Store,
    place: Place,
    #[prop(into)] name: Signal<String>,
    depth: usize,
    children: Children,
) -> impl IntoView {
    let current = move || {
        let is_here = store.with(|cabinet| cabinet.place == place);
        is_here.then_some("page")
    };
    view! {
        <li>
            <button
                type="button"
                class=LINK
                style=indent_of(depth)
                aria-current=current
                on:click=move |_| show_place(store, place)
            >
                {children()}
                <span class="truncate">{move || name.get()}</span>
            </button>
        </li>
    }
}

fn storage_part(store: Store, kind: Kind) -> impl IntoView {
    let style = move || {
        let share = store.with(|cabinet| cabinet.share_of(kind));
        let color = kind.color();
        format!("width:{share:.2}%;background-color:{color}")
    };
    view! { <span class="h-full" style=style></span> }
}

fn storage_row(store: Store, kind: Kind) -> impl IntoView {
    let icon = icon_of(kind);
    let color = kind.color();
    let used = move || size_words_of(store.with(|cabinet| cabinet.used_by(kind)));
    view! {
        <li
            class="flex items-center gap-2 text-xs [&>svg]:size-3.5 [&>svg]:text-[var(--kind)]"
            style=format!("--kind:{color}")
        >
            {icon(IconProps::builder().build())}
            <span class="flex-1">{kind.plural()}</span>
            <span class="text-muted-foreground tabular-nums">{used}</span>
        </li>
    }
}

#[component]
fn Storage(store: Store) -> impl IntoView {
    let summary = move || {
        let used = size_words_of(store.with(|cabinet| cabinet.used()));
        let total = size_words_of(STORAGE_KB);
        format!("{used} of {total} used")
    };
    let parts = KINDS.into_iter().map(|kind| storage_part(store, kind));
    let parts = parts.collect_view();
    let rows = KINDS.into_iter().map(|kind| storage_row(store, kind));
    let rows = rows.collect_view();
    view! {
        <section class="bg-card hairline-ring ring-border flex shrink-0 flex-col gap-2.5 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <div class="flex flex-col">
                <h2 class="text-[13px] font-medium">"Storage"</h2>
                <p class="text-muted-foreground text-xs tabular-nums">{summary}</p>
            </div>
            <div
                aria-hidden="true"
                class="bg-foreground/[0.06] flex h-2 gap-px overflow-hidden rounded-full"
            >
                {parts}
            </div>
            <ul class="flex flex-col gap-1">{rows}</ul>
        </section>
    }
}

#[component]
pub fn Sidebar(store: Store) -> impl IntoView {
    let folders = Memo::new(move |_| {
        let folders = store.with(|cabinet| cabinet.folder_tree()).into_iter();
        folders.skip(1).collect::<Vec<(u32, usize)>>()
    });
    let folder_link = move |(id, depth): (u32, usize)| {
        let own_depth = depth - 1;
        let name = Memo::new(move |_| store.with(|cabinet| cabinet.name_of(id)));
        view! {
            <PlaceLink store=store place=Place::Folder(id) name=name depth=own_depth>
                <FolderIcon />
            </PlaceLink>
        }
    };
    view! {
        <div class="flex min-h-0 w-full flex-1 flex-col gap-4">
            <nav aria-label="Folders" class="min-h-0 flex-1 overflow-y-auto p-1">
                <ul class="flex flex-col gap-px">
                    <PlaceLink store=store place=Place::Folder(HOME) name="My files" depth=0>
                        <HouseIcon />
                    </PlaceLink>
                    <PlaceLink store=store place=Place::Starred name="Starred" depth=0>
                        <StarIcon />
                    </PlaceLink>
                </ul>
                <h2 class="text-muted-foreground px-2 pt-4 pb-1 text-xs font-medium">
                    "Folders"
                </h2>
                <ul class="flex flex-col gap-px">
                    <For
                        each=move || folders.get()
                        key=|folder| *folder
                        children=folder_link
                    />
                </ul>
            </nav>
            <Storage store=store />
        </div>
    }
}
