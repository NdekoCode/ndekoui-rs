pub mod child_issues;
pub mod comment_composer;
pub mod data;
pub mod description_block;
pub mod detail_model;
pub mod motion_parts;
pub mod page_band;
pub mod property_rows;
pub mod rail_section;
pub mod task_edits;
pub mod task_feed;
pub mod task_glyphs;
pub mod time_summary;
pub mod use_copied;

use dioxus::core::Task;
use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::child_issues::ChildIssues;
use self::comment_composer::CommentComposer;
use self::data::{ChildIssue, FeedItem, TEAM_NAME, TaskDetail, first_tasks};
use self::description_block::DescriptionBlock;
use self::detail_model::{FeedFilter, next_number_of, person_of, short_date_of, time_of};
use self::page_band::PageBand;
use self::property_rows::PropertyRows;
use self::rail_section::RailSection;
use self::task_edits::{TaskPatch, comment_of, patched_task, with_comment};
use self::task_feed::TaskFeed;
use self::time_summary::TimeSummary;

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

const COLUMN_PART: &str = "mx-auto w-full max-w-[46rem] px-4 @xl:px-8";

const RAIL: &str = "@5xl:hairline-l @5xl:border-border order-2 mt-6 @5xl:order-none @5xl:mx-0 @5xl:mt-0 @5xl:min-h-0 @5xl:max-w-none @5xl:overflow-y-auto @5xl:px-0";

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

fn patch_task(mut tasks: Signal<Vec<TaskDetail>>, number: u32, changes: TaskPatch) {
    let mut all = tasks.write();
    replace_task(&mut all, number, move |item| patched_task(item, changes));
}

fn add_comment(mut tasks: Signal<Vec<TaskDetail>>, number: u32, comment: FeedItem) {
    let mut all = tasks.write();
    replace_task(&mut all, number, move |item| with_comment(item, comment));
}

/// The favourites with the task `number` added, or taken off if it was in.
fn toggled_favourites(numbers: &[u32], number: u32) -> Vec<u32> {
    let is_favourite = numbers.contains(&number);
    if is_favourite {
        let others = numbers.iter().filter(|item| **item != number);
        let others = others.copied();
        return others.collect();
    }
    let mut next = numbers.to_vec();
    next.push(number);
    next
}

fn opened_line_of(task: &TaskDetail) -> String {
    let reporter = person_of(task.reporter_id);
    let created = short_date_of(task.created_at);
    let updated = short_date_of(&task.updated_at);
    let updated_time = time_of(&task.updated_at);
    format!(
        "Opened by {} on {created} · Updated {updated} at {updated_time}",
        reporter.name
    )
}

/// The listening script and the task that hears it.
#[derive(Clone, Copy)]
struct Walk {
    script: Eval,
    listener: Task,
}

/// Shows the task each step the script sends leads to.
async fn walk_on_keys(
    mut script: Eval,
    tasks: Signal<Vec<TaskDetail>>,
    mut shown_number: Signal<u32>,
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
            shown_number.set(next);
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

/// Listens for J and K on the page, starting over as the shown task or
/// the list changes.
fn follow_walk(
    mut walk: CopyValue<Option<Walk>>,
    tasks: Signal<Vec<TaskDetail>>,
    shown_number: Signal<u32>,
) {
    let shown = shown_number();
    let all = tasks.read();
    let position = position_of(&all, shown);
    let has_previous = position > 0;
    let has_next = position + 1 < all.len();
    drop(all);
    stop_walk(walk);
    let script = document::eval(FOLLOW_WALK);
    let _ = script.send([has_previous, has_next]);
    let listener = spawn(walk_on_keys(script, tasks, shown_number));
    walk.set(Some(Walk { script, listener }));
}

/// A label and its value, in the rail's details.
#[component]
fn DetailRow(label: &'static str, #[props(into)] value: String) -> Element {
    rsx! {
        div { class: "flex min-h-8 items-center gap-2 text-[13px]",
            span { class: "text-muted-foreground w-[6.75rem] shrink-0", "{label}" }
            span { class: "min-w-0 truncate", "{value}" }
        }
    }
}

/// A task opened as its own page: a top bar with the way back, arrows and
/// J and K that walk the cycle, copies and a favourite star, the work on
/// the left and a rail of properties, time and details on the right.
#[component]
pub fn TaskDetail02() -> Element {
    let tasks = use_signal(first_tasks);
    let mut shown_number = use_signal(|| first_number_of(&tasks.peek()));
    let mut feed_filter = use_signal(|| FeedFilter::All);
    let mut fresh_item_id = use_signal(|| None::<String>);
    let mut favourite_numbers = use_signal(Vec::<u32>::new);
    let walk = use_hook(|| CopyValue::new(None::<Walk>));
    // Effects run after mount, and never on the server.
    use_effect(move || follow_walk(walk, tasks, shown_number));
    use_drop(move || stop_walk(walk));
    let all = tasks();
    let position = position_of(&all, shown_number());
    let task = task_at(&all, position);
    let number = task.number;
    let total = all.len();
    let place = position + 1;
    let next_number = next_number_of(&all);
    let is_favourite = favourite_numbers.read().contains(&number);
    let reporter = person_of(task.reporter_id);
    let opened_line = opened_line_of(&task);
    let created = short_date_of(task.created_at);
    let updated = short_date_of(&task.updated_at);
    let intro_class = cn(&[COLUMN_PART, "order-1 pt-6 @5xl:pt-10"]);
    let work_class = cn(&[COLUMN_PART, "order-3 flex flex-col gap-10 pt-8 pb-12"]);
    let rail_class = cn(&[COLUMN_PART, RAIL]);
    let mut step = move |delta: i64| {
        let next = number_at(&tasks.peek(), position, delta);
        if let Some(next) = next {
            shown_number.set(next);
        }
    };
    let toggle_favourite = move |_: ()| {
        let next = toggled_favourites(&favourite_numbers.peek(), number);
        favourite_numbers.set(next);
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
    rsx! {
        div { class: "bg-background text-foreground @container flex h-svh min-h-[30rem] flex-col",
            PageBand {
                task: task.clone(),
                position: place,
                total,
                is_favourite,
                on_toggle_favourite: toggle_favourite,
                on_previous: move |_| step(-1),
                on_next: move |_| step(1),
            }
            // The body is drawn anew when another task shows.
            for shown_key in [number] {
                div {
                    key: "{shown_key}",
                    class: "flex min-h-0 flex-1 flex-col overflow-y-auto @5xl:grid @5xl:grid-cols-[minmax(0,1fr)_20rem] @5xl:grid-rows-[minmax(0,1fr)] @5xl:overflow-hidden @7xl:grid-cols-[minmax(0,1fr)_22rem]",
                    div { class: "contents @5xl:block @5xl:min-h-0 @5xl:overflow-y-auto",
                        div { class: intro_class.clone(),
                            h1 { class: "text-[26px] leading-tight font-semibold text-balance",
                                "{task.title}"
                            }
                            p { class: "text-muted-foreground mt-2 text-[13px]", "{opened_line}" }
                        }
                        div { class: work_class.clone(),
                            DescriptionBlock {
                                paragraphs: task.description.clone(),
                                on_save: save_description,
                            }
                            ChildIssues {
                                items: task.children.clone(),
                                next_number,
                                on_change: change_children,
                            }
                            TaskFeed {
                                items: task.feed.clone(),
                                filter: feed_filter(),
                                on_filter_change: move |filter: FeedFilter| feed_filter.set(filter),
                                fresh_item_id: fresh_item_id(),
                                CommentComposer { on_submit: post_comment, class: "mt-5" }
                            }
                        }
                    }
                    aside {
                        aria_label: "Task properties",
                        class: rail_class.clone(),
                        RailSection { title: "Properties",
                            PropertyRows { task: task.clone(), on_patch: patch }
                        }
                        RailSection { title: "Time",
                            TimeSummary { task: task.clone() }
                        }
                        RailSection { title: "Details",
                            DetailRow { label: "Team", value: TEAM_NAME }
                            DetailRow { label: "Reporter", value: reporter.name }
                            DetailRow { label: "Created", value: created.clone() }
                            DetailRow { label: "Updated", value: updated.clone() }
                        }
                    }
                }
            }
        }
    }
}
