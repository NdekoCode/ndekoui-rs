use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, ShuffleIcon, XIcon};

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

fn cell_glyph_of(status: CellStatus) -> AnyView {
    match status {
        CellStatus::Pass => view! { <CheckIcon stroke_width=2.25 /> }.into_any(),
        CellStatus::Fail => view! { <XIcon stroke_width=2.25 /> }.into_any(),
        CellStatus::Flaky => view! { <ShuffleIcon stroke_width=2.25 /> }.into_any(),
        CellStatus::Running => {
            view! { <span class="bg-info size-1.5 rounded-full"></span> }.into_any()
        }
        CellStatus::Queued => {
            view! { <span class="bg-muted-foreground/40 size-1 rounded-full"></span> }.into_any()
        }
        CellStatus::NotRun => ().into_any(),
    }
}

/// A case's state as a small tile, its glyph swapping as the state moves.
#[component]
pub fn StatusCell(
    #[prop(into)] status: Signal<CellStatus>,
    #[prop(optional)] size: CellSize,
) -> impl IntoView {
    let classes = move || cn(&[CELL, size_class_of(size), cell_tone_of(status.get())]);
    let swap_key = Signal::derive(move || cell_key_of(status.get()).to_string());

    view! {
        <span class=classes>
            <Swap swap_key=swap_key>{move || cell_glyph_of(status.get())}</Swap>
        </span>
    }
}
