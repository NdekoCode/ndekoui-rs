use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ListChecksIcon, MenuIcon, PenIcon, PinIcon, SearchIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::dom::{Caret, focus_later, hold_typing};
use super::model::{Doomed, View, progress_of, snippet_of, title_of};
use super::store::{Store, act};

const ROW: &str = "flex w-full min-w-0 cursor-pointer flex-col gap-0.5 rounded-lg px-3 py-2.5 text-start outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25";

fn row_tone_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-primary/10";
    }
    "hover:bg-foreground/[0.04]"
}

fn empty_words_of(view: &View, is_searching: bool) -> (&'static str, &'static str) {
    if is_searching {
        return ("No note matches", "Try another word, or clear the search.");
    }
    match view {
        View::Trash => (
            "The trash is empty",
            "Deleted notes wait here until you clear them.",
        ),
        View::Tag(_) => ("No note has this tag", "Add it from the top of a note."),
        View::Folder(_) => (
            "This folder is empty",
            "Write the first note, or move one here.",
        ),
        View::All => ("No notes yet", "Write the first one."),
    }
}

fn read_note(store: Store, id: u32) {
    act(store, |notebook| notebook.read(id));
    focus_later("[aria-label=\"Back to the list\"]".to_string(), Caret::Kept);
}

pub fn write_note(store: Store) {
    act(store, |notebook| notebook.create());
    focus_later("[data-note-title]".to_string(), Caret::Kept);
}

#[component]
fn NoteRow(store: Store, id: u32) -> impl IntoView {
    let note = Memo::new(move |_| store.with(|notebook| notebook.note(id).cloned()));
    let is_open = Memo::new(move |_| store.with(|notebook| notebook.open == Some(id)));
    let title = move || note.with(|note| note.as_ref().map(title_of));
    let edited = move || note.with(|note| note.as_ref().map(|note| note.edited.clone()));
    let is_pinned = move || note.with(|note| note.as_ref().is_some_and(|note| note.is_pinned));
    let snippet = move || {
        let query = store.with(|notebook| notebook.query.clone());
        note.with(|note| note.as_ref().map(|note| snippet_of(note, &query)))
    };
    let progress = move || {
        let (done, all) = note.with(|note| note.as_ref().and_then(progress_of))?;
        Some(view! {
            <span class="inline-flex items-center gap-1">
                <ListChecksIcon class="size-3" />
                {format!("{done} of {all} done")}
            </span>
        })
    };
    view! {
        <li>
            <button
                type="button"
                aria-current=move || is_open.get().then_some("true")
                class=move || cn(&[ROW, row_tone_of(is_open.get())])
                on:click=move |_| read_note(store, id)
            >
                <span class="flex min-w-0 items-center gap-1.5">
                    <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{title}</span>
                    <Show when=is_pinned>
                        <PinIcon class="text-primary-ink size-3.5 shrink-0" />
                        <span class="sr-only">"Pinned"</span>
                    </Show>
                </span>
                <span class="text-muted-foreground line-clamp-2 text-xs">{snippet}</span>
                <span class="text-muted-foreground flex items-center gap-2 pt-0.5 text-xs tabular-nums">
                    <span>{edited}</span>
                    {progress}
                </span>
            </button>
        </li>
    }
}

#[component]
fn EmptyList(store: Store, #[prop(into)] is_searching: Signal<bool>) -> impl IntoView {
    let words = Memo::new(move |_| {
        store.with(|notebook| empty_words_of(&notebook.view, is_searching.get()))
    });
    let can_write = move || store.with(|notebook| notebook.view != View::Trash);
    let write_button = move || {
        view! {
            <Show when=can_write>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    class="mt-3"
                    on_click=move |_: ev::MouseEvent| write_note(store)
                >
                    "Write a note"
                </Button>
            </Show>
        }
    };
    view! {
        <div class="flex flex-col items-center gap-1 px-6 py-16 text-center">
            <p class="text-sm font-medium">{move || words.get().0}</p>
            <p class="text-muted-foreground text-[13px] text-balance">{move || words.get().1}</p>
            <Show when=move || is_searching.get() fallback=write_button>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    class="mt-3"
                    on_click=move |_: ev::MouseEvent| {
                        act(store, |notebook| notebook.query = String::new());
                    }
                >
                    "Clear search"
                </Button>
            </Show>
        </div>
    }
}

#[component]
pub fn NoteList(store: Store, #[prop(into)] on_open_nav: Callback<()>) -> impl IntoView {
    let listed = Memo::new(move |_| store.with(|notebook| notebook.listed()));
    let query = Signal::derive(move || store.with(|notebook| notebook.query.clone()));
    let is_searching = Signal::derive(move || query.with(|query| !query.trim().is_empty()));
    let is_trash = Memo::new(move |_| store.with(|notebook| notebook.view == View::Trash));
    let is_trash_empty =
        Signal::derive(move || store.with(|notebook| notebook.count_in(&View::Trash) == 0));
    let view_name = move || store.with(|notebook| notebook.view_name());
    let count = move || count_of(listed.with(Vec::len), "note", None);
    let press = move |event: ev::KeyboardEvent| {
        hold_typing(&event);
        if event.key() == "Escape" {
            act(store, |notebook| notebook.query = String::new());
        }
    };
    let new_button = move || {
        view! {
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                attr:aria-label="New note"
                on_click=move |_: ev::MouseEvent| write_note(store)
            >
                <PenIcon />
            </Button>
        }
    };
    view! {
        <div class="flex min-h-0 w-full flex-1 flex-col">
            <header class="flex shrink-0 flex-col gap-2 p-3 pb-2">
                <div class="flex h-9 items-center gap-1.5">
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Icon
                        class="@4xl:hidden"
                        attr:aria-label="Open folders and tags"
                        attr:data-sheet-open="folders"
                        on_click=move |_: ev::MouseEvent| on_open_nav.run(())
                    >
                        <MenuIcon />
                    </Button>
                    <div class="min-w-0 flex-1 ps-1">
                        <h1 class="truncate text-sm font-semibold">{view_name}</h1>
                        <p class="text-muted-foreground text-xs tabular-nums">{count}</p>
                    </div>
                    <Show when=move || is_trash.get() fallback=new_button>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            disabled=is_trash_empty
                            on_click=move |_: ev::MouseEvent| {
                                act(store, |notebook| notebook.doomed = Some(Doomed::Trash));
                            }
                        >
                            "Empty trash"
                        </Button>
                    </Show>
                </div>
                <div role="search" class="relative">
                    <SearchIcon class="text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" />
                    <Input
                        attr:r#type="search"
                        attr:data-note-search="true"
                        attr:aria-label="Search in these notes"
                        attr:placeholder="Search in these notes"
                        class="ps-8"
                        value=query
                        on_value_change=move |text: String| {
                            act(store, |notebook| notebook.query = text);
                        }
                        on:keydown=press
                    />
                </div>
            </header>
            <Show when=move || listed.with(Vec::is_empty)>
                <EmptyList store=store is_searching=is_searching />
            </Show>
            <ul class="flex min-h-0 flex-1 flex-col gap-px overflow-y-auto px-2 pb-3">
                <For
                    each=move || listed.get()
                    key=|id| *id
                    children=move |id| view! { <NoteRow store=store id=id /> }
                />
            </ul>
        </div>
    }
}
