pub mod activity_panel;
pub mod comment_composer;
pub mod comment_panel;
pub mod data;
pub mod motion_parts;
pub mod subtask_panel;
pub mod work_glyphs;
pub mod work_model;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronRightIcon;
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

use self::activity_panel::ActivityPanel;
use self::comment_composer::CommentComposer;
use self::comment_panel::CommentPanel;
use self::data::{Person, TASK, first_comments, first_events, first_subtasks};
use self::motion_parts::{RollingCount, height_presence_of};
use self::subtask_panel::SubtaskPanel;
use self::work_glyphs::{PeopleStack, ProgressRing, StatusGlyph, status_name_of};
use self::work_model::{
    WorkState, added_subtask, done_count_of, due_label_of, person_of, posted_comment,
    toggled_subtask,
};

const SUBTASKS_TAB: &str = "subtasks";

const COMMENTS_TAB: &str = "comments";

const ACTIVITY_TAB: &str = "activity";

fn first_state() -> WorkState {
    WorkState {
        subtasks: first_subtasks(),
        comments: first_comments(),
        events: first_events(),
    }
}

fn is_work_tab(value: &str) -> bool {
    let is_subtasks = value == SUBTASKS_TAB;
    let is_comments = value == COMMENTS_TAB;
    let is_activity = value == ACTIVITY_TAB;
    is_subtasks || is_comments || is_activity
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

/// Where the task sits, its title, status, people, due date and what it
/// is about.
#[component]
fn TaskHeader() -> Element {
    let people = assignees_of();
    let assignee_names = assignee_names_of(&people);
    let status_name = status_name_of(TASK.status);
    let due_label = due_label_of(TASK.due);
    rsx! {
        header {
            nav {
                aria_label: "Breadcrumb",
                class: "text-muted-foreground flex items-center gap-1 text-xs",
                span { "{TASK.project}" }
                ChevronRightIcon { class: "size-3" }
                span { class: "tabular-nums", "{TASK.key}" }
            }
            h1 { class: "mt-2 text-xl font-semibold text-balance sm:text-2xl", "{TASK.title}" }
            div { class: "text-muted-foreground mt-3 flex flex-wrap items-center gap-x-4 gap-y-2 text-[13px]",
                span { class: "text-foreground inline-flex items-center gap-1.5",
                    StatusGlyph { status: TASK.status }
                    "{status_name}"
                }
                span { class: "inline-flex items-center gap-2",
                    PeopleStack { people }
                    "{assignee_names}"
                }
                span { class: "tabular-nums", "{due_label}" }
            }
            p { class: "mt-4 text-[13px] leading-relaxed", "{TASK.description}" }
        }
    }
}

/// A task opened on its own page: its facts above, and its sub-tasks,
/// comments and activity behind a segmented switch; the comment field
/// opens under the comments only.
#[component]
pub fn TaskDetail03() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut work = use_signal(first_state);
    let mut tab = use_signal(|| SUBTASKS_TAB.to_string());
    let current = work();
    let done_count = done_count_of(&current.subtasks);
    let total = current.subtasks.len();
    let comment_count = current.comments.len();
    let event_count = current.events.len();
    let shown_tab = tab();
    let is_comments_tab = shown_tab == COMMENTS_TAB;
    let composer_motion = height_presence_of(should_reduce_motion());
    let composer = use_presence(is_comments_tab, composer_motion);
    let change = move |next: String| {
        if is_work_tab(&next) {
            tab.set(next);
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
    };
    rsx! {
        div { class: "bg-background text-foreground min-h-svh px-4 py-6 sm:px-8 sm:py-10",
            div { class: "mx-auto max-w-2xl",
                TaskHeader {}
                div { class: "bg-card hairline-ring ring-border mt-6 rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                    Tabs {
                        value: shown_tab,
                        on_value_change: change,
                        class: "gap-0",
                        div { class: "px-3 pt-3 sm:px-4 sm:pt-4",
                            TabsList {
                                variant: TabsListVariant::Segmented,
                                aria_label: "Work on this task",
                                class: "max-w-full",
                                TabsTab { value: SUBTASKS_TAB,
                                    span { class: "hidden sm:inline-flex",
                                        ProgressRing { done: done_count, total }
                                    }
                                    "Sub-tasks"
                                    span { class: "text-muted-foreground flex text-xs tabular-nums",
                                        RollingCount { value: done_count }
                                        "/"
                                        RollingCount { value: total }
                                    }
                                }
                                TabsTab { value: COMMENTS_TAB,
                                    "Comments"
                                    RollingCount {
                                        value: comment_count,
                                        class: "text-muted-foreground text-xs",
                                    }
                                }
                                TabsTab { value: ACTIVITY_TAB,
                                    "Activity"
                                    RollingCount {
                                        value: event_count,
                                        class: "text-muted-foreground text-xs",
                                    }
                                }
                            }
                        }
                        AnimatedSize {
                            div { class: "px-3 py-3 sm:px-4",
                                TabsPanel { value: SUBTASKS_TAB,
                                    SubtaskPanel {
                                        subtasks: current.subtasks.clone(),
                                        on_toggle: toggle,
                                        on_add: add,
                                    }
                                }
                                TabsPanel { value: COMMENTS_TAB,
                                    CommentPanel { comments: current.comments.clone() }
                                }
                                TabsPanel { value: ACTIVITY_TAB,
                                    ActivityPanel { events: current.events.clone() }
                                }
                            }
                        }
                        if composer.is_mounted() {
                            div {
                                class: "overflow-hidden",
                                style: composer.style(),
                                "data-ndekoui-presence": composer.mark(),
                                onmounted: move |event| composer.on_mounted(event),
                                CommentComposer {
                                    on_submit: post,
                                    class: "px-3 pb-3 sm:px-4 sm:pb-4",
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
