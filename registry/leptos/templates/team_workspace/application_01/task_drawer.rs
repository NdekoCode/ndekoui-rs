use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{EventTarget, HtmlElement};

use crate::components::ui::sheet::{Sheet, SheetContent, SheetTitle};

use super::child_issues::ChildIssues;
use super::comment_composer::CommentComposer;
use super::data::{ChildIssue, FeedItem, ParentTask, Task};
use super::description_block::DescriptionBlock;
use super::detail_model::{FeedFilter, task_url_of};
use super::drawer_bar::DrawerBar;
use super::property_rows::PropertyRows;
use super::task_band::TaskBand;
use super::task_edits::{TaskPatch, comment_of};
use super::task_feed::TaskFeed;
use super::task_model::{key_of, next_number_of};

const IGNORED_KEY_TARGETS: &str =
    r#"input, textarea, select, [contenteditable="true"], [role="menu"]"#;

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

fn task_of(tasks: &[Task], shown_task_id: Option<u32>) -> Option<Task> {
    let number = shown_task_id?;
    let found = tasks.iter().find(|task| task.number == number);
    found.cloned()
}

fn number_of(task: Option<&Task>) -> Option<u32> {
    task.map(|found| found.number)
}

/// A task opened from outside the walked list, or one that left it, is
/// walked on its own.
fn walk_of(sequence: &[u32], shown: Option<u32>) -> Vec<u32> {
    let Some(number) = shown else {
        return Vec::new();
    };
    if sequence.contains(&number) {
        return sequence.to_vec();
    }
    vec![number]
}

fn position_in(walk: &[u32], shown: Option<u32>) -> usize {
    let found = walk.iter().position(|number| Some(*number) == shown);
    found.unwrap_or(0)
}

/// The number `step` places from `position` in the walk, if there is one.
fn number_at(walk: &[u32], position: usize, step: i64) -> Option<u32> {
    let start = position as i64;
    let index = start + step;
    let index = usize::try_from(index).ok()?;
    let found = walk.get(index);
    found.copied()
}

/// The task as the list has it now, or as the drawer first showed it.
fn kept_task_of(found: Option<Task>, first: &Task) -> Task {
    let Some(task) = found else {
        return first.clone();
    };
    task
}

fn parent_line_of(parent: ParentTask) -> String {
    let key = key_of(parent.number);
    format!("Part of {key} {}", parent.title)
}

/// The drawer's scrolling body for one task. It is drawn anew for each
/// task, as React's keyed body, so edits in progress start over.
#[component]
fn TaskBody(
    task: Signal<Task>,
    tasks: Signal<Vec<Task>>,
    feed_filter: RwSignal<FeedFilter>,
    fresh_item_id: RwSignal<Option<String>>,
    on_patch: Callback<TaskPatch>,
) -> impl IntoView {
    let title = task.with_untracked(|current| current.title.clone());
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

/// The sheet of the shown task. It keeps the task it first showed, should
/// that task leave the list while the sheet is up.
#[component]
fn DrawerSheet(
    first: Task,
    task: Memo<Option<Task>>,
    tasks: Signal<Vec<Task>>,
    is_open: Signal<bool>,
    position: Signal<usize>,
    total: Signal<usize>,
    feed_filter: RwSignal<FeedFilter>,
    fresh_item_id: RwSignal<Option<String>>,
    on_open_change: Callback<bool>,
    on_previous: Callback<()>,
    on_next: Callback<()>,
    on_patch: Callback<(u32, TaskPatch)>,
    on_comment: Callback<(u32, FeedItem)>,
) -> impl IntoView {
    let current = Memo::new(move |_| {
        let found = task.get();
        kept_task_of(found, &first)
    });
    let current_task = Signal::from(current);
    let current_number = Memo::new(move |_| current.with(|shown| shown.number));
    let link = Signal::derive(move || task_url_of(current_number.get()));
    let patch = Callback::new(move |changes: TaskPatch| {
        let number = current_number.get_untracked();
        on_patch.run((number, changes));
    });
    let post_comment = Callback::new(move |body: String| {
        let comment = comment_of(body);
        let number = current_number.get_untracked();
        fresh_item_id.set(Some(comment.id.clone()));
        on_comment.run((number, comment));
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
                task=current_task
                tasks=tasks
                feed_filter=feed_filter
                fresh_item_id=fresh_item_id
                on_patch=patch
            />
        }
    };
    view! {
        <Sheet open=is_open on_open_change=on_open_change>
            <SheetContent
                show_close_button=false
                class="w-[calc(100%-1rem)] max-w-[42rem] gap-0 overflow-hidden p-0"
            >
                <DrawerBar
                    position=position
                    total=total
                    link=link
                    on_previous=on_previous
                    on_next=on_next
                />
                {body}
                <div class="before:from-card relative shrink-0 px-5 pt-3 pb-4 before:pointer-events-none before:absolute before:inset-x-0 before:-top-4 before:h-4 before:bg-linear-to-t before:to-transparent">
                    <CommentComposer on_submit=post_comment />
                </div>
            </SheetContent>
        </Sheet>
    }
}

/// The drawer a task opens in: arrows and J and K walk the tasks it was
/// opened from, properties are picked in place, and it holds the
/// description, the child issues, a filtered feed and a comment field at
/// its foot. Nothing is drawn before a task is shown.
#[component]
pub fn TaskDrawer(
    #[prop(into)] tasks: Signal<Vec<Task>>,
    #[prop(into)] sequence: Signal<Vec<u32>>,
    #[prop(into)] open_task_id: Signal<Option<u32>>,
    #[prop(into)] shown_task_id: Signal<Option<u32>>,
    on_open_task: Callback<u32>,
    on_close: Callback<()>,
    on_patch: Callback<(u32, TaskPatch)>,
    on_comment: Callback<(u32, FeedItem)>,
) -> impl IntoView {
    let feed_filter = RwSignal::new(FeedFilter::All);
    let fresh_item_id = RwSignal::new(None::<String>);
    let is_open = Signal::derive(move || open_task_id.with(|open| open.is_some()));
    let task = Memo::new(move |_| {
        let shown = shown_task_id.get();
        tasks.with(|all| task_of(all, shown))
    });
    let shown_number = Memo::new(move |_| task.with(|found| number_of(found.as_ref())));
    let has_task = Memo::new(move |_| shown_number.with(|shown| shown.is_some()));
    let walk = Memo::new(move |_| {
        let shown = shown_number.get();
        sequence.with(|ids| walk_of(ids, shown))
    });
    let position = Memo::new(move |_| {
        let shown = shown_number.get();
        walk.with(|ids| position_in(ids, shown))
    });
    let place = Signal::derive(move || position.get() + 1);
    let total = Signal::derive(move || walk.with(|ids| ids.len()));

    // Effects never run on the server, which has no window to listen on.
    Effect::new(move |_| {
        if !is_open.get() {
            return;
        }
        let listener = window_event_listener(ev::keydown, move |event| {
            if is_ignored_key(&event) {
                return;
            }
            let step = step_of_key(&event.key());
            if step == 0 {
                return;
            }
            let index = position.get_untracked();
            let next = walk.with_untracked(|ids| number_at(ids, index, step));
            let Some(next) = next else {
                return;
            };
            event.prevent_default();
            on_open_task.run(next);
        });
        on_cleanup(move || listener.remove());
    });

    let handle_open_change = Callback::new(move |next_open: bool| {
        if !next_open {
            on_close.run(());
        }
    });
    let step = move |delta: i64| {
        let index = position.get_untracked();
        let next = walk.with_untracked(|ids| number_at(ids, index, delta));
        if let Some(next) = next {
            on_open_task.run(next);
        }
    };
    let previous = Callback::new(move |()| step(-1));
    let next = Callback::new(move |()| step(1));
    move || {
        // The sheet appears once a task is shown, as React draws nothing before.
        has_task.track();
        let first = task.get_untracked();
        first.map(|first| {
            view! {
                <DrawerSheet
                    first=first
                    task=task
                    tasks=tasks
                    is_open=is_open
                    position=place
                    total=total
                    feed_filter=feed_filter
                    fresh_item_id=fresh_item_id
                    on_open_change=handle_open_change
                    on_previous=previous
                    on_next=next
                    on_patch=on_patch
                    on_comment=on_comment
                />
            }
        })
    }
}
