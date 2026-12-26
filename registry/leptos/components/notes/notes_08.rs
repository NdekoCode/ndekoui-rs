use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{HistoryIcon, RotateCcwIcon};
use ndekoui_leptos::toast::{self, ToastAction, ToastOptions};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::switch::Switch;

use super::parts::library::{CARD, ENTER};
use super::parts::word_diff::{Change, DiffWord, count_of_change, diff_of};

const SHELL: &str = "grid w-full max-w-3xl overflow-hidden sm:grid-cols-[1fr_16rem]";

const VERSION: &str = "flex w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 py-2 text-left outline-none transition-colors duration-150 hover:bg-foreground/[0.04] focus-visible:ring-[3px] focus-visible:ring-ring/25 aria-pressed:bg-foreground/[0.06]";

#[derive(Clone, Debug, PartialEq)]
struct Version {
    id: u32,
    author: &'static str,
    at: &'static str,
    note: String,
    text: &'static str,
}

fn version_of(
    id: u32,
    author: &'static str,
    at: &'static str,
    note: &str,
    text: &'static str,
) -> Version {
    Version {
        id,
        author,
        at,
        note: note.to_string(),
        text,
    }
}

fn first_versions() -> Vec<Version> {
    vec![
        version_of(
            4,
            "Mira Solberg",
            "Today, 11:20",
            "Moved the start time",
            "Doors open at nine and the first talk starts at ten. Lunch is served in the courtyard, with a tent in case of rain. Speakers send their slides by Thursday evening.",
        ),
        version_of(
            3,
            "Ilan Brandt",
            "Today, 09:05",
            "Added the rain plan",
            "Doors open at nine and the first talk starts at half past nine. Lunch is served in the courtyard, with a tent in case of rain. Speakers send their slides by Friday.",
        ),
        version_of(
            2,
            "Mira Solberg",
            "Yesterday, 17:48",
            "Wrote the lunch part",
            "Doors open at nine and the first talk starts at half past nine. Lunch is served in the courtyard. Speakers send their slides by Friday.",
        ),
        version_of(
            1,
            "Noor Haddad",
            "Mon 14 Dec, 10:12",
            "First draft",
            "Doors open at nine. Speakers send their slides by Friday.",
        ),
    ]
}

fn words_of(versions: &[Version], id: u32) -> Vec<DiffWord> {
    let Some(index) = versions.iter().position(|version| version.id == id) else {
        return Vec::new();
    };
    let older = versions.get(index + 1);
    let older_text = older.map_or("", |version| version.text);
    diff_of(older_text, versions[index].text)
}

fn shown_words(words: Vec<DiffWord>, shows_changes: bool) -> Vec<DiffWord> {
    if shows_changes {
        return words;
    }
    let kept = words
        .into_iter()
        .filter(|word| word.change != Change::Removed);
    kept.map(|word| DiffWord {
        change: Change::Kept,
        ..word
    })
    .collect()
}

fn restored(versions: &[Version], id: u32) -> Option<Version> {
    let source = versions.iter().find(|version| version.id == id)?;
    let newest = versions.iter().map(|version| version.id).max()?;
    Some(Version {
        id: newest + 1,
        author: "Mira Solberg",
        at: "Just now",
        note: format!("Restored from {}", source.at),
        text: source.text,
    })
}

fn word_view(word: DiffWord) -> AnyView {
    let class = word.change.class();
    match word.change {
        Change::Added => view! { <ins class=class>{word.text}</ins>" " }.into_any(),
        Change::Removed => view! { <del class=class>{word.text}</del>" " }.into_any(),
        Change::Kept => view! { {word.text}" " }.into_any(),
    }
}

#[component]
fn VersionRow(
    version: Version,
    latest: Signal<Option<u32>>,
    selected: RwSignal<u32>,
) -> impl IntoView {
    let id = version.id;
    view! {
        <li class=ENTER>
            <button
                type="button"
                class=VERSION
                aria-pressed=move || (selected.get() == id).to_string()
                on:click=move |_| selected.set(id)
            >
                <Avatar seed=version.author class="size-6" />
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate text-[13px]">{version.note}</span>
                    <span class="text-muted-foreground truncate text-xs tabular-nums">
                        {version.at}
                    </span>
                </span>
                <Show when=move || latest.get() == Some(id)>
                    <Badge variant=BadgeVariant::Success>"Current"</Badge>
                </Show>
            </button>
        </li>
    }
}

#[component]
pub fn Notes08() -> impl IntoView {
    let versions = RwSignal::new(first_versions());
    let selected = RwSignal::new(4_u32);
    let shows_changes = RwSignal::new(true);
    let words = Memo::new(move |_| {
        let id = selected.get();
        versions.with(|versions| words_of(versions, id))
    });
    let added = move || words.with(|words| count_of_change(words, Change::Added));
    let removed = move || words.with(|words| count_of_change(words, Change::Removed));
    let latest = Signal::derive(move || {
        versions.with(|versions| versions.first().map(|version| version.id))
    });
    let is_latest = Signal::derive(move || latest.get() == Some(selected.get()));
    let author = move || {
        let id = selected.get();
        versions.with(|versions| {
            let found = versions.iter().find(|version| version.id == id);
            found.map(|version| version.author).unwrap_or_default()
        })
    };
    let shown = move || {
        let shown = shown_words(words.get(), shows_changes.get());
        shown.into_iter().map(word_view).collect_view()
    };
    let restore = move |_: ev::MouseEvent| {
        let previous_id = selected.get_untracked();
        let version = versions.with_untracked(|versions| restored(versions, previous_id));
        let Some(version) = version else {
            return;
        };
        let new_id = version.id;
        versions.update(|versions| versions.insert(0, version));
        selected.set(new_id);
        let undo = move |_: &ev::MouseEvent| {
            versions.update(|versions| versions.retain(|version| version.id != new_id));
            selected.set(previous_id);
        };
        let options = ToastOptions::new().action(ToastAction::new("Undo", undo));
        toast::success("Version restored", options);
    };
    view! {
        <section aria-label="Version history" class=cn(&[CARD, SHELL])>
            <div class="flex flex-col gap-4 p-5">
                <div class="flex flex-col gap-1">
                    <h3 class="text-lg font-semibold">"Open day, running order"</h3>
                    <p class="text-muted-foreground text-xs tabular-nums" role="status">
                        {author} ": " {added} " added, " {removed} " removed"
                    </p>
                </div>
                <p class="min-h-36 text-sm leading-7">{shown}</p>
                <div class="mt-auto flex flex-wrap items-center justify-between gap-3">
                    <label class="flex cursor-pointer items-center gap-2 text-[13px]">
                        <Switch
                            checked=shows_changes
                            on_checked_change=move |next: bool| shows_changes.set(next)
                        />
                        "Show changes"
                    </label>
                    <Button size=ButtonSize::Sm disabled=is_latest on_click=restore>
                        <RotateCcwIcon />
                        "Restore this version"
                    </Button>
                </div>
            </div>
            <aside class="bg-foreground/[0.02] flex flex-col gap-2 p-2 sm:min-h-80">
                <h4 class="text-muted-foreground flex items-center gap-1.5 px-2.5 pt-2 text-xs">
                    <HistoryIcon class="size-3.5" />
                    "Versions"
                </h4>
                <ul class="flex flex-col gap-0.5">
                    <For each=move || versions.get() key=|version| version.id let:version>
                        <VersionRow version=version latest=latest selected=selected />
                    </For>
                </ul>
            </aside>
        </section>
    }
}
