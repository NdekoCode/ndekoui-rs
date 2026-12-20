use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::CallStatus;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::replay_button::ReplayButton;

use super::data::{REPOSITORY, StepId};
use super::session::{CodingState, Stage};

/// The words of each working step, then of each stage, in the order the
/// roll reads them.
const STATUS_WORDS: [&str; 12] = [
    "Reading the code",
    "Reproducing the bug",
    "Writing the fix",
    "Running the tests",
    "Checking the page",
    "Ready",
    "Working",
    "Answering",
    "Waiting on you",
    "Opening the pull request",
    "Done",
    "Done",
];

const DOT: &str = "size-1.5 shrink-0 rounded-full transition-colors duration-200";

fn working_word_of(id: StepId) -> &'static str {
    match id {
        StepId::Read => "Reading the code",
        StepId::Reproduce => "Reproducing the bug",
        StepId::Edit => "Writing the fix",
        StepId::Verify => "Running the tests",
        StepId::Preview => "Checking the page",
    }
}

fn stage_word_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Idle => "Ready",
        Stage::Working => "Working",
        Stage::Answering => "Answering",
        Stage::Asking => "Waiting on you",
        Stage::Opening => "Opening the pull request",
        Stage::Opened => "Done",
        Stage::Declined => "Done",
    }
}

fn status_dot_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Idle => "bg-muted-foreground/45",
        Stage::Working => "bg-info",
        Stage::Answering => "bg-info",
        Stage::Asking => "bg-warning",
        Stage::Opening => "bg-info",
        Stage::Opened => "bg-success",
        Stage::Declined => "bg-success",
    }
}

fn status_words() -> Vec<String> {
    let words = STATUS_WORDS.map(String::from);
    Vec::from(words)
}

fn status_of(state: &CodingState) -> &'static str {
    if state.stage != Stage::Working {
        return stage_word_of(state.stage);
    }
    let running = state
        .steps
        .iter()
        .find(|run| run.status == CallStatus::Running);
    let Some(running) = running else {
        return stage_word_of(Stage::Working);
    };
    working_word_of(running.id)
}

/// Only a stage where the agent is busy breathes.
fn pulse_of(stage: Stage) -> &'static str {
    let is_working = stage == Stage::Working;
    let is_answering = stage == Stage::Answering;
    let is_opening = stage == Stage::Opening;
    let is_live = is_working || is_answering || is_opening;
    if is_live {
        return "animate-pulse";
    }
    ""
}

/// The repository, what the agent is doing now, Replay, and on a narrow
/// page the button that opens the diff and the tests.
#[component]
pub fn AppHeader(
    #[prop(into)] state: Signal<CodingState>,
    #[prop(into)] can_replay: Signal<bool>,
    on_replay: Callback<()>,
    on_open_work: Callback<()>,
) -> impl IntoView {
    let stage = Memo::new(move |_| state.with(|state| state.stage));
    let status = Signal::derive(move || {
        let word = state.with(status_of);
        word.to_string()
    });
    let dot_class = move || {
        let current = stage.get();
        cn(&[DOT, status_dot_of(current), pulse_of(current)])
    };

    view! {
        <header class="flex shrink-0 flex-wrap items-center gap-x-3 gap-y-2 px-4 py-2.5">
            <div class="flex min-w-40 flex-1 items-center gap-2.5">
                <CompanyMark seed=REPOSITORY.owner size=CompanyMarkSize::Lg />
                <div class="flex min-w-0 flex-col leading-tight">
                    <h1 class="truncate text-sm font-medium">
                        {REPOSITORY.owner}
                        <span class="text-muted-foreground font-normal">
                            " " "/ " {REPOSITORY.name}
                        </span>
                    </h1>
                    <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                        <span aria-hidden="true" class=dot_class></span>
                        <WordRoll text=status labels=status_words() />
                    </p>
                </div>
            </div>
            <div class="flex items-center gap-2">
                <ReplayButton is_shown=can_replay on_replay=on_replay label="Replay" />
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    attr:data-work-open="true"
                    attr:aria-haspopup="dialog"
                    on_click=move |_| on_open_work.run(())
                    class="@3xl:hidden"
                >
                    "Diff and tests"
                </Button>
            </div>
        </header>
    }
}
