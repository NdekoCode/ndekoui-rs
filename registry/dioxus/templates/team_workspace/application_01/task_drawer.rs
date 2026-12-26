use dioxus::document::Eval;
use dioxus::prelude::*;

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

fn task_of(tasks: &[Task], shown_task_id: Option<u32>) -> Option<Task> {
    let number = shown_task_id?;
    let found = tasks.iter().find(|task| task.number == number);
    found.cloned()
}

fn shown_number_of(tasks: &[Task], shown_task_id: Option<u32>) -> Option<u32> {
    let number = shown_task_id?;
    let is_listed = tasks.iter().any(|task| task.number == number);
    is_listed.then_some(number)
}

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

fn number_at(walk: &[u32], position: usize, step: i64) -> Option<u32> {
    let start = position as i64;
    let index = start + step;
    let index = usize::try_from(index).ok()?;
    let found = walk.get(index);
    found.copied()
}

fn open_if_some(number: Option<u32>, on_open_task: EventHandler<u32>) {
    let Some(number) = number else {
        return;
    };
    on_open_task.call(number);
}

fn parent_line_of(parent: ParentTask) -> String {
    let key = key_of(parent.number);
    format!("Part of {key} {}", parent.title)
}

#[derive(Clone, Copy)]
struct Walk {
    script: Eval,
    listener: dioxus::core::Task,
}

async fn walk_on_keys(
    mut script: Eval,
    tasks: Signal<Vec<Task>>,
    sequence: Signal<Vec<u32>>,
    shown_task_id: Signal<Option<u32>>,
    on_open_task: EventHandler<u32>,
) {
    loop {
        let received = script.recv::<i64>().await;
        let Ok(step) = received else {
            return;
        };
        let shown_id = *shown_task_id.peek();
        let shown = shown_number_of(&tasks.peek(), shown_id);
        let walk = walk_of(&sequence.peek(), shown);
        let position = position_in(&walk, shown);
        let next = number_at(&walk, position, step);
        open_if_some(next, on_open_task);
    }
}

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

fn follow_walk(
    mut walk: CopyValue<Option<Walk>>,
    tasks: Signal<Vec<Task>>,
    sequence: Signal<Vec<u32>>,
    open_task_id: Signal<Option<u32>>,
    shown_task_id: Signal<Option<u32>>,
    on_open_task: EventHandler<u32>,
) {
    let is_open = open_task_id.read().is_some();
    let shown_id = shown_task_id();
    let shown = shown_number_of(&tasks.read(), shown_id);
    let ids = walk_of(&sequence.read(), shown);
    let position = position_in(&ids, shown);
    let has_previous = position > 0;
    let has_next = position + 1 < ids.len();
    stop_walk(walk);
    walk.set(None);
    if !is_open {
        return;
    }
    let script = document::eval(FOLLOW_WALK);
    let _ = script.send([has_previous, has_next]);
    let listener = spawn(walk_on_keys(
        script,
        tasks,
        sequence,
        shown_task_id,
        on_open_task,
    ));
    walk.set(Some(Walk { script, listener }));
}

#[component]
pub fn TaskDrawer(
    tasks: Signal<Vec<Task>>,
    sequence: Signal<Vec<u32>>,
    open_task_id: Signal<Option<u32>>,
    shown_task_id: Signal<Option<u32>>,
    on_open_task: EventHandler<u32>,
    on_close: EventHandler<()>,
    on_patch: EventHandler<(u32, TaskPatch)>,
    on_comment: EventHandler<(u32, FeedItem)>,
) -> Element {
    let mut feed_filter = use_signal(|| FeedFilter::All);
    let mut fresh_item_id = use_signal(|| None::<String>);
    let walk = use_hook(|| CopyValue::new(None::<Walk>));
    use_effect(move || {
        follow_walk(
            walk,
            tasks,
            sequence,
            open_task_id,
            shown_task_id,
            on_open_task,
        );
    });
    use_drop(move || stop_walk(walk));
    let all = tasks();
    let found = task_of(&all, shown_task_id());
    let Some(task) = found else {
        return rsx! {};
    };
    let number = task.number;
    let is_open = open_task_id.read().is_some();
    let ids = walk_of(&sequence.read(), Some(number));
    let position = position_in(&ids, Some(number));
    let previous_number = number_at(&ids, position, -1);
    let next_task_number = number_at(&ids, position, 1);
    let total = ids.len();
    let place = position + 1;
    let link = task_url_of(number);
    let next_number = next_number_of(&all);
    let handle_open_change = move |next_open: bool| {
        if !next_open {
            on_close.call(());
        }
    };
    let patch = move |changes: TaskPatch| on_patch.call((number, changes));
    let save_description = move |description: Vec<String>| {
        on_patch.call((number, TaskPatch::Description(description)));
    };
    let change_children = move |items: Vec<ChildIssue>| {
        on_patch.call((number, TaskPatch::Children(items)));
    };
    let post_comment = move |body: String| {
        let comment = comment_of(body);
        fresh_item_id.set(Some(comment.id.clone()));
        on_comment.call((number, comment));
        let is_history = *feed_filter.peek() == FeedFilter::History;
        if is_history {
            feed_filter.set(FeedFilter::All);
        }
    };
    let parent_line = task.parent.map(parent_line_of);
    rsx! {
        Sheet { open: is_open, on_open_change: handle_open_change,
            SheetContent {
                show_close_button: false,
                class: "w-[calc(100%-1rem)] max-w-[42rem] gap-0 overflow-hidden p-0",
                DrawerBar {
                    position: place,
                    total,
                    link,
                    on_previous: move |_| open_if_some(previous_number, on_open_task),
                    on_next: move |_| open_if_some(next_task_number, on_open_task),
                }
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
