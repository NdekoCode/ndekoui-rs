pub mod comment_composer;
pub mod conversation_pane;
pub mod data;
pub mod motion_parts;
pub mod subtask_panel;
pub mod work_glyphs;
pub mod work_model;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronRightIcon;

use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use self::conversation_pane::{ConversationPane, Typing};
use self::data::{
    Person, Subtask, TASK, TaskComment, first_comments, first_events, first_subtasks, later_replies,
};
use self::motion_parts::RollingCount;
use self::subtask_panel::SubtaskPanel;
use self::work_glyphs::{PeopleStack, ProgressRing, StatusGlyph, status_name_of};
use self::work_model::{
    WorkState, added_subtask, done_count_of, due_label_of, next_seq, person_of, posted_comment,
    toggled_subtask, with_comment,
};

const TASK_PANE: &str = "task";

const CONVERSATION_PANE: &str = "conversation";

const TYPING_STARTS_AFTER_MS: u64 = 900;

const TYPING_LASTS_MS: u64 = 2600;

const CONVERSATION: &str = "max-lg:min-h-[28rem] lg:sticky lg:top-8 lg:h-[calc(100svh-4rem)]";

fn first_state() -> WorkState {
    WorkState {
        subtasks: first_subtasks(),
        comments: first_comments(),
        events: first_events(),
    }
}

fn is_pane(value: &str) -> bool {
    let is_task = value == TASK_PANE;
    let is_conversation = value == CONVERSATION_PANE;
    is_task || is_conversation
}

fn assignees_of() -> Vec<Person> {
    let people = TASK.assignee_ids.iter().map(|id| person_of(id));
    people.collect()
}

fn assignee_names_of(people: &[Person]) -> String {
    let names = people.iter().map(|person| person.first_name);
    let first_names: Vec<&str> = names.collect();
    first_names.join(" and ")
}

/// Below the large screen, only the part the switch picks shows.
fn main_class_of(pane: &str) -> String {
    if pane != TASK_PANE {
        return cn(&["min-w-0", "max-lg:hidden"]);
    }
    cn(&["min-w-0"])
}

fn conversation_class_of(pane: &str) -> String {
    if pane != CONVERSATION_PANE {
        return cn(&[CONVERSATION, "max-lg:hidden"]);
    }
    cn(&[CONVERSATION])
}

/// The status, the people and the due date, one per line.
#[component]
fn FactsLine() -> Element {
    let people = assignees_of();
    let assignee_names = assignee_names_of(&people);
    let status_name = status_name_of(TASK.status);
    let due_label = due_label_of(TASK.due);
    rsx! {
        dl { class: "mt-4 grid grid-cols-[6.5rem_minmax(0,1fr)] gap-x-3 gap-y-2.5 text-[13px]",
            dt { class: "text-muted-foreground", "Status" }
            dd { class: "flex items-center gap-1.5",
                StatusGlyph { status: TASK.status }
                "{status_name}"
            }
            dt { class: "text-muted-foreground", "Assignees" }
            dd { class: "flex min-w-0 items-center gap-2",
                PeopleStack { people }
                span { class: "truncate", "{assignee_names}" }
            }
            dt { class: "text-muted-foreground", "Due" }
            dd { class: "tabular-nums", "{due_label}" }
        }
    }
}

/// The sub-tasks under their heading, with how many are done.
#[component]
fn SubtaskSection(
    subtasks: Vec<Subtask>,
    on_toggle: EventHandler<String>,
    on_add: EventHandler<String>,
) -> Element {
    let done_count = done_count_of(&subtasks);
    let total = subtasks.len();
    rsx! {
        section { aria_label: "Sub-tasks", class: "mt-8",
            div { class: "flex items-center gap-2 px-2",
                h2 { class: "text-sm font-medium", "Sub-tasks" }
                span { class: "text-muted-foreground flex items-center gap-1.5 text-xs font-medium",
                    ProgressRing { done: done_count, total }
                    span { aria_hidden: "true", class: "flex tabular-nums",
                        RollingCount { value: done_count }
                        "/"
                        RollingCount { value: total }
                    }
                    span { class: "sr-only", "{done_count} of {total} done" }
                }
            }
            div { class: "mt-2",
                SubtaskPanel { subtasks, on_toggle, on_add }
            }
        }
    }
}

/// Someone answers after a while: their typing row shows first, then turns
/// into the reply.
fn answer(
    timeouts: Timeouts,
    mut work: Signal<WorkState>,
    mut typing: Signal<Option<Typing>>,
    reply: TaskComment,
    reply_index: usize,
) {
    let typing_id = format!("reply-{reply_index}");
    let shown = Typing {
        id: typing_id.clone(),
        author_id: reply.author_id,
    };
    let start_typing = move || {
        typing.set(Some(shown));
        let arrive = move || {
            let arrived = TaskComment {
                id: typing_id,
                seq: next_seq(),
                ..reply
            };
            typing.set(None);
            let next = with_comment(&work.peek(), arrived);
            work.set(next);
        };
        timeouts.schedule(arrive, TYPING_LASTS_MS);
    };
    timeouts.schedule(start_typing, TYPING_STARTS_AFTER_MS);
}

/// A task on a wide page: its facts, description and sub-tasks beside the
/// conversation, where teammates answer a comment; a switch picks one of
/// the two on smaller screens.
#[component]
pub fn TaskDetail04() -> Element {
    let mut work = use_signal(first_state);
    let typing = use_signal(|| None::<Typing>);
    let mut replies_used = use_signal(|| 0usize);
    let mut pane = use_signal(|| TASK_PANE.to_string());
    let timeouts = use_timeouts();
    let current = work();
    let comment_count = current.comments.len();
    let shown_pane = pane();
    let main_class = main_class_of(&shown_pane);
    let conversation_class = conversation_class_of(&shown_pane);
    let change = move |next: String| {
        if is_pane(&next) {
            pane.set(next);
        }
    };
    let toggle = move |subtask_id: String| {
        let next = toggled_subtask(&work.peek(), &subtask_id);
        work.set(next);
    };
    let add = move |title: String| {
        let next = added_subtask(&work.peek(), &title);
        work.set(next);
    };
    let post = move |body: String| {
        let next = posted_comment(&work.peek(), &body);
        work.set(next);
        let used = *replies_used.peek();
        let replies = later_replies();
        let found = replies.get(used);
        let Some(reply) = found.cloned() else {
            return;
        };
        replies_used.set(used + 1);
        answer(timeouts, work, typing, reply, used);
    };
    rsx! {
        div { class: "bg-background text-foreground min-h-svh px-4 py-6 sm:px-8 lg:py-8",
            div { class: "mx-auto max-w-6xl",
                Tabs {
                    value: shown_pane,
                    on_value_change: change,
                    class: "mb-5 lg:hidden",
                    TabsList {
                        variant: TabsListVariant::Segmented,
                        aria_label: "Part of the task to show",
                        TabsTab { value: TASK_PANE, "Task" }
                        TabsTab { value: CONVERSATION_PANE,
                            "Conversation"
                            RollingCount {
                                value: comment_count,
                                class: "text-muted-foreground text-xs",
                            }
                        }
                    }
                }
                div { class: "grid gap-8 lg:grid-cols-[minmax(0,1fr)_24rem] lg:items-start",
                    main { class: main_class,
                        nav {
                            aria_label: "Breadcrumb",
                            class: "text-muted-foreground flex items-center gap-1 text-xs",
                            span { "{TASK.project}" }
                            ChevronRightIcon { class: "size-3" }
                            span { class: "tabular-nums", "{TASK.key}" }
                        }
                        h1 { class: "mt-2 text-xl font-semibold text-balance sm:text-2xl",
                            "{TASK.title}"
                        }
                        FactsLine {}
                        section { aria_label: "Description", class: "mt-8",
                            h2 { class: "text-sm font-medium", "Description" }
                            p { class: "mt-2 text-[13px] leading-relaxed", "{TASK.description}" }
                        }
                        SubtaskSection {
                            subtasks: current.subtasks.clone(),
                            on_toggle: toggle,
                            on_add: add,
                        }
                    }
                    ConversationPane {
                        comments: current.comments.clone(),
                        events: current.events.clone(),
                        typing: typing(),
                        on_post: post,
                        class: conversation_class,
                    }
                }
            }
        }
    }
}
