use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, ShuffleIcon, XIcon};

use crate::components::ui::chat_motion::Swap;

use super::session::CellStatus;

const CELL: &str =
    "inline-flex shrink-0 items-center justify-center transition-colors duration-300";

pub fn cell_word_of(status: CellStatus) -> &'static str {
    match status {
        CellStatus::NotRun => "Not run",
        CellStatus::Queued => "Queued",
        CellStatus::Running => "Running",
        CellStatus::Pass => "Passed",
        CellStatus::Fail => "Failed",
        CellStatus::Flaky => "Flaky",
    }
}

/// A running cell breathes; at most two run at the same time.
fn cell_tone_of(status: CellStatus) -> &'static str {
    match status {
        CellStatus::NotRun => "hairline-border border-foreground/20 border-dashed",
        CellStatus::Queued => "bg-foreground/[0.04]",
        CellStatus::Running => "bg-info/10 animate-pulse",
        CellStatus::Pass => "bg-success/10 text-success-foreground",
        CellStatus::Fail => "bg-destructive/10 text-destructive-ink",
        CellStatus::Flaky => "bg-warning/10 text-warning-foreground",
    }
}

/// The key the glyph swaps on.
fn cell_key_of(status: CellStatus) -> &'static str {
    match status {
        CellStatus::NotRun => "none",
        CellStatus::Queued => "queued",
        CellStatus::Running => "running",
        CellStatus::Pass => "pass",
        CellStatus::Fail => "fail",
        CellStatus::Flaky => "flaky",
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CellSize {
    Sm,
    #[default]
    Md,
}

fn size_class_of(size: CellSize) -> &'static str {
    match size {
        CellSize::Sm => "size-5 rounded-[5px] [&_svg]:size-3",
        CellSize::Md => "size-7 rounded-md [&_svg]:size-3.5",
    }
}

fn cell_glyph_of(status: CellStatus) -> Element {
    match status {
        CellStatus::Pass => rsx! {
            CheckIcon { stroke_width: 2.25 }
        },
        CellStatus::Fail => rsx! {
            XIcon { stroke_width: 2.25 }
        },
        CellStatus::Flaky => rsx! {
            ShuffleIcon { stroke_width: 2.25 }
        },
        CellStatus::Running => rsx! {
            span { class: "bg-info size-1.5 rounded-full" }
        },
        CellStatus::Queued => rsx! {
            span { class: "bg-muted-foreground/40 size-1 rounded-full" }
        },
        CellStatus::NotRun => rsx! {},
    }
}

/// A case's state as a small tile, its glyph swapping as the state moves.
#[component]
pub fn StatusCell(status: CellStatus, #[props(default)] size: CellSize) -> Element {
    let classes = cn(&[CELL, size_class_of(size), cell_tone_of(status)]);

    rsx! {
        span { class: classes,
            Swap { swap_key: cell_key_of(status), {cell_glyph_of(status)} }
        }
    }
}
