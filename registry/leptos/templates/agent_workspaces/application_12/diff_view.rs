use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::ui::streamed_text::{ink_class_of, shown_count_of, use_revealed_count};

use super::data::{DiffLine, HUNKS, Hunk, LineKind, changes_of, file_of, header_of};
use super::session::LINE_MS;

const CODE_LINE: &str = "flex min-h-5 items-stretch pe-3 font-mono text-xs leading-5";

const SIGN_BOX: &str = "w-6 shrink-0 text-center select-none";

const HUNK_CARD: &str = "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col rounded-lg";

const ARRIVAL: &str = "transition-[opacity,translate] duration-300 ease-(--ease-out-strong) starting:translate-y-1 starting:opacity-0";

const HUNK_SCROLLER: &str = "focus-visible:ring-ring/25 relative overflow-x-auto rounded-b-lg outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

fn line_tone_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => "",
        LineKind::Removed => "bg-destructive/10",
        LineKind::Added => "bg-success/10",
    }
}

fn sign_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => " ",
        LineKind::Removed => "-",
        LineKind::Added => "+",
    }
}

fn sign_tone_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => "text-muted-foreground",
        LineKind::Removed => "text-destructive-ink",
        LineKind::Added => "text-success-foreground",
    }
}

fn spoken_kind_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => "",
        LineKind::Removed => "Removed: ",
        LineKind::Added => "Added: ",
    }
}

/// The lines a set of hunks adds and removes.
#[component]
pub fn ChangeCounts(#[prop(into)] hunks: Signal<Vec<Hunk>>) -> impl IntoView {
    let additions = move || {
        let changes = hunks.with(|hunks| changes_of(hunks));
        format!("+{}", changes.additions)
    };
    let deletions = move || {
        let changes = hunks.with(|hunks| changes_of(hunks));
        format!("-{}", changes.deletions)
    };

    view! {
        <span class="flex shrink-0 gap-1.5 font-mono text-xs tabular-nums">
            <span class="text-success-foreground">{additions}</span>
            <span class="text-destructive-ink">{deletions}</span>
        </span>
    }
}

/// The mark of a modified file.
#[component]
pub fn ModifiedTile() -> impl IntoView {
    view! {
        <span class="chip-3d inline-flex size-5 shrink-0 items-center justify-center rounded-[5px] font-mono text-[11px] font-semibold [--chip:var(--info)]">
            <span aria-hidden="true">"M"</span>
            <span class="sr-only">"Modified"</span>
        </span>
    }
}

#[component]
fn CodeLine(line: DiffLine, ink_class: Signal<Option<&'static str>>) -> impl IntoView {
    let classes = move || {
        let ink = ink_class.get();
        let ink = ink.unwrap_or_default();
        cn(&[CODE_LINE, line_tone_of(line.kind), ink])
    };
    let sign_classes = cn(&[SIGN_BOX, sign_tone_of(line.kind)]);

    view! {
        <div class=classes>
            <span aria-hidden="true" class=sign_classes>
                {sign_of(line.kind)}
            </span>
            <span class="sr-only">{spoken_kind_of(line.kind)}</span>
            <code class="whitespace-pre">{line.text}</code>
        </div>
    }
}

/// Only the lines of the hunk being written draw again. Each line keeps its
/// place before it is written, so a hunk has its final height from its
/// first line.
#[component]
fn HunkLines(hunk: Hunk, is_streaming: Signal<bool>, is_active: Signal<bool>) -> impl IntoView {
    let total = hunk.lines.len();
    let is_running = Signal::derive(move || is_streaming.get() && is_active.get());
    let count = use_revealed_count(
        Signal::stored(total),
        is_running,
        Signal::stored(LINE_MS),
        1,
    );
    let shown = Signal::derive(move || shown_count_of(is_streaming.get(), count.get(), total));
    let lines = move || {
        let numbered = hunk.lines.iter().enumerate();
        let views = numbered.map(move |(index, line)| {
            let ink_class = Signal::derive(move || {
                let is_shown = index < shown.get();
                ink_class_of(is_streaming.get(), is_shown)
            });
            view! { <CodeLine line=*line ink_class=ink_class /> }
        });
        views.collect_view()
    };

    view! { <div class="flex w-max min-w-full flex-col py-1">{lines}</div> }
}

/// A hunk rises in while the agent writes it. Coming back to the tab shows
/// the hunks already there, still.
fn arrival_of(is_streaming: bool) -> &'static str {
    if is_streaming {
        return ARRIVAL;
    }
    ""
}

#[component]
fn HunkCard(hunk: Hunk, is_streaming: Signal<bool>, is_active: Signal<bool>) -> impl IntoView {
    let file = file_of(hunk.file_id);
    let card_class = move || cn(&[HUNK_CARD, arrival_of(is_streaming.get())]);
    let region_label = format!("Changes to {}", file.path);
    let own_hunk = vec![hunk];

    view! {
        <li class=card_class>
            <div class="flex min-h-9 flex-wrap items-center gap-x-2 gap-y-0.5 px-2.5 py-1.5">
                <ModifiedTile />
                <span class="min-w-0 flex-1 truncate font-mono text-xs">{file.path}</span>
                <ChangeCounts hunks=own_hunk />
                <span class="text-muted-foreground w-full font-mono text-[11px]">
                    {header_of(&hunk)}
                </span>
            </div>
            // The scroller is positioned: a hidden word for screen readers
            // would widen the page otherwise.
            <div role="region" aria-label=region_label tabindex="0" class=HUNK_SCROLLER>
                <HunkLines hunk=hunk is_streaming=is_streaming is_active=is_active />
            </div>
        </li>
    }
}

fn shown_hunks_of(hunks_started: usize) -> Vec<(usize, Hunk)> {
    let started = HUNKS.iter().copied().take(hunks_started);
    started.enumerate().collect()
}

/// The hunks the agent wrote so far, the last one streaming in.
#[component]
pub fn DiffView(
    #[prop(into)] hunks_started: Signal<usize>,
    #[prop(into)] hunks_done: Signal<usize>,
    #[prop(into)] is_active: Signal<bool>,
) -> impl IntoView {
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let is_empty = move || hunks_started.get() == 0;
    let hunks = move || shown_hunks_of(hunks_started.get());

    view! {
        <div
            node_ref=follow.scroller
            on:scroll=move |_| follow.update_pinned()
            class="min-h-0 flex-1 overflow-y-auto"
        >
            <div node_ref=follow.content.node() class="flex flex-col gap-2">
                <Show when=is_empty>
                    <p class="text-muted-foreground text-[13px] leading-relaxed">
                        "No change yet. Each hunk shows here as the agent writes it."
                    </p>
                </Show>
                <ol aria-label="Hunks" class="flex flex-col gap-2">
                    <For each=hunks key=|(_, hunk)| hunk.id let:entry>
                        <HunkCard
                            hunk=entry.1
                            is_streaming=Signal::derive(move || entry.0 >= hunks_done.get())
                            is_active=is_active
                        />
                    </For>
                </ol>
            </div>
        </div>
    }
}
