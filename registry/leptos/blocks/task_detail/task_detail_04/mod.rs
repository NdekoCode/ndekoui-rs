pub mod comment_composer;
pub mod conversation_pane;
pub mod data;
pub mod motion_parts;
pub mod subtask_panel;
pub mod work_glyphs;
pub mod work_model;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronRightIcon;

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
fn FactsLine() -> impl IntoView {
    let people = assignees_of();
    let assignee_names = assignee_names_of(&people);
    view! {
        <dl class="mt-4 grid grid-cols-[6.5rem_minmax(0,1fr)] gap-x-3 gap-y-2.5 text-[13px]">
            <dt class="text-muted-foreground">"Status"</dt>
            <dd class="flex items-center gap-1.5">
                <StatusGlyph status=TASK.status />
                {status_name_of(TASK.status)}
            </dd>
            <dt class="text-muted-foreground">"Assignees"</dt>
            <dd class="flex min-w-0 items-center gap-2">
                <PeopleStack people=people />
                <span class="truncate">{assignee_names}</span>
            </dd>
            <dt class="text-muted-foreground">"Due"</dt>
            <dd class="tabular-nums">{due_label_of(TASK.due)}</dd>
        </dl>
    }
}

/// The sub-tasks under their heading, with how many are done.
#[component]
fn SubtaskSection(
    subtasks: Memo<Vec<Subtask>>,
    on_toggle: Callback<String>,
    on_add: Callback<String>,
) -> impl IntoView {
    let done_count = Signal::derive(move || subtasks.with(|all| done_count_of(all)));
    let total = Signal::derive(move || subtasks.with(Vec::len));
    let done_text = move || {
        let done = done_count.get();
        let all = total.get();
        format!("{done} of {all} done")
    };
    view! {
        <section aria-label="Sub-tasks" class="mt-8">
            <div class="flex items-center gap-2 px-2">
                <h2 class="text-sm font-medium">"Sub-tasks"</h2>
                <span class="text-muted-foreground flex items-center gap-1.5 text-xs font-medium">
                    <ProgressRing done=done_count total=total />
                    <span aria-hidden="true" class="flex tabular-nums">
                        <RollingCount value=done_count />
                        "/"
                        <RollingCount value=total />
                    </span>
                    <span class="sr-only">{done_text}</span>
                </span>
            </div>
            <div class="mt-2">
                <SubtaskPanel subtasks=subtasks on_toggle=on_toggle on_add=on_add />
            </div>
        </section>
    }
}

/// Someone answers after a while: their typing row shows first, then turns
/// into the reply.
fn answer(
    timeouts: Timeouts,
    work: RwSignal<WorkState>,
    typing: RwSignal<Option<Typing>>,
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
            work.update(|current| *current = with_comment(current, arrived));
        };
        timeouts.schedule(arrive, TYPING_LASTS_MS);
    };
    timeouts.schedule(start_typing, TYPING_STARTS_AFTER_MS);
}

/// A task on a wide page: its facts, description and sub-tasks beside the
/// conversation, where teammates answer a comment; a switch picks one of
/// the two on smaller screens.
#[component]
pub fn TaskDetail04() -> impl IntoView {
    let work = RwSignal::new(first_state());
    let typing = RwSignal::new(None::<Typing>);
    let replies_used = RwSignal::new(0usize);
    let pane = RwSignal::new(TASK_PANE.to_string());
    let timeouts = use_timeouts();
    let subtasks = Memo::new(move |_| work.with(|current| current.subtasks.clone()));
    let comments = Memo::new(move |_| work.with(|current| current.comments.clone()));
    let events = Memo::new(move |_| work.with(|current| current.events.clone()));
    let comment_count = Signal::derive(move || comments.with(Vec::len));
    let value = Signal::derive(move || pane.get());
    let main_class = move || pane.with(|current| main_class_of(current));
    let conversation_class =
        Signal::derive(move || pane.with(|current| conversation_class_of(current)));
    let change = move |next: String| {
        if is_pane(&next) {
            pane.set(next);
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
        let used = replies_used.get_untracked();
        let replies = later_replies();
        let found = replies.get(used);
        let Some(reply) = found.cloned() else {
            return;
        };
        replies_used.set(used + 1);
        answer(timeouts, work, typing, reply, used);
    });
    view! {
        <div class="bg-background text-foreground min-h-svh px-4 py-6 sm:px-8 lg:py-8">
            <div class="mx-auto max-w-6xl">
                <Tabs value=value on_value_change=change class="mb-5 lg:hidden">
                    <TabsList
                        variant=TabsListVariant::Segmented
                        attr:aria-label="Part of the task to show"
                    >
                        <TabsTab value=TASK_PANE>"Task"</TabsTab>
                        <TabsTab value=CONVERSATION_PANE>
                            "Conversation"
                            <RollingCount value=comment_count class="text-muted-foreground text-xs" />
                        </TabsTab>
                    </TabsList>
                </Tabs>
                <div class="grid gap-8 lg:grid-cols-[minmax(0,1fr)_24rem] lg:items-start">
                    <main class=main_class>
                        <nav
                            aria-label="Breadcrumb"
                            class="text-muted-foreground flex items-center gap-1 text-xs"
                        >
                            <span>{TASK.project}</span>
                            <ChevronRightIcon class="size-3" />
                            <span class="tabular-nums">{TASK.key}</span>
                        </nav>
                        <h1 class="mt-2 text-xl font-semibold text-balance sm:text-2xl">
                            {TASK.title}
                        </h1>
                        <FactsLine />
                        <section aria-label="Description" class="mt-8">
                            <h2 class="text-sm font-medium">"Description"</h2>
                            <p class="mt-2 text-[13px] leading-relaxed">{TASK.description}</p>
                        </section>
                        <SubtaskSection subtasks=subtasks on_toggle=toggle on_add=add />
                    </main>
                    <ConversationPane
                        comments=comments
                        events=events
                        typing=typing
                        on_post=post
                        class=conversation_class
                    />
                </div>
            </div>
        </div>
    }
}
