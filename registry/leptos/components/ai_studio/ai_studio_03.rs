use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{HistoryIcon, RotateCcwIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

use super::parts::panel::{ENTER, PICK, PanelCard, WELL};

const ROW: &str = "flex w-full items-center gap-2.5 px-2.5 py-2 hover:bg-foreground/[0.04]";

const LINE: &str = "flex gap-2 px-3 py-1 font-mono text-xs leading-relaxed";

#[derive(Clone, PartialEq)]
struct Version {
    number: usize,
    author: &'static str,
    when: &'static str,
    note: String,
    text: String,
}

struct Seed {
    author: &'static str,
    when: &'static str,
    note: &'static str,
    text: &'static str,
}

static SEEDS: [Seed; 4] = [
    Seed {
        author: "Ines Okafor",
        when: "3 June",
        note: "First draft",
        text: "You answer questions about our shop.\nBe polite.\nAnswer in one paragraph.",
    },
    Seed {
        author: "Tomas Lind",
        when: "9 June",
        note: "Name the refund rule",
        text: "You answer questions about our shop.\nBe polite.\nRefunds are possible for 30 days.\nAnswer in one paragraph.",
    },
    Seed {
        author: "Ines Okafor",
        when: "14 June",
        note: "Shorter replies, no guessing",
        text: "You answer questions about our shop.\nBe polite and brief.\nRefunds are possible for 30 days.\nIf you do not know, say so.\nAnswer in two sentences.",
    },
    Seed {
        author: "Priya Nair",
        when: "21 June",
        note: "Hand over billing questions",
        text: "You answer questions about our shop.\nBe polite and brief.\nRefunds are possible for 30 days.\nPass billing questions to a person.\nIf you do not know, say so.\nAnswer in two sentences.",
    },
];

fn seeded_versions() -> Vec<Version> {
    let mut versions = Vec::new();
    for (index, seed) in SEEDS.iter().enumerate() {
        versions.push(Version {
            number: index + 1,
            author: seed.author,
            when: seed.when,
            note: seed.note.to_string(),
            text: seed.text.to_string(),
        });
    }
    versions
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Change {
    Same,
    Added,
    Removed,
}

#[derive(Clone, PartialEq)]
struct DiffLine {
    change: Change,
    text: String,
}

fn common_lengths(before: &[&str], after: &[&str]) -> Vec<Vec<usize>> {
    let width = after.len() + 1;
    let height = before.len() + 1;
    let mut table = vec![vec![0; width]; height];
    for row in (0..before.len()).rev() {
        for column in (0..after.len()).rev() {
            let is_same = before[row] == after[column];
            let below = table[row + 1][column];
            let beside = table[row][column + 1];
            let mut longest = below.max(beside);
            if is_same {
                longest = table[row + 1][column + 1] + 1;
            }
            table[row][column] = longest;
        }
    }
    table
}

fn line_of(change: Change, text: &str) -> DiffLine {
    DiffLine {
        change,
        text: text.to_string(),
    }
}

fn diff_of(before: &str, after: &str) -> Vec<DiffLine> {
    let old: Vec<&str> = before.lines().collect();
    let new: Vec<&str> = after.lines().collect();
    let table = common_lengths(&old, &new);
    let mut lines = Vec::new();
    let mut row = 0;
    let mut column = 0;
    while row < old.len() && column < new.len() {
        if old[row] == new[column] {
            lines.push(line_of(Change::Same, old[row]));
            row += 1;
            column += 1;
            continue;
        }
        let drops_old = table[row + 1][column] >= table[row][column + 1];
        if drops_old {
            lines.push(line_of(Change::Removed, old[row]));
            row += 1;
            continue;
        }
        lines.push(line_of(Change::Added, new[column]));
        column += 1;
    }
    for text in &old[row..] {
        lines.push(line_of(Change::Removed, text));
    }
    for text in &new[column..] {
        lines.push(line_of(Change::Added, text));
    }
    lines
}

fn diff_at(versions: &[Version], picked: usize) -> Vec<DiffLine> {
    let shown = &versions[picked - 1];
    if picked == 1 {
        return diff_of("", &shown.text);
    }
    let before = &versions[picked - 2];
    diff_of(&before.text, &shown.text)
}

fn changed_count(lines: &[DiffLine], change: Change) -> usize {
    lines.iter().filter(|line| line.change == change).count()
}

fn summary_of(lines: &[DiffLine]) -> String {
    let added = changed_count(lines, Change::Added);
    let removed = changed_count(lines, Change::Removed);
    let is_unchanged = added + removed == 0;
    if is_unchanged {
        return "Same text as the version before".to_string();
    }
    let added_label = count_of(added, "line", None);
    format!("{added_label} added, {removed} removed")
}

fn mark_of(change: Change) -> &'static str {
    match change {
        Change::Same => " ",
        Change::Added => "+",
        Change::Removed => "-",
    }
}

fn line_class_of(change: Change) -> &'static str {
    match change {
        Change::Same => "text-muted-foreground",
        Change::Added => "bg-success/10 text-success-foreground",
        Change::Removed => "bg-destructive/10 text-destructive-ink line-through",
    }
}

fn row_class_of(is_picked: bool) -> String {
    if is_picked {
        return cn(&[PICK, ROW, "bg-foreground/[0.06] hover:bg-foreground/[0.06]"]);
    }
    cn(&[PICK, ROW])
}

fn restored_from(versions: &[Version], picked: usize) -> Version {
    let source = &versions[picked - 1];
    Version {
        number: versions.len() + 1,
        author: "You",
        when: "Just now",
        note: format!("Restore version {picked}"),
        text: source.text.clone(),
    }
}

#[component]
fn VersionRow(
    version: Version,
    versions: RwSignal<Vec<Version>>,
    picked: RwSignal<usize>,
) -> impl IntoView {
    let number = version.number;
    let is_picked = move || picked.get() == number;
    let is_live = move || versions.with(Vec::len) == number;
    let detail = format!("{}, {}", version.when, version.note);
    view! {
        <li class=ENTER>
            <button
                type="button"
                aria-pressed=move || is_picked().to_string()
                class=move || row_class_of(is_picked())
                on:click=move |_| picked.set(number)
            >
                <Avatar seed=version.author class="size-6" />
                <span class="min-w-0 flex-1">
                    <span class="flex items-center gap-1.5 text-[13px] font-medium">
                        {format!("Version {number}")}
                        <Show when=is_live>
                            <Badge variant=BadgeVariant::Success>"Live"</Badge>
                        </Show>
                    </span>
                    <span class="text-muted-foreground block truncate text-xs">{detail}</span>
                </span>
            </button>
        </li>
    }
}

fn line_view(line: DiffLine) -> impl IntoView {
    view! {
        <li class=cn(&[LINE, line_class_of(line.change)])>
            <span aria-hidden="true" class="w-2 shrink-0 select-none">
                {mark_of(line.change)}
            </span>
            <span class="min-w-0 break-words">{line.text}</span>
        </li>
    }
}

#[component]
pub fn AiStudio03() -> impl IntoView {
    let versions = RwSignal::new(seeded_versions());
    let picked = RwSignal::new(SEEDS.len());
    let notice = RwSignal::new(String::new());
    let lines = Memo::new(move |_| versions.with(|current| diff_at(current, picked.get())));
    let is_live = Signal::derive(move || versions.with(Vec::len) == picked.get());
    let restore = move |_: ev::MouseEvent| {
        let restored =
            versions.with_untracked(|current| restored_from(current, picked.get_untracked()));
        let number = restored.number;
        versions.update(|current| current.push(restored));
        picked.set(number);
        notice.set(format!("Version {number} is now live"));
    };
    let newest_first = move || {
        let mut rows = versions.get();
        rows.reverse();
        rows
    };
    let diff_lines = move || {
        let rows = lines.get().into_iter().map(line_view);
        rows.collect_view()
    };

    view! {
        <PanelCard
            class="max-w-3xl"
            title="Prompt versions"
            hint="Each version is compared with the one before it."
        >
            <div class="grid gap-4 md:grid-cols-[14rem_minmax(0,1fr)]">
                <ul class="flex flex-col gap-0.5">
                    <For each=newest_first key=|version| version.number let:version>
                        <VersionRow version=version versions=versions picked=picked />
                    </For>
                </ul>
                <div class="flex min-w-0 flex-col gap-3">
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <span class="flex items-center gap-1.5 text-[13px] [&_svg]:size-3.5">
                            <HistoryIcon />
                            {move || lines.with(|current| summary_of(current))}
                        </span>
                        <Button
                            variant=ButtonVariant::Outline
                            disabled=is_live
                            on_click=restore
                        >
                            <RotateCcwIcon />
                            "Restore this version"
                        </Button>
                    </div>
                    <ol class=cn(&[WELL, "overflow-hidden py-2"])>{diff_lines}</ol>
                </div>
            </div>
            <LiveRegion message=notice />
        </PanelCard>
    }
}
