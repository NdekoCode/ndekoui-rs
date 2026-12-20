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

use dioxus::core::Task;
use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;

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

/// Sends 1 for each J and -1 for each K pressed outside a field or a menu,
/// toward a task that exists, until it hears back. It first hears whether
/// there is a task before and after the shown one. A script listens, since
/// Dioxus desktop and mobile run Rust outside the webview.
const FOLLOW_WALK: &str = r#"
const ignoredTargets = 'input, textarea, select, [contenteditable="true"], [role="menu"]';
const [hasPrevious, hasNext] = await dioxus.recv();
const isIgnoredTarget = (target) => {
  if (!(target instanceof HTMLElement)) {
    return false;
  }
  return Boolean(target.closest(ignoredTargets));
};
const stepOf = (key) => {
  const lowered = key.toLowerCase();
  if (lowered === "j") {
    return 1;
  }
  if (lowered === "k") {
    return -1;
  }
  return 0;
};
const canStep = (step) => {
  if (step === 1) {
    return hasNext;
  }
  return hasPrevious;
};
const walk = (event) => {
  const isCommand = event.metaKey || event.ctrlKey;
  if (isCommand || event.altKey) {
    return;
  }
  if (isIgnoredTarget(event.target)) {
    return;
  }
  const step = stepOf(event.key);
  if (step === 0) {
    return;
  }
  if (!canStep(step)) {
    return;
  }
  event.preventDefault();
  dioxus.send(step);
};
document.addEventListener("keydown", walk);
await dioxus.recv();
document.removeEventListener("keydown", walk);
"#;

const TASK_ROW: &str = "hover:bg-foreground/[0.03] focus-visible:bg-foreground/[0.05] flex h-11 w-full cursor-pointer items-center gap-3 px-3 text-left outline-none";

const CURRENT_ROW: &str = "bg-primary/[0.06] hover:bg-primary/[0.08]";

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

fn header_meta_of(tasks: &[TaskDetail]) -> String {
    let count = count_label(tasks.len(), "task", "tasks");
    format!("Nov 2 to Nov 15 · {count}")
}

fn row_class_of(is_open: bool, shown: u32, number: u32) -> String {
    let is_shown = shown == number;
    let is_current = is_open && is_shown;
    let current_class = is_current.then_some(CURRENT_ROW);
    let current_classes = current_class.unwrap_or_default();
    cn(&[TASK_ROW, current_classes])
}

fn parent_line_of(parent: ParentTask) -> String {
    let key = key_of(parent.number);
    format!("Part of {key} {}", parent.title)
}

/// Opens the task `number` in the drawer.
fn show_task(mut open_number: Signal<Option<u32>>, mut shown_number: Signal<u32>, number: u32) {
    open_number.set(Some(number));
    shown_number.set(number);
}

fn patch_task(mut tasks: Signal<Vec<TaskDetail>>, number: u32, changes: TaskPatch) {
    let mut all = tasks.write();
    replace_task(&mut all, number, move |item| patched_task(item, changes));
}

fn add_comment(mut tasks: Signal<Vec<TaskDetail>>, number: u32, comment: FeedItem) {
    let mut all = tasks.write();
    replace_task(&mut all, number, move |item| with_comment(item, comment));
}

/// The listening script and the task that hears it.
#[derive(Clone, Copy)]
struct Walk {
    script: Eval,
    listener: Task,
}

/// Opens the task each step the script sends leads to.
async fn walk_on_keys(
    mut script: Eval,
    tasks: Signal<Vec<TaskDetail>>,
    open_number: Signal<Option<u32>>,
    shown_number: Signal<u32>,
) {
    loop {
        let received = script.recv::<i64>().await;
        let Ok(step) = received else {
            return;
        };
        let shown = *shown_number.peek();
        let all = tasks.peek();
        let position = position_of(&all, shown);
        let next = number_at(&all, position, step);
        drop(all);
        if let Some(next) = next {
            show_task(open_number, shown_number, next);
        }
    }
}

/// Stops the script and the task that hears it.
fn stop_walk(walk: CopyValue<Option<Walk>>) {
    let Ok(running) = walk.try_peek() else {
        return;
    };
    let Some(running) = *running else {
        return;
    };
    let _ = running.script.send(true);
    running.listener.cancel();
}

/// Listens for J and K on the page while the drawer is open, starting over
/// as the shown task or the list changes.
fn follow_walk(
    mut walk: CopyValue<Option<Walk>>,
    tasks: Signal<Vec<TaskDetail>>,
    open_number: Signal<Option<u32>>,
    shown_number: Signal<u32>,
) {
    let is_open = open_number.read().is_some();
    let shown = shown_number();
    let all = tasks.read();
    let position = position_of(&all, shown);
    let has_previous = position > 0;
    let has_next = position + 1 < all.len();
    drop(all);
    stop_walk(walk);
    walk.set(None);
    if !is_open {
        return;
    }
    let script = document::eval(FOLLOW_WALK);
    let _ = script.send([has_previous, has_next]);
    let listener = spawn(walk_on_keys(script, tasks, open_number, shown_number));
    walk.set(Some(Walk { script, listener }));
}

/// A cycle's tasks in a list; a task opens in a drawer docked beside the
/// page, with arrows and J and K that walk the list, properties picked in
/// place, child issues, a filtered feed and a comment field at its foot.
#[component]
pub fn TaskDetail01() -> Element {
    let tasks = use_signal(first_tasks);
    let mut open_number = use_signal(|| None::<u32>);
    let shown_number = use_signal(|| first_number_of(&tasks.peek()));
    let mut feed_filter = use_signal(|| FeedFilter::All);
    let mut fresh_item_id = use_signal(|| None::<String>);
    let walk = use_hook(|| CopyValue::new(None::<Walk>));
    // Effects run after mount, and never on the server.
    use_effect(move || follow_walk(walk, tasks, open_number, shown_number));
    use_drop(move || stop_walk(walk));
    let all = tasks();
    let is_open = open_number.read().is_some();
    let shown = shown_number();
    let position = position_of(&all, shown);
    let task = task_at(&all, position);
    let number = task.number;
    let total = all.len();
    let place = position + 1;
    let link = task_url_of(number);
    let header_meta = header_meta_of(&all);
    let next_number = next_number_of(&all);
    let step = move |delta: i64| {
        let next = number_at(&tasks.peek(), position, delta);
        if let Some(next) = next {
            show_task(open_number, shown_number, next);
        }
    };
    let handle_open_change = move |next_open: bool| {
        if !next_open {
            open_number.set(None);
        }
    };
    let patch = move |changes: TaskPatch| patch_task(tasks, number, changes);
    let save_description = move |description: Vec<String>| {
        patch_task(tasks, number, TaskPatch::Description(description));
    };
    let change_children = move |items: Vec<ChildIssue>| {
        patch_task(tasks, number, TaskPatch::Children(items));
    };
    let post_comment = move |body: String| {
        let comment = comment_of(body);
        fresh_item_id.set(Some(comment.id.clone()));
        add_comment(tasks, number, comment);
        let is_history = *feed_filter.peek() == FeedFilter::History;
        if is_history {
            feed_filter.set(FeedFilter::All);
        }
    };
    let parent_line = task.parent.map(parent_line_of);
    rsx! {
        div { class: "bg-background text-foreground min-h-svh px-4 py-6 sm:px-8 sm:py-10",
            div { class: "mx-auto max-w-2xl",
                h1 { class: "text-sm font-semibold", "Cycle 14" }
                p { class: "text-muted-foreground text-xs", "{header_meta}" }
                ul { class: "bg-card hairline-ring ring-border hairline-divide-y divide-border mt-4 overflow-clip rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                    for item in all.iter() {
                        li { key: "{item.number}",
                            button {
                                r#type: "button",
                                aria_haspopup: "dialog",
                                onclick: {
                                    let item_number = item.number;
                                    move |_| show_task(open_number, shown_number, item_number)
                                },
                                class: row_class_of(is_open, shown, item.number),
                                StatusGlyph { status: item.status }
                                span { class: "text-muted-foreground hidden w-14 shrink-0 text-xs tabular-nums sm:inline",
                                    "{key_of(item.number)}"
                                }
                                IssueTypeGem { kind: item.kind }
                                span { class: "min-w-0 flex-1 truncate text-[13px]",
                                    "{item.title}"
                                }
                                PeopleStack { people: people_of(&item.assignee_ids) }
                            }
                        }
                    }
                }
            }
            Sheet { open: is_open, on_open_change: handle_open_change,
                SheetContent {
                    show_close_button: false,
                    class: "w-[calc(100%-1rem)] max-w-[42rem] gap-0 overflow-hidden p-0",
                    DrawerBar {
                        position: place,
                        total,
                        link,
                        on_previous: move |_| step(-1),
                        on_next: move |_| step(1),
                    }
                    // The body is drawn anew when another task shows.
                    for shown_key in [number] {
                        div {
                            key: "{shown_key}",
                            class: "@container min-h-0 flex-1 overflow-y-auto px-5 pb-6",
                            TaskBand { task: task.clone() }
                            SheetTitle { class: "mt-5 text-xl leading-snug font-semibold text-balance",
                                "{task.title}"
                            }
                            if let Some(line) = parent_line.clone() {
                                p { class: "text-muted-foreground mt-1 text-xs", "{line}" }
                            }
                            div { class: "mt-5",
                                PropertyRows { task: task.clone(), on_patch: patch }
                            }
                            div { class: "mt-8",
                                DescriptionBlock {
                                    paragraphs: task.description.clone(),
                                    on_save: save_description,
                                }
                            }
                            div { class: "mt-8",
                                ChildIssues {
                                    items: task.children.clone(),
                                    next_number,
                                    on_change: change_children,
                                }
                            }
                            div { class: "mt-8",
                                TaskFeed {
                                    items: task.feed.clone(),
                                    filter: feed_filter(),
                                    on_filter_change: move |filter: FeedFilter| feed_filter.set(filter),
                                    fresh_item_id: fresh_item_id(),
                                }
                            }
                        }
                    }
                    div { class: "before:from-card relative shrink-0 px-5 pt-3 pb-4 before:pointer-events-none before:absolute before:inset-x-0 before:-top-4 before:h-4 before:bg-linear-to-t before:to-transparent",
                        CommentComposer { on_submit: post_comment }
                    }
                }
            }
        }
    }
}
