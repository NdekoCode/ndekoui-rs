pub mod child_issues;
pub mod comment_composer;
pub mod data;
pub mod description_block;
pub mod detail_model;
pub mod drawer_bar;
pub mod motion_parts;
pub mod property_rows;
pub mod task_band;
pub mod task_edits;
pub mod task_feed;
pub mod task_glyphs;
pub mod use_copied;

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{EventTarget, HtmlElement};
use ndekoui_leptos::cn;

use crate::components::ui::sheet::{Sheet, SheetContent, SheetTitle};

use self::child_issues::ChildIssues;
use self::comment_composer::CommentComposer;
use self::data::{ChildIssue, FeedItem, ParentTask, TaskDetail, first_tasks};
use self::description_block::DescriptionBlock;
use self::detail_model::{FeedFilter, count_label, key_of, next_number_of, people_of, task_url_of};
use self::drawer_bar::DrawerBar;
use self::property_rows::PropertyRows;
use self::task_band::TaskBand;
use self::task_edits::{TaskPatch, comment_of, patched_task, with_comment};
use self::task_feed::TaskFeed;
use self::task_glyphs::{IssueTypeGem, PeopleStack, StatusGlyph};

const IGNORED_KEY_TARGETS: &str =
    r#"input, textarea, select, [contenteditable="true"], [role="menu"]"#;

const TASK_ROW: &str = "hover:bg-foreground/[0.03] focus-visible:bg-foreground/[0.05] flex h-11 w-full cursor-pointer items-center gap-3 px-3 text-left outline-none";

const CURRENT_ROW: &str = "bg-primary/[0.06] hover:bg-primary/[0.08]";

fn is_ignored_target(target: Option<EventTarget>) -> bool {
    let Some(target) = target else {
        return false;
    };
    let Ok(element) = target.dyn_into::<HtmlElement>() else {
        return false;
    };
    let closest = element.closest(IGNORED_KEY_TARGETS);
    let found = closest.ok().flatten();
    found.is_some()
}

/// Whether a key press belongs to something else: a shortcut with a
/// modifier, or typing in a field or a menu.
fn is_ignored_key(event: &ev::KeyboardEvent) -> bool {
    let is_command = event.meta_key() || event.ctrl_key();
    if is_command || event.alt_key() {
        return true;
    }
    is_ignored_target(event.target())
}

fn step_of_key(key: &str) -> i64 {
    let lowered = key.to_lowercase();
    if lowered == "j" {
        return 1;
    }
    if lowered == "k" {
        return -1;
    }
    0
}

fn position_of(tasks: &[TaskDetail], number: u32) -> usize {
    let found = tasks.iter().position(|task| task.number == number);
    found.unwrap_or(0)
}

fn task_at(tasks: &[TaskDetail], position: usize) -> TaskDetail {
    tasks[position].clone()
}

/// The number of the task `step` places from `position`, if there is one.
fn number_at(tasks: &[TaskDetail], position: usize, step: i64) -> Option<u32> {
    let start = position as i64;
    let index = start + step;
    let index = usize::try_from(index).ok()?;
    let found = tasks.get(index);
    found.map(|task| task.number)
}

fn first_number_of(tasks: &[TaskDetail]) -> u32 {
    let first = tasks.first();
    first.map(|task| task.number).unwrap_or_default()
}

/// Puts `update`'s result in place of the task `number`.
fn replace_task(
    tasks: &mut [TaskDetail],
    number: u32,
    update: impl FnOnce(&TaskDetail) -> TaskDetail,
) {
    let found = tasks.iter_mut().find(|task| task.number == number);
    let Some(task) = found else {
        return;
    };
    *task = update(task);
}

fn patch_task(tasks: RwSignal<Vec<TaskDetail>>, number: u32, changes: TaskPatch) {
    tasks.update(move |all| {
        replace_task(all, number, move |item| patched_task(item, changes));
    });
}

fn add_comment(tasks: RwSignal<Vec<TaskDetail>>, number: u32, comment: FeedItem) {
    tasks.update(move |all| {
        replace_task(all, number, move |item| with_comment(item, comment));
    });
}

fn header_meta_of(tasks: &[TaskDetail]) -> String {
    let count = count_label(tasks.len(), "task", "tasks");
    format!("Nov 2 to Nov 15 · {count}")
}

fn task_in(tasks: &[TaskDetail], number: u32) -> Option<TaskDetail> {
    let mut candidates = tasks.iter();
    let found = candidates.find(|task| task.number == number);
    found.cloned()
}

/// The task as the list has it now, or as it first was.
fn kept_task_of(found: Option<TaskDetail>, first: &TaskDetail) -> TaskDetail {
    let Some(task) = found else {
        return first.clone();
    };
    task
}

fn row_class_of(is_current: bool) -> String {
    let current_class = is_current.then_some(CURRENT_ROW);
    let current_classes = current_class.unwrap_or_default();
    cn(&[TASK_ROW, current_classes])
}

fn parent_line_of(parent: ParentTask) -> String {
    let key = key_of(parent.number);
    format!("Part of {key} {}", parent.title)
}

/// A task of the list; a press opens it in the drawer.
#[component]
fn TaskListRow(
    first: TaskDetail,
    tasks: RwSignal<Vec<TaskDetail>>,
    is_open: Signal<bool>,
    shown_number: RwSignal<u32>,
    on_open: Callback<u32>,
) -> impl IntoView {
    let number = first.number;
    let kind = first.kind;
    let title = first.title;
    let key = key_of(number);
    let live = Memo::new(move |_| {
        let found = tasks.with(|all| task_in(all, number));
        kept_task_of(found, &first)
    });
    let status = Signal::derive(move || live.with(|task| task.status));
    let is_current = Signal::derive(move || {
        let is_shown = shown_number.get() == number;
        is_open.get() && is_shown
    });
    let row_class = move || row_class_of(is_current.get());
    let people = move || {
        let assignees = live.with(|task| people_of(&task.assignee_ids));
        view! { <PeopleStack people=assignees /> }
    };
    view! {
        <li>
            <button
                type="button"
                aria-haspopup="dialog"
                on:click=move |_| on_open.run(number)
                class=row_class
            >
                <StatusGlyph status=status />
                <span class="text-muted-foreground hidden w-14 shrink-0 text-xs tabular-nums sm:inline">
                    {key}
                </span>
                <IssueTypeGem kind=kind />
                <span class="min-w-0 flex-1 truncate text-[13px]">{title}</span>
                {people}
            </button>
        </li>
    }
}

/// The drawer's scrolling body for one task. It is drawn anew for each
/// task, as React's keyed body, so edits in progress start over.
#[component]
fn TaskBody(
    task: Signal<TaskDetail>,
    tasks: RwSignal<Vec<TaskDetail>>,
    feed_filter: RwSignal<FeedFilter>,
    fresh_item_id: RwSignal<Option<String>>,
    on_patch: Callback<TaskPatch>,
) -> impl IntoView {
    let title = task.with_untracked(|current| current.title);
    let parent = task.with_untracked(|current| current.parent);
    let parent_line = parent.map(|parent| {
        let line = parent_line_of(parent);
        view! { <p class="text-muted-foreground mt-1 text-xs">{line}</p> }
    });
    let paragraphs = Signal::derive(move || task.with(|current| current.description.clone()));
    let children = Signal::derive(move || task.with(|current| current.children.clone()));
    let feed = Signal::derive(move || task.with(|current| current.feed.clone()));
    let next_number = Signal::derive(move || tasks.with(|all| next_number_of(all)));
    let save_description = Callback::new(move |description: Vec<String>| {
        on_patch.run(TaskPatch::Description(description));
    });
    let change_children = Callback::new(move |items: Vec<ChildIssue>| {
        on_patch.run(TaskPatch::Children(items));
    });
    let change_filter = Callback::new(move |filter: FeedFilter| feed_filter.set(filter));
    view! {
        <div class="@container min-h-0 flex-1 overflow-y-auto px-5 pb-6">
            <TaskBand task=task />
            <SheetTitle class="mt-5 text-xl leading-snug font-semibold text-balance">
                {title}
            </SheetTitle>
            {parent_line}
            <div class="mt-5">
                <PropertyRows task=task on_patch=on_patch />
            </div>
            <div class="mt-8">
                <DescriptionBlock paragraphs=paragraphs on_save=save_description />
            </div>
            <div class="mt-8">
                <ChildIssues items=children next_number=next_number on_change=change_children />
            </div>
            <div class="mt-8">
                <TaskFeed
                    items=feed
                    filter=feed_filter
                    on_filter_change=change_filter
                    fresh_item_id=fresh_item_id
                />
            </div>
        </div>
    }
}

/// A cycle's tasks in a list; a task opens in a drawer docked beside the
/// page, with arrows and J and K that walk the list, properties picked in
/// place, child issues, a filtered feed and a comment field at its foot.
#[component]
pub fn TaskDetail01() -> impl IntoView {
    let tasks = RwSignal::new(first_tasks());
    let first_number = tasks.with_untracked(|all| first_number_of(all));
    let open_number = RwSignal::new(None::<u32>);
    let shown_number = RwSignal::new(first_number);
    let feed_filter = RwSignal::new(FeedFilter::All);
    let fresh_item_id = RwSignal::new(None::<String>);
    let is_open = Signal::derive(move || open_number.with(|open| open.is_some()));
    let position = Memo::new(move |_| {
        let shown = shown_number.get();
        tasks.with(|all| position_of(all, shown))
    });
    let task = Memo::new(move |_| {
        let index = position.get();
        tasks.with(|all| task_at(all, index))
    });
    let task_signal = Signal::from(task);
    let current_number = Memo::new(move |_| task.with(|current| current.number));
    let place = Signal::derive(move || position.get() + 1);
    let total = Signal::derive(move || tasks.with(|all| all.len()));
    let link = Signal::derive(move || task_url_of(current_number.get()));
    let header_meta = move || tasks.with(|all| header_meta_of(all));

    // Effects never run on the server, which has no window to listen on.
    Effect::new(move |_| {
        if !is_open.get() {
            return;
        }
        let walk = window_event_listener(ev::keydown, move |event| {
            if is_ignored_key(&event) {
                return;
            }
            let step = step_of_key(&event.key());
            if step == 0 {
                return;
            }
            let index = position.get_untracked();
            let next = tasks.with_untracked(|all| number_at(all, index, step));
            let Some(next) = next else {
                return;
            };
            event.prevent_default();
            open_number.set(Some(next));
            shown_number.set(next);
        });
        on_cleanup(move || walk.remove());
    });

    let open = Callback::new(move |number: u32| {
        open_number.set(Some(number));
        shown_number.set(number);
    });
    let handle_open_change = Callback::new(move |next_open: bool| {
        if !next_open {
            open_number.set(None);
        }
    });
    let step = move |delta: i64| {
        let index = position.get_untracked();
        let next = tasks.with_untracked(|all| number_at(all, index, delta));
        if let Some(next) = next {
            open.run(next);
        }
    };
    let previous = Callback::new(move |()| step(-1));
    let next = Callback::new(move |()| step(1));
    let patch = Callback::new(move |changes: TaskPatch| {
        let number = current_number.get_untracked();
        patch_task(tasks, number, changes);
    });
    let post_comment = Callback::new(move |body: String| {
        let comment = comment_of(body);
        let number = current_number.get_untracked();
        fresh_item_id.set(Some(comment.id.clone()));
        add_comment(tasks, number, comment);
        let is_history = feed_filter.get_untracked() == FeedFilter::History;
        if is_history {
            feed_filter.set(FeedFilter::All);
        }
    });
    let body = move || {
        // The body is drawn anew when another task shows.
        current_number.track();
        view! {
            <TaskBody
                task=task_signal
                tasks=tasks
                feed_filter=feed_filter
                fresh_item_id=fresh_item_id
                on_patch=patch
            />
        }
    };
    view! {
        <div class="bg-background text-foreground min-h-svh px-4 py-6 sm:px-8 sm:py-10">
            <div class="mx-auto max-w-2xl">
                <h1 class="text-sm font-semibold">"Cycle 14"</h1>
                <p class="text-muted-foreground text-xs">{header_meta}</p>
                <ul class="bg-card hairline-ring ring-border hairline-divide-y divide-border mt-4 overflow-clip rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                    <For each=move || tasks.get() key=|item| item.number let:item>
                        <TaskListRow
                            first=item
                            tasks=tasks
                            is_open=is_open
                            shown_number=shown_number
                            on_open=open
                        />
                    </For>
                </ul>
            </div>
            <Sheet open=is_open on_open_change=handle_open_change>
                <SheetContent
                    show_close_button=false
                    class="w-[calc(100%-1rem)] max-w-[42rem] gap-0 overflow-hidden p-0"
                >
                    <DrawerBar
                        position=place
                        total=total
                        link=link
                        on_previous=previous
                        on_next=next
                    />
                    {body}
                    <div class="before:from-card relative shrink-0 px-5 pt-3 pb-4 before:pointer-events-none before:absolute before:inset-x-0 before:-top-4 before:h-4 before:bg-linear-to-t before:to-transparent">
                        <CommentComposer on_submit=post_comment />
                    </div>
                </SheetContent>
            </Sheet>
        </div>
    }
}
