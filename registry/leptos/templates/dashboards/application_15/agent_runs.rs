use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::{cn, use_id};

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{AGENT, RUNS, RunId, RunSeed, RunStatus};
use super::session::{Decision, RunLive, Runs};

/// The words a run's status can read, as `Object.values(STATUS_WORD)`: the widest holds the
/// width. A run never fails here, but its word keeps its place in the list.
const STATUS_WORDS: [&str; 5] = ["Queued", "Running", "Waiting on you", "Done", "Failed"];

const STATUS_TONE: &str =
    "flex shrink-0 items-center gap-1.5 text-xs transition-colors duration-200";

const STATUS_DOT: &str = "size-1.5 shrink-0 rounded-full transition-colors duration-200";

fn status_word_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Queued => "Queued",
        RunStatus::Running => "Running",
        RunStatus::Waiting => "Waiting on you",
        RunStatus::Done => "Done",
    }
}

fn dot_tone_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Queued => "bg-muted-foreground/45",
        RunStatus::Running => "bg-info",
        RunStatus::Waiting => "bg-warning",
        RunStatus::Done => "bg-success",
    }
}

fn word_tone_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Queued => "text-muted-foreground",
        RunStatus::Running => "text-foreground",
        RunStatus::Waiting => "text-warning-foreground",
        RunStatus::Done => "text-muted-foreground",
    }
}

/// Only a run that is really running breathes.
fn pulse_of(status: RunStatus) -> &'static str {
    if status == RunStatus::Running {
        return "animate-pulse";
    }
    ""
}

fn status_words() -> Vec<String> {
    let words = STATUS_WORDS.map(String::from);
    Vec::from(words)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AgentStatus {
    WaitingOnYou,
    Working,
    Idle,
}

const AGENT_WORDS: [&str; 3] = ["Waiting on you", "Working", "Idle"];

fn agent_words() -> Vec<String> {
    let words = AGENT_WORDS.map(String::from);
    Vec::from(words)
}

fn has_status(runs: &Runs, status: RunStatus) -> bool {
    RUNS.iter().any(|seed| runs.of(seed.id).status == status)
}

fn agent_status_of(runs: &Runs) -> AgentStatus {
    if has_status(runs, RunStatus::Waiting) {
        return AgentStatus::WaitingOnYou;
    }
    if has_status(runs, RunStatus::Running) {
        return AgentStatus::Working;
    }
    AgentStatus::Idle
}

fn agent_word_of(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::WaitingOnYou => "Waiting on you",
        AgentStatus::Working => "Working",
        AgentStatus::Idle => "Idle",
    }
}

fn agent_dot_of(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::WaitingOnYou => "bg-warning",
        AgentStatus::Working => "bg-info",
        AgentStatus::Idle => "bg-success",
    }
}

fn agent_pulse_of(status: AgentStatus) -> &'static str {
    if status == AgentStatus::Working {
        return "animate-pulse";
    }
    ""
}

/// One run of the agent: its title and status, its last note, and the two buttons of a run that
/// waits on the person.
#[component]
fn RunRow(
    seed: &'static RunSeed,
    #[prop(into)] live: Signal<RunLive>,
    #[prop(into)] is_allow_pressed: Signal<bool>,
    on_decide: Callback<(RunId, Decision)>,
) -> impl IntoView {
    let id = seed.id;
    let request = seed.request.unwrap_or_default();
    let status = Memo::new(move |_| live.get().status);
    let note = Memo::new(move |_| live.get().note);
    let is_waiting = Memo::new(move |_| status.get() == RunStatus::Waiting);
    let shows_note = Memo::new(move |_| {
        let has_note = !note.get().is_empty();
        has_note && !is_waiting.get()
    });
    let word = Signal::derive(move || status_word_of(status.get()).to_string());
    let word_class = move || cn(&[STATUS_TONE, word_tone_of(status.get())]);
    let dot_class = move || {
        let current = status.get();
        cn(&[STATUS_DOT, dot_tone_of(current), pulse_of(current)])
    };
    // Drawn again for each note, so a new note fades in, as React's `key={live.note}` does.
    let note_line = move || {
        let is_shown = shows_note.get();
        let text = note.get();
        is_shown.then(|| {
            view! {
                <p class="text-muted-foreground text-xs transition-opacity duration-300 starting:opacity-0">
                    {text}
                </p>
            }
        })
    };
    let allow = move |_: ev::MouseEvent| on_decide.run((id, Decision::Approved));
    let deny = move |_: ev::MouseEvent| on_decide.run((id, Decision::Denied));
    let allow_class = Signal::derive(move || pressed_solid_of(is_allow_pressed.get()).to_string());
    let allow_label = format!("Allow: {request}");
    let deny_label = format!("Deny: {request}");
    let request_row = move || {
        let allow_label = allow_label.clone();
        let deny_label = deny_label.clone();
        is_waiting.get().then(|| {
            view! {
                <div class="flex flex-wrap items-center gap-2 pt-1.5">
                    <span class="text-foreground/85 min-w-0 flex-1 text-xs">{request}</span>
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        attr:aria-label=allow_label
                        on_click=allow
                        class=allow_class
                    >
                        "Allow"
                    </Button>
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Outline
                        attr:aria-label=deny_label
                        on_click=deny
                    >
                        "Deny"
                    </Button>
                </div>
            }
        })
    };
    view! {
        <div data-run=id.value() tabindex="-1" class="flex flex-col gap-0.5 px-2 py-2 outline-none">
            <p class="flex items-baseline gap-3">
                <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{seed.title}</span>
                <span class=word_class>
                    <span aria-hidden="true" class=dot_class></span>
                    <WordRoll text=word labels=status_words() />
                </span>
            </p>
            {note_line}
            {request_row}
        </div>
    }
}

/// The agent's card: its name and state, and its recent runs, one of which waits for the
/// person's answer.
#[component]
pub fn AgentRuns(
    #[prop(into)] runs: Signal<Runs>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_decide: Callback<(RunId, Decision)>,
) -> impl IntoView {
    let title_id = use_id();
    let heading_id = title_id.clone();
    let status = Memo::new(move |_| runs.with(agent_status_of));
    let status_word = Signal::derive(move || agent_word_of(status.get()).to_string());
    let dot_class = move || {
        let current = status.get();
        cn(&[STATUS_DOT, agent_dot_of(current), agent_pulse_of(current)])
    };
    let is_allow_pressed = Signal::derive(move || pressed.get() == Some("allow"));
    let rows = move || {
        RUNS.iter()
            .map(|seed| {
                let live = Signal::derive(move || runs.with(|all| all.of(seed.id)));
                view! {
                    <li>
                        <RunRow
                            seed=seed
                            live=live
                            is_allow_pressed=is_allow_pressed
                            on_decide=on_decide
                        />
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <section
            data-section="agent"
            aria-labelledby=title_id
            class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex scroll-mt-4 flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <header class="flex items-center gap-2.5">
                <MeshTile seed=AGENT.name color=series_color_of(AGENT.series) size=MeshTileSize::Lg />
                <div class="flex min-w-0 flex-col leading-tight">
                    <h2 id=heading_id class="truncate text-sm font-medium">
                        {AGENT.name}
                    </h2>
                    <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                        <span aria-hidden="true" class=dot_class></span>
                        <WordRoll text=status_word labels=agent_words() />
                    </p>
                </div>
            </header>
            <AnimatedSize>
                <ul aria-label="Recent runs" class="-mx-2 flex flex-col">
                    {rows}
                </ul>
            </AnimatedSize>
        </section>
    }
}
