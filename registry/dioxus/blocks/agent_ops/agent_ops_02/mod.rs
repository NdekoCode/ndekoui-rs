pub mod case_detail;
pub mod case_grid;
pub mod cells;
pub mod data;
pub mod session;
pub mod versions;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PlayIcon, RocketIcon, XIcon};

use crate::components::hooks::use_session::use_session;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};

use self::case_detail::CaseDetail;
use self::case_grid::CaseGrid;
use self::cells::{CellSize, StatusCell, cell_word_of};
use self::data::{CANDIDATE, CASE_COUNT, CASES, EvalCase, PROMPT, case_of};
use self::session::{
    CellStatus, EvalAction, EvalState, Filter, RunPhase, Verdict, blocked_count_of, can_ship,
    filter_of, matches_filter, session, undecided_count_of,
};
use self::versions::Versions;

const FILTERS: [(Filter, &str); 3] = [
    (Filter::All, "All"),
    (Filter::Failing, "Failing"),
    (Filter::Regressions, "Regressions"),
];

const LEGEND: [(CellStatus, &str); 5] = [
    (CellStatus::Pass, "The grader accepted the reply"),
    (CellStatus::Fail, "The reply misses what was expected"),
    (CellStatus::Flaky, "It passes on some runs only"),
    (CellStatus::Running, "The case is with the model now"),
    (CellStatus::Queued, "It waits for a free slot"),
];

const ASIDE: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] hidden w-[28rem] shrink-0 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @4xl:block";

fn filter_segments() -> Vec<Segment> {
    let segments = FILTERS.iter();
    let segments = segments.map(|(filter, label)| Segment::new(filter.value(), *label));
    segments.collect()
}

fn run_state_of(phase: RunPhase) -> MorphState {
    match phase {
        RunPhase::Idle => MorphState::Idle,
        RunPhase::Running => MorphState::Busy,
        RunPhase::Done => MorphState::Done,
    }
}

fn run_labels() -> MorphLabels {
    MorphLabels::new("Run evals", "Running", format!("Ran {CASE_COUNT} cases"))
}

fn ship_labels() -> MorphLabels {
    let version = CANDIDATE.version;
    MorphLabels::new(format!("Ship {version}"), "Shipping", "Shipped")
}

fn regressions_word_of(count: usize) -> String {
    if count == 1 {
        return "1 regression".to_string();
    }
    format!("{count} regressions")
}

fn cases_word_of(count: usize) -> String {
    if count == 1 {
        return "1 case".to_string();
    }
    format!("{count} cases")
}

fn ship_hint_of(state: &EvalState) -> String {
    let version = CANDIDATE.version;
    if state.ship == MorphState::Done {
        return format!("{version} answers every new conversation");
    }
    if state.ship == MorphState::Busy {
        return format!("Moving conversations to {version}");
    }
    if state.phase == RunPhase::Idle {
        return format!("Run the evals before {version} ships");
    }
    if state.phase == RunPhase::Running {
        return "Shipping waits for the run to end".to_string();
    }
    let undecided = undecided_count_of(state);
    if undecided > 0 {
        let regressions = regressions_word_of(undecided);
        return format!("{regressions} to decide");
    }
    let blocked = blocked_count_of(state);
    if blocked > 0 {
        let regressions = regressions_word_of(blocked);
        return format!("{regressions} blocked: fix the prompt and run again");
    }
    "Every regression is decided".to_string()
}

fn run_variant_of(phase: RunPhase) -> ButtonVariant {
    if phase == RunPhase::Idle {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

fn ship_variant_of(is_ready: bool) -> ButtonVariant {
    if is_ready {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

/// The cases the filter keeps, in the order of the suite.
fn cases_of(state: &EvalState) -> Vec<&'static EvalCase> {
    let cases = CASES.iter().filter(|entry| matches_filter(state, entry));
    cases.collect()
}

#[component]
fn Legend() -> Element {
    rsx! {
        div { class: "flex flex-col gap-3",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-sm font-medium", "Pick a case to read both replies" }
                p { class: "text-muted-foreground text-[13px]",
                    "A regression opens with the part that fails marked, and waits for your decision."
                }
            }
            ul { class: "flex flex-col",
                for (status, meaning) in LEGEND {
                    li {
                        key: "{meaning}",
                        class: "flex min-h-9 items-center gap-2.5 text-[13px]",
                        StatusCell { status, size: CellSize::Sm }
                        span { class: "w-16 shrink-0 font-medium", "{cell_word_of(status)}" }
                        span { class: "text-muted-foreground min-w-0", "{meaning}" }
                    }
                }
            }
        }
    }
}

/// A prompt's eval run: the candidate version runs the suite against
/// production, each regression waits for a person's decision, then the
/// candidate ships.
#[component]
pub fn AgentOps02() -> Element {
    let session = use_session(session());
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let cases = cases_of(&state);
    let is_ready = can_ship(&state);
    let ship_hint = ship_hint_of(&state);
    let message = spoken_unless(is_autoplaying, &ship_hint).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    let shown_count = cases.len();
    let all_cases = cases_word_of(CASE_COUNT);
    let open_case = state.open_id.map(case_of);
    let has_no_open = open_case.is_none();
    let is_run_pressed = pressed == Some("run");
    let is_ship_pressed = pressed == Some("ship");
    let pick_filter = move |value: String| {
        let filter = filter_of(&value);
        session.act(EvalAction::Filter(filter));
    };
    let open = move |id: &'static str| session.act(EvalAction::Opened(id));
    let show_all = move |_: ()| session.act(EvalAction::Filter(Filter::All));
    let decide = move |(id, verdict): (&'static str, Verdict)| {
        session.act(EvalAction::Verdict(id, verdict));
    };

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full",
                div { class: "mx-auto flex max-w-6xl flex-col gap-4 p-4 @3xl:gap-5 @3xl:p-8",
                    header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                        BrandTile {
                            brand: PROMPT.brand,
                            size: BrandTileSize::Lg,
                            title: PROMPT.model,
                        }
                        div { class: "flex min-w-40 flex-1 flex-col leading-tight",
                            h1 { class: "text-lg font-semibold text-balance", "{PROMPT.name}" }
                            p { class: "text-muted-foreground text-xs",
                                "{PROMPT.team} · {PROMPT.model}"
                            }
                        }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| session.restart(),
                            label: "Replay the run",
                        }
                        MorphButton {
                            r#type: "button",
                            state: run_state_of(state.phase),
                            labels: run_labels(),
                            idle_icon: rsx! {
                                PlayIcon {}
                            },
                            variant: run_variant_of(state.phase),
                            onclick: move |_| session.act(EvalAction::Run),
                            class: pressed_solid_of(is_run_pressed),
                        }
                    }

                    Versions { state }

                    div { class: "flex flex-col gap-4 @4xl:flex-row @4xl:items-start @4xl:gap-5",
                        div { class: "flex min-w-0 flex-1 flex-col gap-3",
                            div { class: "flex flex-wrap items-center justify-between gap-2",
                                Segments {
                                    value: state.filter.value(),
                                    segments: filter_segments(),
                                    on_value_change: pick_filter,
                                    label: "Show cases",
                                    class: "w-full @sm:w-72",
                                }
                                span { class: "text-muted-foreground text-xs tabular-nums",
                                    "{shown_count} of {all_cases}"
                                }
                            }
                            CaseGrid {
                                state,
                                cases,
                                pressed,
                                on_open: open,
                                on_show_all: show_all,
                                on_verdict: decide,
                            }
                            div { class: "flex flex-wrap items-center justify-between gap-x-4 gap-y-2 px-1",
                                p { class: "text-muted-foreground min-w-0 text-[13px]",
                                    Swap { swap_key: ship_hint.clone(), "{ship_hint}" }
                                }
                                MorphButton {
                                    r#type: "button",
                                    size: ButtonSize::Lg,
                                    state: state.ship,
                                    labels: ship_labels(),
                                    idle_icon: rsx! {
                                        RocketIcon {}
                                    },
                                    variant: ship_variant_of(is_ready),
                                    disabled: !is_ready,
                                    onclick: move |_| session.act(EvalAction::Ship),
                                    class: pressed_solid_of(is_ship_pressed),
                                }
                            }
                        }

                        aside { aria_label: "Case", class: ASIDE,
                            AnimatedSize {
                                if has_no_open {
                                    Legend {}
                                }
                                // Keyed on the open case: another case fades
                                // in, a tick of the run leaves it in place.
                                for entry in open_case {
                                    div {
                                        key: "{entry.id}",
                                        class: "flex flex-col gap-3 transition-opacity duration-300 starting:opacity-0",
                                        div { class: "flex items-start justify-between gap-2",
                                            h2 { class: "text-sm leading-7 font-medium",
                                                "{entry.name}"
                                            }
                                            Button {
                                                r#type: "button",
                                                variant: ButtonVariant::Ghost,
                                                size: ButtonSize::IconSm,
                                                aria_label: "Close the case",
                                                onclick: move |_| session.act(EvalAction::Closed),
                                                class: "text-muted-foreground",
                                                XIcon {}
                                            }
                                        }
                                        CaseDetail {
                                            entry,
                                            state,
                                            pressed,
                                            on_verdict: decide,
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
