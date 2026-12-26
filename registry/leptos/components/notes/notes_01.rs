use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowLeftIcon, SearchIcon, StickyNoteIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;

use super::parts::library::{CARD, ENTER, NOTES, Note, has_text, note_of, stepped};
use super::parts::marked_text::MarkedText;

const SHELL: &str =
    "w-full max-w-3xl overflow-hidden sm:grid sm:h-[26rem] sm:grid-cols-[17rem_1fr]";

const ROW: &str = "flex w-full cursor-pointer flex-col gap-0.5 rounded-md px-2.5 py-2 text-left outline-none transition-colors duration-150 hover:bg-foreground/[0.04] focus-visible:ring-[3px] focus-visible:ring-ring/25 data-selected:bg-foreground/[0.06]";

const LIST_PANE: &str = "flex min-h-0 flex-col gap-2 p-2 sm:bg-foreground/[0.02] data-covered:hidden sm:data-covered:flex";

const READ_PANE: &str =
    "flex min-h-0 flex-col overflow-y-auto p-5 data-closed:hidden sm:data-closed:flex";

fn found_notes(query: &str) -> Vec<&'static Note> {
    NOTES.iter().filter(|note| has_text(note, query)).collect()
}

fn shown_note(found: &[&'static Note], selected: &str) -> Option<&'static Note> {
    let kept = found.iter().find(|note| note.id == selected);
    kept.or(found.first()).copied()
}

fn stepped_id(found: &[&'static Note], selected: &str, is_down: bool) -> Option<&'static str> {
    let shown = shown_note(found, selected)?;
    let index = found.iter().position(|note| note.id == shown.id)?;
    let next = stepped(index, found.len(), is_down);
    found.get(next).map(|note| note.id)
}

fn result_text_of(query: &str, count: usize) -> String {
    if query.trim().is_empty() {
        return String::new();
    }
    let counted = count_of(count, "note", None);
    format!("{counted} found")
}

#[component]
fn NoteRow(
    note: &'static Note,
    query: RwSignal<String>,
    shown_id: Signal<Option<&'static str>>,
    on_open: Callback<()>,
) -> impl IntoView {
    let is_selected = move || shown_id.get() == Some(note.id);
    view! {
        <button
            type="button"
            class=ROW
            data-selected=move || is_selected().then_some("true")
            aria-current=move || is_selected().then_some("true")
            on:click=move |_| on_open.run(())
        >
            <span class="w-full truncate text-[13px] font-medium">
                <MarkedText text=note.title query=query />
            </span>
            <span class="text-muted-foreground line-clamp-2 text-xs">
                <MarkedText text=note.body query=query />
            </span>
            <span class="text-muted-foreground mt-0.5 text-[11px] tabular-nums">{note.edited}</span>
        </button>
    }
}

fn tag_view(tag: &'static str) -> impl IntoView {
    view! { <Badge variant=BadgeVariant::Secondary>{tag}</Badge> }
}

#[component]
fn NotePage(note: &'static Note, query: RwSignal<String>) -> impl IntoView {
    let tags = note.tags.iter().copied().map(tag_view).collect_view();
    view! {
        <article class=cn(&[ENTER, "flex flex-col gap-3"])>
            <p class="text-muted-foreground text-xs">"Edited " {note.edited}</p>
            <h3 class="text-lg font-semibold text-balance">
                <MarkedText text=note.title query=query />
            </h3>
            <div class="flex flex-wrap gap-1.5">{tags}</div>
            <p class="text-sm leading-6 whitespace-pre-line">
                <MarkedText text=note.body query=query />
            </p>
        </article>
    }
}

fn page_view(note: Option<&'static Note>, query: RwSignal<String>) -> AnyView {
    let Some(note) = note else {
        return view! {
            <div class="text-muted-foreground m-auto flex flex-col items-center gap-2 text-[13px]">
                <StickyNoteIcon class="size-5" />
                "Nothing to preview"
            </div>
        }
        .into_any();
    };
    view! { <NotePage note=note query=query /> }.into_any()
}

#[component]
pub fn Notes01() -> impl IntoView {
    let query = RwSignal::new(String::new());
    let selected = RwSignal::new(NOTES[0].id);
    let is_reading = RwSignal::new(false);
    let found = Memo::new(move |_| query.with(|query| found_notes(query)));
    let shown_id = Memo::new(move |_| {
        let shown = found.with(|found| shown_note(found, selected.get()));
        shown.map(|note| note.id)
    });
    let result_text = Signal::derive(move || {
        let count = found.with(Vec::len);
        query.with(|query| result_text_of(query, count))
    });
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Escape" {
            query.set(String::new());
            return;
        }
        if key == "Enter" {
            is_reading.set(true);
            return;
        }
        let is_down = key == "ArrowDown";
        let is_arrow = is_down || key == "ArrowUp";
        if !is_arrow {
            return;
        }
        event.prevent_default();
        let current = selected.get_untracked();
        let next = found.with_untracked(|found| stepped_id(found, current, is_down));
        if let Some(next) = next {
            selected.set(next);
        }
    };
    let row = move |note: &'static Note| {
        let open = Callback::new(move |_: ()| {
            selected.set(note.id);
            is_reading.set(true);
        });
        view! {
            <li>
                <NoteRow note=note query=query shown_id=shown_id.into() on_open=open />
            </li>
        }
    };
    view! {
        <section aria-label="Notes" class=cn(&[CARD, SHELL])>
            <div class=LIST_PANE data-covered=move || is_reading.get().then_some("true")>
                <div class="relative">
                    <SearchIcon class="text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-3.5 -translate-y-1/2" />
                    <Input
                        class="pl-8"
                        attr:r#type="search"
                        attr:placeholder="Search notes"
                        attr:aria-label="Search notes"
                        value=query
                        on_value_change=move |text: String| query.set(text)
                        on:keydown=press_key
                    />
                </div>
                <LiveRegion message=result_text />
                <Show when=move || found.with(Vec::is_empty)>
                    <div class="flex flex-1 flex-col items-center justify-center gap-3 px-4 py-10 text-center">
                        <p class="text-muted-foreground text-[13px] text-pretty">
                            "No note mentions this. Try a shorter word."
                        </p>
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            on_click=move |_: ev::MouseEvent| query.set(String::new())
                        >
                            "Clear the search"
                        </Button>
                    </div>
                </Show>
                <ul class="flex min-h-0 flex-col gap-0.5 overflow-y-auto">
                    <For each=move || found.get() key=|note| note.id children=row />
                </ul>
            </div>
            <div class=READ_PANE data-closed=move || (!is_reading.get()).then_some("true")>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    class="mb-3 -ml-2 w-fit sm:hidden"
                    on_click=move |_: ev::MouseEvent| is_reading.set(false)
                >
                    <ArrowLeftIcon />
                    "All notes"
                </Button>
                {move || page_view(shown_id.get().and_then(note_of), query)}
            </div>
        </section>
    }
}
