pub mod activity_panel;
pub mod comment_composer;
pub mod comment_panel;
pub mod data;
pub mod motion_parts;
pub mod subtask_panel;
pub mod work_glyphs;
pub mod work_model;

use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronRightIcon;
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::use_prefers_reduced_motion;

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
fn TaskHeader() -> impl IntoView {
    let people = assignees_of();
    let assignee_names = assignee_names_of(&people);
    view! {
        <header>
            <nav aria-label="Breadcrumb" class="text-muted-foreground flex items-center gap-1 text-xs">
                <span>{TASK.project}</span>
                <ChevronRightIcon class="size-3" />
                <span class="tabular-nums">{TASK.key}</span>
            </nav>
            <h1 class="mt-2 text-xl font-semibold text-balance sm:text-2xl">{TASK.title}</h1>
            <div class="text-muted-foreground mt-3 flex flex-wrap items-center gap-x-4 gap-y-2 text-[13px]">
                <span class="text-foreground inline-flex items-center gap-1.5">
                    <StatusGlyph status=TASK.status />
                    {status_name_of(TASK.status)}
                </span>
                <span class="inline-flex items-center gap-2">
                    <PeopleStack people=people />
                    {assignee_names}
                </span>
                <span class="tabular-nums">{due_label_of(TASK.due)}</span>
            </div>
            <p class="mt-4 text-[13px] leading-relaxed">{TASK.description}</p>
        </header>
    }
}

/// The segmented switch between the sub-tasks, the comments and the
/// activity, each with a count that rolls.
#[component]
fn WorkTabList(
    done_count: Signal<usize>,
    total: Signal<usize>,
    comment_count: Signal<usize>,
    event_count: Signal<usize>,
) -> impl IntoView {
    view! {
        <div class="px-3 pt-3 sm:px-4 sm:pt-4">
            <TabsList
                variant=TabsListVariant::Segmented
                attr:aria-label="Work on this task"
                class="max-w-full"
            >
                <TabsTab value=SUBTASKS_TAB>
                    <span class="hidden sm:inline-flex">
                        <ProgressRing done=done_count total=total />
                    </span>
                    "Sub-tasks"
                    <span class="text-muted-foreground flex text-xs tabular-nums">
                        <RollingCount value=done_count />
                        "/"
                        <RollingCount value=total />
                    </span>
                </TabsTab>
                <TabsTab value=COMMENTS_TAB>
                    "Comments"
                    <RollingCount value=comment_count class="text-muted-foreground text-xs" />
                </TabsTab>
                <TabsTab value=ACTIVITY_TAB>
                    "Activity"
                    <RollingCount value=event_count class="text-muted-foreground text-xs" />
                </TabsTab>
            </TabsList>
        </div>
    }
}

/// A task opened on its own page: its facts above, and its sub-tasks,
/// comments and activity behind a segmented switch; the comment field
/// opens under the comments only.
#[component]
pub fn TaskDetail03() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let work = RwSignal::new(first_state());
    let tab = RwSignal::new(SUBTASKS_TAB.to_string());
    let subtasks = Memo::new(move |_| work.with(|current| current.subtasks.clone()));
    let comments = Memo::new(move |_| work.with(|current| current.comments.clone()));
    let events = Memo::new(move |_| work.with(|current| current.events.clone()));
    let done_count = Signal::derive(move || subtasks.with(|all| done_count_of(all)));
    let total = Signal::derive(move || subtasks.with(Vec::len));
    let comment_count = Signal::derive(move || comments.with(Vec::len));
    let event_count = Signal::derive(move || events.with(Vec::len));
    let value = Signal::derive(move || tab.get());
    let is_comments_tab = Signal::derive(move || tab.with(|current| current == COMMENTS_TAB));
    let composer_motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let composer = use_presence(is_comments_tab, composer_motion);
    let change = move |next: String| {
        if is_work_tab(&next) {
            tab.set(next);
        }
    };
    let toggle = Callback::new(move |subtask_id: String| {
        work.update(|current| *current = toggled_subtask(current, &subtask_id));
    });
    let add = Callback::new(move |title: String| {
        work.update(|current| *current = added_subtask(current, &title));
    });
    let post = Callback::new(move |body: String| {
        work.update(|current| *current = posted_comment(current, &body));
    });
    view! {
        <div class="bg-background text-foreground min-h-svh px-4 py-6 sm:px-8 sm:py-10">
            <div class="mx-auto max-w-2xl">
                <TaskHeader />
                <div class="bg-card hairline-ring ring-border mt-6 rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                    <Tabs value=value on_value_change=change class="gap-0">
                        <WorkTabList
                            done_count=done_count
                            total=total
                            comment_count=comment_count
                            event_count=event_count
                        />
                        <AnimatedSize>
                            <div class="px-3 py-3 sm:px-4">
                                <TabsPanel value=SUBTASKS_TAB>
                                    <SubtaskPanel subtasks=subtasks on_toggle=toggle on_add=add />
                                </TabsPanel>
                                <TabsPanel value=COMMENTS_TAB>
                                    <CommentPanel comments=comments />
                                </TabsPanel>
                                <TabsPanel value=ACTIVITY_TAB>
                                    <ActivityPanel events=events />
                                </TabsPanel>
                            </div>
                        </AnimatedSize>
                        <Show when=move || composer.is_mounted()>
                            <div
                                class="overflow-hidden"
                                style=move || composer.style()
                                node_ref=composer.node()
                            >
                                <CommentComposer
                                    on_submit=post
                                    class="px-3 pb-3 sm:px-4 sm:pb-4"
                                />
                            </div>
                        </Show>
                    </Tabs>
                </div>
            </div>
        </div>
    }
}
