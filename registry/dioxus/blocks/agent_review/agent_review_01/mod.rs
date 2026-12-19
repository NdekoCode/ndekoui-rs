pub mod checks;
pub mod data;
pub mod session;
pub mod timeline;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{GitBranchIcon, GitMergeIcon};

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
    IssueStatus, LOOP_AFTER_MS, PlanStatus, TaskAction, all_checks_passed, initial, reducer,
    resting, script,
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
fn StatusChip(status: IssueStatus) -> Element {
    let color = status_color_of(status);
    let text = status_word_of(status);
    let labels = STATUS_LABELS.map(String::from).to_vec();

    rsx! {
        Chip { color, class: "transition-colors duration-300",
            WordRoll { text, labels }
        }
    }
}

#[component]
fn PropertyRow(label: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "flex min-h-8 items-center gap-3 text-[13px]",
            dt { class: "text-muted-foreground w-20 shrink-0", "{label}" }
            dd { class: "flex min-w-0 flex-1 items-center gap-2", {children} }
        }
    }
}

/// A task laid out like an issue: the status chip rolls from Planned to
/// Merged while the activity grows, one approval starts the work, a failed
/// check is re-run and Merge becomes Merging, then Merged.
#[component]
pub fn AgentReview01() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let can_merge = all_checks_passed(&state.checks);
    let merge_hint = merge_hint_of(state.plan, can_merge, state.merge);
    let has_stopped = state.plan == PlanStatus::Changes;
    let is_over = session.is_finished() || has_stopped;
    let can_replay = is_over && !is_autoplaying;
    let has_activity = !state.events.is_empty();
    let branch_word = branch_word_of(state.is_branch_deleted);
    let status_word = status_word_of(state.status);
    let announcement = format!("{} is {status_word}. {merge_hint}", ISSUE.id);
    let message = spoken_unless(is_autoplaying, &announcement).to_string();
    let is_merge_pressed = pressed == Some("merge");
    let merge_class = pressed_solid_of(is_merge_pressed);

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full p-4 @3xl:p-8",
                div { class: "mx-auto flex max-w-5xl flex-col gap-6",
                    header { class: "flex flex-col gap-2",
                        div { class: "flex flex-wrap items-center gap-2",
                            span { class: "text-muted-foreground font-mono text-xs",
                                {ISSUE.id}
                            }
                            StatusChip { status: state.status }
                            span { class: "ms-auto",
                                ReplayButton {
                                    is_shown: can_replay,
                                    on_replay: move |_| session.restart(),
                                    label: "Replay the task",
                                }
                            }
                        }
                        h1 { class: "text-2xl font-semibold text-balance", {ISSUE.title} }
                    }

                    div { class: "flex flex-col gap-6 @3xl:flex-row @3xl:items-start",
                        main { class: "flex min-w-0 flex-1 flex-col gap-6",
                            section {
                                "aria-label": "Request",
                                class: "flex flex-col gap-1.5",
                                h2 { class: "text-muted-foreground text-xs", "Request" }
                                p { class: "text-sm leading-relaxed", {ISSUE.request} }
                            }
                            section { class: "flex flex-col gap-3",
                                h2 { class: "text-muted-foreground text-xs", "Activity" }
                                if !has_activity {
                                    p { class: "text-muted-foreground text-[13px]",
                                        "Nothing yet. Coder starts with a plan for you to approve."
                                    }
                                }
                                Timeline {
                                    events: state.events.clone(),
                                    plan: state.plan,
                                    pressed,
                                    on_decide: move |decision| session.act(TaskAction::PlanDecided(decision)),
                                }
                            }
                        }

                        aside { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-5 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl:w-80 @3xl:shrink-0",
                            dl { class: "flex flex-col",
                                PropertyRow { label: "Assignee",
                                    CoderTile {}
                                    {CODER.name}
                                }
                                PropertyRow { label: "Branch",
                                    GitBranchIcon { class: "text-muted-foreground size-3.5 shrink-0" }
                                    code { class: "min-w-0 truncate font-mono text-xs",
                                        {ISSUE.branch}
                                    }
                                }
                                PropertyRow { label: "State",
                                    Swap { swap_key: branch_word, "{branch_word}" }
                                    if state.is_branch_deleted {
                                        Button {
                                            r#type: "button",
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::Sm,
                                            onclick: move |_| session.act(TaskAction::Branch(false)),
                                            class: "text-primary-ink -my-1 transition-opacity duration-300 starting:opacity-0",
                                            "Restore"
                                        }
                                    }
                                }
                            }

                            ChecksBox { checks: state.checks }

                            div { class: "flex flex-col gap-2",
                                MorphButton {
                                    r#type: "button",
                                    size: ButtonSize::Lg,
                                    state: state.merge,
                                    labels: MorphLabels::new("Merge pull request", "Merging", "Merged"),
                                    idle_icon: rsx! {
                                        GitMergeIcon {}
                                    },
                                    disabled: !can_merge,
                                    onclick: move |_| session.act(TaskAction::Merge),
                                    class: merge_class,
                                }
                                p { class: "text-muted-foreground text-center text-xs",
                                    Swap { swap_key: merge_hint, "{merge_hint}" }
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
