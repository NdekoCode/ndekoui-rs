pub mod case_detail;
pub mod case_grid;
pub mod cells;
pub mod data;
pub mod session;
pub mod versions;

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{PlayIcon, RocketIcon, XIcon};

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
fn Legend() -> impl IntoView {
    let rows = move || {
        let rows = LEGEND.iter();
        let rows = rows.map(|&(status, meaning)| {
            view! {
                <li class="flex min-h-9 items-center gap-2.5 text-[13px]">
                    <StatusCell status=status size=CellSize::Sm />
                    <span class="w-16 shrink-0 font-medium">{cell_word_of(status)}</span>
                    <span class="text-muted-foreground min-w-0">{meaning}</span>
                </li>
            }
        });
        rows.collect_view()
    };

    view! {
        <div class="flex flex-col gap-3">
            <div class="flex flex-col gap-1">
                <h2 class="text-sm font-medium">"Pick a case to read both replies"</h2>
                <p class="text-muted-foreground text-[13px]">
                    "A regression opens with the part that fails marked, and waits for your decision."
                </p>
            </div>
            <ul class="flex flex-col">{rows}</ul>
        </div>
    }
}

/// A prompt's eval run: the candidate version runs the suite against
/// production, each regression waits for a person's decision, then the
/// candidate ships.
#[component]
pub fn AgentOps02() -> impl IntoView {
    let session = use_session::<Div, _, _>(session());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let cases = Memo::new(move |_| cases_of(&state.get()));
    let is_ready = Memo::new(move |_| can_ship(&state.get()));
    let ship_hint = Memo::new(move |_| ship_hint_of(&state.get()));
    let message = Signal::derive(move || {
        let hint = ship_hint.get();
        spoken_unless(is_autoplaying.get(), &hint).to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let shown_word = move || {
        let count = cases.with(Vec::len);
        let all_cases = cases_word_of(CASE_COUNT);
        format!("{count} of {all_cases}")
    };
    let open_id = Memo::new(move |_| state.get().open_id);
    let has_no_open = move || open_id.get().is_none();
    let phase = Memo::new(move |_| state.get().phase);
    let run_state = Signal::derive(move || run_state_of(phase.get()));
    let run_variant = Signal::derive(move || run_variant_of(phase.get()));
    let run_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("run");
        pressed_solid_of(is_pressed).to_string()
    });
    let ship_state = Signal::derive(move || state.get().ship);
    let ship_variant = Signal::derive(move || ship_variant_of(is_ready.get()));
    let cannot_ship = Signal::derive(move || !is_ready.get());
    let ship_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("ship");
        pressed_solid_of(is_pressed).to_string()
    });
    let filter_value = Signal::derive(move || state.get().filter.value().to_string());
    let pick_filter = Callback::new(move |value: String| {
        let filter = filter_of(&value);
        act.run(EvalAction::Filter(filter));
    });
    let open = Callback::new(move |id: &'static str| act.run(EvalAction::Opened(id)));
    let show_all = Callback::new(move |_: ()| act.run(EvalAction::Filter(Filter::All)));
    let decide = Callback::new(move |(id, verdict): (&'static str, Verdict)| {
        act.run(EvalAction::Verdict(id, verdict));
    });
    // Keyed on the open case: another case fades in, a tick of the run
    // leaves it in place.
    let open_detail = move || {
        let id = open_id.get()?;
        let entry = case_of(id);
        let detail = view! {
            <div class="flex flex-col gap-3 transition-opacity duration-300 starting:opacity-0">
                <div class="flex items-start justify-between gap-2">
                    <h2 class="text-sm leading-7 font-medium">{entry.name}</h2>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label="Close the case"
                        on_click=move |_| act.run(EvalAction::Closed)
                        class="text-muted-foreground"
                    >
                        <XIcon />
                    </Button>
                </div>
                <CaseDetail entry=entry state=state pressed=pressed on_verdict=decide />
            </div>
        };
        Some(detail)
    };

    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=session.node_ref
                class="bg-background text-foreground @container min-h-dvh w-full"
            >
                <div class="mx-auto flex max-w-6xl flex-col gap-4 p-4 @3xl:gap-5 @3xl:p-8">
                    <header class="flex flex-wrap items-center gap-x-3 gap-y-2">
                        <BrandTile brand=PROMPT.brand size=BrandTileSize::Lg title=PROMPT.model />
                        <div class="flex min-w-40 flex-1 flex-col leading-tight">
                            <h1 class="text-lg font-semibold text-balance">{PROMPT.name}</h1>
                            <p class="text-muted-foreground text-xs">
                                {PROMPT.team} " · " {PROMPT.model}
                            </p>
                        </div>
                        <ReplayButton
                            is_shown=can_replay
                            on_replay=session.restart
                            label="Replay the run"
                        />
                        <MorphButton
                            r#type="button"
                            state=run_state
                            labels=run_labels()
                            idle_icon=|| view! { <PlayIcon /> }
                            variant=run_variant
                            on_click=move |_| act.run(EvalAction::Run)
                            class=run_class
                        />
                    </header>

                    <Versions state=state />

                    <div class="flex flex-col gap-4 @4xl:flex-row @4xl:items-start @4xl:gap-5">
                        <div class="flex min-w-0 flex-1 flex-col gap-3">
                            <div class="flex flex-wrap items-center justify-between gap-2">
                                <Segments
                                    value=filter_value
                                    segments=filter_segments()
                                    on_value_change=pick_filter
                                    label="Show cases"
                                    class="w-full @sm:w-72"
                                />
                                <span class="text-muted-foreground text-xs tabular-nums">
                                    {shown_word}
                                </span>
                            </div>
                            <CaseGrid
                                state=state
                                cases=cases
                                pressed=pressed
                                on_open=open
                                on_show_all=show_all
                                on_verdict=decide
                            />
                            <div class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 px-1">
                                <p class="text-muted-foreground min-w-0 text-[13px]">
                                    <Swap swap_key=ship_hint>{move || ship_hint.get()}</Swap>
                                </p>
                                <MorphButton
                                    r#type="button"
                                    size=ButtonSize::Lg
                                    state=ship_state
                                    labels=ship_labels()
                                    idle_icon=|| view! { <RocketIcon /> }
                                    variant=ship_variant
                                    disabled=cannot_ship
                                    on_click=move |_| act.run(EvalAction::Ship)
                                    class=ship_class
                                />
                            </div>
                        </div>

                        <aside aria-label="Case" class=ASIDE>
                            <AnimatedSize>
                                <Show when=has_no_open>
                                    <Legend />
                                </Show>
                                {open_detail}
                            </AnimatedSize>
                        </aside>
                    </div>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
