pub mod checks;
pub mod data;
pub mod session;
pub mod timeline;

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{GitBranchIcon, GitMergeIcon};

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chip::Chip;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;

use self::checks::ChecksBox;
use self::data::{CODER, ISSUE};
use self::session::{
    IssueStatus, LOOP_AFTER_MS, PlanDecision, PlanStatus, TaskAction, all_checks_passed, initial,
    reducer, resting, script,
};
use self::timeline::{CoderTile, Timeline};

/// Every word the status chip can show, so its width holds.
const STATUS_LABELS: [&str; 4] = ["Planned", "In progress", "In review", "Merged"];

fn status_word_of(status: IssueStatus) -> &'static str {
    match status {
        IssueStatus::Planned => STATUS_LABELS[0],
        IssueStatus::Progress => STATUS_LABELS[1],
        IssueStatus::Review => STATUS_LABELS[2],
        IssueStatus::Merged => STATUS_LABELS[3],
    }
}

fn status_color_of(status: IssueStatus) -> &'static str {
    match status {
        IssueStatus::Planned => "var(--muted-foreground)",
        IssueStatus::Progress => "var(--info)",
        IssueStatus::Review => "var(--warning)",
        IssueStatus::Merged => "var(--success)",
    }
}

fn merge_hint_of(plan: PlanStatus, can_merge: bool, merge: MorphState) -> &'static str {
    if merge == MorphState::Done {
        return "Merged into main";
    }
    if plan == PlanStatus::Pending {
        return "Starts with your approval of the plan";
    }
    if plan == PlanStatus::Changes {
        return "Stopped: the plan needs a new brief";
    }
    if can_merge {
        return "Every check passed";
    }
    "Available once every check passes"
}

fn branch_word_of(is_deleted: bool) -> &'static str {
    if is_deleted {
        return "Deleted";
    }
    "Open"
}

#[component]
fn StatusChip(status: Signal<IssueStatus>) -> impl IntoView {
    let color = Signal::derive(move || status_color_of(status.get()).to_string());
    let text = Signal::derive(move || status_word_of(status.get()).to_string());
    let labels = STATUS_LABELS.map(String::from).to_vec();

    view! {
        <Chip color=color class="transition-colors duration-300">
            <WordRoll text=text labels=labels />
        </Chip>
    }
}

#[component]
fn PropertyRow(label: &'static str, children: Children) -> impl IntoView {
    view! {
        <div class="flex min-h-8 items-center gap-3 text-[13px]">
            <dt class="text-muted-foreground w-20 shrink-0">{label}</dt>
            <dd class="flex min-w-0 flex-1 items-center gap-2">{children()}</dd>
        </div>
    }
}

/// A task laid out like an issue: the status chip rolls from Planned to
/// Merged while the activity grows, one approval starts the work, a failed
/// check is re-run and Merge becomes Merging, then Merged.
#[component]
pub fn AgentReview01() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let can_merge = Signal::derive(move || state.with(|state| all_checks_passed(&state.checks)));
    let cannot_merge = Signal::derive(move || !can_merge.get());
    let merge_hint = Signal::derive(move || {
        let can_merge = can_merge.get();
        state.with(|state| merge_hint_of(state.plan, can_merge, state.merge))
    });
    let merge_hint_key = Signal::derive(move || merge_hint.get().to_string());
    let can_replay = Signal::derive(move || {
        let has_stopped = state.with(|state| state.plan == PlanStatus::Changes);
        let is_over = is_finished.get() || has_stopped;
        is_over && !is_autoplaying.get()
    });
    let has_no_activity = move || state.with(|state| state.events.is_empty());
    let is_branch_deleted = move || state.with(|state| state.is_branch_deleted);
    let branch_word = Signal::derive(move || branch_word_of(is_branch_deleted()).to_string());
    let status = Signal::derive(move || state.with(|state| state.status));
    let events = Signal::derive(move || state.with(|state| state.events.clone()));
    let plan = Signal::derive(move || state.with(|state| state.plan));
    let checks = Signal::derive(move || state.with(|state| state.checks));
    let merge_state = Signal::derive(move || state.with(|state| state.merge));
    let merge_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("merge");
        pressed_solid_of(is_pressed).to_string()
    });
    let message = Signal::derive(move || {
        let word = status_word_of(status.get());
        let hint = merge_hint.get();
        let announcement = format!("{} is {word}. {hint}", ISSUE.id);
        let message = spoken_unless(is_autoplaying.get(), &announcement);
        message.to_string()
    });
    let decide =
        Callback::new(move |decision: PlanDecision| act.run(TaskAction::PlanDecided(decision)));

    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=session.node_ref
                class="bg-background text-foreground @container min-h-dvh w-full p-4 @3xl:p-8"
            >
                <div class="mx-auto flex max-w-5xl flex-col gap-6">
                    <header class="flex flex-col gap-2">
                        <div class="flex flex-wrap items-center gap-2">
                            <span class="text-muted-foreground font-mono text-xs">{ISSUE.id}</span>
                            <StatusChip status=status />
                            <span class="ms-auto">
                                <ReplayButton
                                    is_shown=can_replay
                                    on_replay=session.restart
                                    label="Replay the task"
                                />
                            </span>
                        </div>
                        <h1 class="text-2xl font-semibold text-balance">{ISSUE.title}</h1>
                    </header>

                    <div class="flex flex-col gap-6 @3xl:flex-row @3xl:items-start">
                        <main class="flex min-w-0 flex-1 flex-col gap-6">
                            <section aria-label="Request" class="flex flex-col gap-1.5">
                                <h2 class="text-muted-foreground text-xs">"Request"</h2>
                                <p class="text-sm leading-relaxed">{ISSUE.request}</p>
                            </section>
                            <section class="flex flex-col gap-3">
                                <h2 class="text-muted-foreground text-xs">"Activity"</h2>
                                <Show when=has_no_activity>
                                    <p class="text-muted-foreground text-[13px]">
                                        "Nothing yet. Coder starts with a plan for you to approve."
                                    </p>
                                </Show>
                                <Timeline
                                    events=events
                                    plan=plan
                                    pressed=pressed
                                    on_decide=decide
                                />
                            </section>
                        </main>

                        <aside class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-5 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl:w-80 @3xl:shrink-0">
                            <dl class="flex flex-col">
                                <PropertyRow label="Assignee">
                                    <CoderTile />
                                    {CODER.name}
                                </PropertyRow>
                                <PropertyRow label="Branch">
                                    <GitBranchIcon class="text-muted-foreground size-3.5 shrink-0" />
                                    <code class="min-w-0 truncate font-mono text-xs">
                                        {ISSUE.branch}
                                    </code>
                                </PropertyRow>
                                <PropertyRow label="State">
                                    <Swap swap_key=branch_word>{move || branch_word.get()}</Swap>
                                    <Show when=is_branch_deleted>
                                        <Button
                                            r#type="button"
                                            variant=ButtonVariant::Ghost
                                            size=ButtonSize::Sm
                                            on_click=move |_| act.run(TaskAction::Branch(false))
                                            class="text-primary-ink -my-1 transition-opacity duration-300 starting:opacity-0"
                                        >
                                            "Restore"
                                        </Button>
                                    </Show>
                                </PropertyRow>
                            </dl>

                            <ChecksBox checks=checks />

                            <div class="flex flex-col gap-2">
                                <MorphButton
                                    r#type="button"
                                    size=ButtonSize::Lg
                                    state=merge_state
                                    labels=MorphLabels::new("Merge pull request", "Merging", "Merged")
                                    idle_icon=|| view! { <GitMergeIcon /> }
                                    disabled=cannot_merge
                                    on_click=move |_| act.run(TaskAction::Merge)
                                    class=merge_class
                                />
                                <p class="text-muted-foreground text-center text-xs">
                                    <Swap swap_key=merge_hint_key>{move || merge_hint.get()}</Swap>
                                </p>
                            </div>
                        </aside>
                    </div>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
    .into_any()
}
