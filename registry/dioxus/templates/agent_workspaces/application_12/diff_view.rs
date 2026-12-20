use dioxus::prelude::*;
use ndekoui_dioxus::cn;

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
pub fn ChangeCounts(hunks: Vec<Hunk>) -> Element {
    let changes = changes_of(&hunks);
    let additions = changes.additions;
    let deletions = changes.deletions;

    rsx! {
        span { class: "flex shrink-0 gap-1.5 font-mono text-xs tabular-nums",
            span { class: "text-success-foreground", "+{additions}" }
            span { class: "text-destructive-ink", "-{deletions}" }
        }
    }
}

/// The mark of a modified file.
#[component]
pub fn ModifiedTile() -> Element {
    rsx! {
        span { class: "chip-3d inline-flex size-5 shrink-0 items-center justify-center rounded-[5px] font-mono text-[11px] font-semibold [--chip:var(--info)]",
            span { "aria-hidden": "true", "M" }
            span { class: "sr-only", "Modified" }
        }
    }
}

#[component]
fn CodeLine(line: DiffLine, ink_class: Option<&'static str>) -> Element {
    let ink = ink_class.unwrap_or_default();
    let classes = cn(&[CODE_LINE, line_tone_of(line.kind), ink]);
    let sign_classes = cn(&[SIGN_BOX, sign_tone_of(line.kind)]);
    let sign = sign_of(line.kind);
    let spoken_kind = spoken_kind_of(line.kind);

    rsx! {
        div { class: classes,
            span { "aria-hidden": "true", class: sign_classes, "{sign}" }
            span { class: "sr-only", "{spoken_kind}" }
            code { class: "whitespace-pre", "{line.text}" }
        }
    }
}

/// Only the lines of the hunk being written draw again. Each line keeps its
/// place before it is written, so a hunk has its final height from its
/// first line.
#[component]
fn HunkLines(hunk: Hunk, is_streaming: bool, is_active: bool) -> Element {
    let total = hunk.lines.len();
    let is_running = is_streaming && is_active;
    let count = use_revealed_count(total, is_running, LINE_MS, 1);
    let shown = shown_count_of(is_streaming, count, total);
    let lines = hunk.lines.iter().copied();
    let numbered = lines.enumerate();

    rsx! {
        div { class: "flex w-max min-w-full flex-col py-1",
            for (index, line) in numbered {
                CodeLine {
                    key: "{index}",
                    line,
                    ink_class: ink_class_of(is_streaming, index < shown),
                }
            }
        }
    }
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
fn HunkCard(hunk: Hunk, is_streaming: bool, is_active: bool) -> Element {
    let file = file_of(hunk.file_id);
    let card_class = cn(&[HUNK_CARD, arrival_of(is_streaming)]);
    let region_label = format!("Changes to {}", file.path);
    let header = header_of(&hunk);

    rsx! {
        li { class: card_class,
            div { class: "flex min-h-9 flex-wrap items-center gap-x-2 gap-y-0.5 px-2.5 py-1.5",
                ModifiedTile {}
                span { class: "min-w-0 flex-1 truncate font-mono text-xs", "{file.path}" }
                ChangeCounts { hunks: vec![hunk] }
                span { class: "text-muted-foreground w-full font-mono text-[11px]", "{header}" }
            }
            // The scroller is positioned: a hidden word for screen readers
            // would widen the page otherwise.
            div {
                role: "region",
                "aria-label": region_label,
                tabindex: "0",
                class: HUNK_SCROLLER,
                HunkLines { hunk, is_streaming, is_active }
            }
        }
    }
}

/// The hunks the agent wrote so far, the last one streaming in.
#[component]
pub fn DiffView(hunks_started: usize, hunks_done: usize, is_active: bool) -> Element {
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let is_empty = hunks_started == 0;
    let started = HUNKS.iter().copied().take(hunks_started);
    let hunks = started.enumerate();

    rsx! {
        div {
            onmounted: move |event| follow.on_mounted(event),
            onscroll: move |event| follow.update_pinned(event),
            class: "min-h-0 flex-1 overflow-y-auto",
            div {
                class: "flex flex-col gap-2",
                onresize: move |_| follow.follow(),
                if is_empty {
                    p { class: "text-muted-foreground text-[13px] leading-relaxed",
                        "No change yet. Each hunk shows here as the agent writes it."
                    }
                }
                ol { "aria-label": "Hunks", class: "flex flex-col gap-2",
                    for (index, hunk) in hunks {
                        HunkCard {
                            key: "{hunk.id}",
                            hunk,
                            is_streaming: index >= hunks_done,
                            is_active,
                        }
                    }
                }
            }
        }
    }
}
