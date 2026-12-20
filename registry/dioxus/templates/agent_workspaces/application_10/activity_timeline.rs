use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BrainIcon, ChevronDownIcon, CompassIcon, FileTextIcon, SearchIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{CallStatus, Timespan, elapsed_of, format_duration};
use crate::components::lib::words::count_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::LiveDuration;

use super::data::{ActivityKind, ActivitySeed, seed_of};
use super::session::ActivityRun;

const ROW: &str = "relative flex gap-2.5 pb-3 transition-[opacity,translate] duration-300 ease-(--ease-out-strong) last:pb-0 starting:translate-y-1 starting:opacity-0";

const KIND_TILE: &str = "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md";

const TOGGLE: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 flex h-8 w-full cursor-pointer items-center gap-2 rounded-lg px-2 text-start text-[13px] outline-none focus-visible:ring-[3px]";

const CHEVRON: &str = "text-muted-foreground size-3.5 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

/// A person's choice to open or fold the steps, which holds only while the
/// research stays in the state it was made in.
#[derive(Clone, Copy, Debug, PartialEq)]
struct OpenChoice {
    made_while_researching: bool,
    is_open: bool,
}

fn kind_word_of(kind: ActivityKind) -> &'static str {
    match kind {
        ActivityKind::Think => "Think",
        ActivityKind::Search => "Search",
        ActivityKind::Read => "Read",
    }
}

fn kind_glyph_of(kind: ActivityKind) -> Element {
    match kind {
        ActivityKind::Think => rsx! {
            BrainIcon { class: "size-3.5" }
        },
        ActivityKind::Search => rsx! {
            SearchIcon { class: "size-3.5" }
        },
        ActivityKind::Read => rsx! {
            FileTextIcon { class: "size-3.5" }
        },
    }
}

fn kind_tile_of(seed: &'static ActivitySeed) -> Element {
    if let Some(brand) = seed.brand {
        let title = seed.product.unwrap_or_default();
        return rsx! {
            BrandTile { brand, size: BrandTileSize::Lg, title }
        };
    }
    rsx! {
        span { "aria-hidden": "true", class: KIND_TILE, {kind_glyph_of(seed.kind)} }
    }
}

fn subline_of(seed: &ActivitySeed, status: CallStatus) -> &'static str {
    if status == CallStatus::Done {
        return seed.done_summary;
    }
    seed.detail
}

fn status_key_of(status: CallStatus) -> &'static str {
    if status == CallStatus::Done {
        return "done";
    }
    "running"
}

fn timespan_of(run: &ActivityRun) -> Timespan {
    Timespan {
        started_at: Some(run.started_at),
        ended_at: run.ended_at,
    }
}

fn headline_of(is_researching: bool, duration: &str) -> String {
    if is_researching {
        return "Researching".to_string();
    }
    format!("Researched in {duration}")
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

/// Open while the agent works, unless the person chose otherwise since.
fn is_open_of(choice: Option<OpenChoice>, is_researching: bool) -> bool {
    let Some(choice) = choice else {
        return is_researching;
    };
    if choice.made_while_researching != is_researching {
        return is_researching;
    }
    choice.is_open
}

/// One step: what it does, its status and duration, and what it found
/// once done.
#[component]
fn ActivityRow(run: ActivityRun, is_last: bool) -> Element {
    let seed = seed_of(run.id);
    let is_running = run.status == CallStatus::Running;
    let subline = subline_of(seed, run.status);
    let status_key = status_key_of(run.status);

    rsx! {
        li { class: ROW,
            if !is_last {
                span {
                    "aria-hidden": "true",
                    class: "bg-border absolute start-3.5 top-8 bottom-1 w-px",
                }
            }
            {kind_tile_of(seed)}
            div { class: "flex min-w-0 flex-1 flex-col",
                p { class: "flex h-7 items-center gap-2 text-[13px]",
                    span { class: "min-w-0 truncate font-medium", "{seed.title}" }
                    CallStatusMark { status: run.status }
                    LiveDuration {
                        item: timespan_of(&run),
                        is_running,
                        class: "text-muted-foreground ms-auto w-10 shrink-0 text-end text-xs",
                    }
                }
                p { class: "text-muted-foreground min-h-5 text-xs leading-5",
                    span { class: "text-foreground/70", "{kind_word_of(seed.kind)}" }
                    span { "aria-hidden": "true", " · " }
                    // Keyed by status in React: the line comes back and fades in.
                    for shown_key in [status_key] {
                        span {
                            key: "{shown_key}",
                            class: "transition-opacity duration-300 starting:opacity-0",
                            "{subline}"
                        }
                    }
                }
            }
        }
    }
}

/// Open while the agent works, then folded into one line that says how
/// long the research took.
#[component]
pub fn ActivityTimeline(
    activity: Vec<ActivityRun>,
    is_researching: bool,
    #[props(!optional)] started_at: Option<f64>,
    #[props(!optional)] ended_at: Option<f64>,
) -> Element {
    let mut choice = use_signal(|| None::<OpenChoice>);
    let panel_id = use_id();
    let span = Timespan {
        started_at,
        ended_at,
    };
    let end = ended_at.unwrap_or_default();
    let elapsed = elapsed_of(span, end);
    let duration = format_duration(elapsed);
    let headline = headline_of(is_researching, &duration);
    let is_open = is_open_of(choice(), is_researching);
    let steps = count_of(activity.len(), "step", None);
    let chevron_class = cn(&[CHEVRON, chevron_turn_of(is_open)]);
    let last_index = activity.len().checked_sub(1);
    let toggle = move |_| {
        let next = OpenChoice {
            made_while_researching: is_researching,
            is_open: !is_open,
        };
        choice.set(Some(next));
    };

    let controls = panel_id.clone();

    rsx! {
        div { class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] rounded-xl p-1.5",
            button {
                r#type: "button",
                "aria-expanded": "{is_open}",
                "aria-controls": controls,
                onclick: toggle,
                class: TOGGLE,
                CompassIcon { class: "text-muted-foreground size-4 shrink-0" }
                span { class: "min-w-0 truncate font-medium",
                    WordRoll { text: headline }
                }
                if is_researching {
                    LiveDuration {
                        item: span,
                        is_running: true,
                        class: "text-muted-foreground w-10 text-xs",
                    }
                }
                span { class: "text-muted-foreground ms-auto shrink-0 text-xs tabular-nums",
                    "{steps}"
                }
                ChevronDownIcon { class: chevron_class }
            }
            Fold { open: is_open, id: panel_id,
                ol {
                    "aria-label": "Research steps",
                    class: "flex flex-col px-2 pt-2 pb-1.5",
                    for (index, run) in activity.into_iter().enumerate() {
                        ActivityRow {
                            key: "{run.id:?}",
                            run,
                            is_last: last_index == Some(index),
                        }
                    }
                }
            }
        }
    }
}
