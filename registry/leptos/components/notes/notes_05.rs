use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{TagIcon, XIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuTrigger,
};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::library::{CARD, ENTER, NOTES, Note};

const TAGS: [&str; 4] = ["Planning", "Research", "Farm", "Home"];

const TAG_BUTTON: &str = "hairline-ring ring-border bg-card focus-visible:ring-ring/40 flex h-7 cursor-pointer items-center gap-1.5 rounded-md px-2 text-xs outline-none transition-[background-color,color,scale] duration-150 hover:bg-foreground/[0.04] focus-visible:ring-[3px] active:scale-[0.97] aria-pressed:bg-primary/10 aria-pressed:text-primary-ink aria-pressed:ring-primary/30 disabled:pointer-events-none disabled:opacity-50";

const ADD_TAG: &str = "text-muted-foreground hover:text-foreground hover:bg-foreground/5 focus-visible:ring-ring/25 flex size-6 cursor-pointer items-center justify-center rounded-md outline-none transition-colors focus-visible:ring-[3px] [&_svg]:size-3.5";

#[derive(Clone, Debug, PartialEq)]
struct TaggedNote {
    note: Note,
    tags: Vec<&'static str>,
}

fn first_notes() -> Vec<TaggedNote> {
    let notes = NOTES.iter().take(6);
    notes
        .map(|note| TaggedNote {
            note: *note,
            tags: note.tags.to_vec(),
        })
        .collect()
}

fn matches(note: &TaggedNote, chosen: &[&'static str], needs_all: bool) -> bool {
    if chosen.is_empty() {
        return true;
    }
    let mut wanted = chosen.iter();
    if needs_all {
        return wanted.all(|tag| note.tags.contains(tag));
    }
    wanted.any(|tag| note.tags.contains(tag))
}

fn count_with(notes: &[TaggedNote], tag: &str) -> usize {
    let tagged = notes.iter().filter(|note| note.tags.contains(&tag));
    tagged.count()
}

fn toggle_tag(tags: &mut Vec<&'static str>, tag: &'static str) {
    if tags.contains(&tag) {
        tags.retain(|kept| *kept != tag);
        return;
    }
    tags.push(tag);
}

fn retag(notes: &mut [TaggedNote], id: &str, tag: &'static str) {
    let found = notes.iter_mut().find(|note| note.note.id == id);
    if let Some(note) = found {
        toggle_tag(&mut note.tags, tag);
    }
}

fn mode_segments() -> Vec<Segment> {
    vec![
        Segment::new("any", "Any tag"),
        Segment::new("all", "All tags"),
    ]
}

#[component]
fn NoteCard(note: Note, notes: RwSignal<Vec<TaggedNote>>) -> impl IntoView {
    let tags = Memo::new(move |_| {
        notes.with(|notes| {
            let found = notes.iter().find(|kept| kept.note.id == note.id);
            found.map(|kept| kept.tags.clone()).unwrap_or_default()
        })
    });
    let menu_item = move |tag: &'static str| {
        let is_checked = Signal::derive(move || tags.with(|tags| tags.contains(&tag)));
        view! {
            <DropdownMenuCheckboxItem
                checked=is_checked
                on_checked_change=move |_: bool| notes.update(|notes| retag(notes, note.id, tag))
            >
                {tag}
            </DropdownMenuCheckboxItem>
        }
    };
    view! {
        <li class=cn(&[CARD, ENTER, "flex flex-col gap-2 p-4"])>
            <h3 class="truncate text-sm font-medium">{note.title}</h3>
            <p class="text-muted-foreground line-clamp-2 text-[13px]">{note.body}</p>
            <div class="mt-auto flex min-h-6 items-center gap-1.5 pt-1">
                <For each=move || tags.get() key=|tag| *tag let:tag>
                    <Badge variant=BadgeVariant::Secondary>{tag}</Badge>
                </For>
                <div class="ml-auto">
                    <DropdownMenu>
                        <DropdownMenuTrigger
                            class=ADD_TAG
                            attr:aria-label=format!("Change the tags of {}", note.title)
                        >
                            <TagIcon />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent>
                            {TAGS.into_iter().map(menu_item).collect_view()}
                        </DropdownMenuContent>
                    </DropdownMenu>
                </div>
            </div>
        </li>
    }
}

fn tag_button(
    tag: &'static str,
    chosen: RwSignal<Vec<&'static str>>,
    notes: RwSignal<Vec<TaggedNote>>,
) -> impl IntoView {
    let is_chosen = move || chosen.with(|chosen| chosen.contains(&tag));
    view! {
        <button
            type="button"
            class=TAG_BUTTON
            aria-pressed=move || is_chosen().to_string()
            on:click=move |_| chosen.update(|chosen| toggle_tag(chosen, tag))
        >
            {tag}
            <span class="text-muted-foreground tabular-nums">
                {move || notes.with(|notes| count_with(notes, tag))}
            </span>
        </button>
    }
}

#[component]
pub fn Notes05() -> impl IntoView {
    let notes = RwSignal::new(first_notes());
    let chosen = RwSignal::new(Vec::<&'static str>::new());
    let mode = RwSignal::new("any".to_string());
    let kept = Memo::new(move |_| {
        let needs_all = mode.get() == "all";
        let chosen = chosen.get();
        notes.with(|notes| {
            let kept = notes
                .iter()
                .filter(|note| matches(note, &chosen, needs_all));
            kept.map(|note| note.note).collect::<Vec<Note>>()
        })
    });
    let has_filter = move || chosen.with(|chosen| !chosen.is_empty());
    let tags = TAGS.into_iter().map(|tag| tag_button(tag, chosen, notes));
    view! {
        <section aria-label="Notes by tag" class="flex w-full max-w-3xl flex-col gap-4">
            <div class="flex flex-wrap items-center gap-2">
                {tags.collect_view()}
                <Segments
                    class="ml-auto"
                    label="How tags combine"
                    value=mode
                    segments=mode_segments()
                    on_value_change=move |next: String| mode.set(next)
                />
            </div>
            <div class="flex h-7 items-center gap-2">
                <p role="status" class="text-muted-foreground text-xs tabular-nums">
                    {move || count_of(kept.with(Vec::len), "note", None)}
                </p>
                <Show when=has_filter>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=move |_: ev::MouseEvent| chosen.set(Vec::new())
                    >
                        <XIcon />
                        "Clear filters"
                    </Button>
                </Show>
            </div>
            <Show when=move || kept.with(Vec::is_empty)>
                <div class=cn(
                    &[
                        CARD,
                        "text-muted-foreground px-6 py-12 text-center text-[13px] text-pretty",
                    ],
                )>
                    "No note carries this mix of tags. Switch to any tag, or clear the filters."
                </div>
            </Show>
            <ul class="grid gap-3 sm:grid-cols-2">
                <For each=move || kept.get() key=|note| note.id let:note>
                    <NoteCard note=note notes=notes />
                </For>
            </ul>
        </section>
    }
}
