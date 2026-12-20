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

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{EventTarget, HtmlElement};
use ndekoui_leptos::cn;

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

const IGNORED_KEY_TARGETS: &str =
    r#"input, textarea, select, [contenteditable="true"], [role="menu"]"#;

const COLUMN_PART: &str = "mx-auto w-full max-w-[46rem] px-4 @xl:px-8";

const RAIL: &str = "@5xl:hairline-l @5xl:border-border order-2 mt-6 @5xl:order-none @5xl:mx-0 @5xl:mt-0 @5xl:min-h-0 @5xl:max-w-none @5xl:overflow-y-auto @5xl:px-0";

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

/// A label and its value, in the rail's details.
#[component]
fn DetailRow(label: &'static str, #[prop(into)] value: Signal<String>) -> impl IntoView {
    view! {
        <div class="flex min-h-8 items-center gap-2 text-[13px]">
            <span class="text-muted-foreground w-[6.75rem] shrink-0">{label}</span>
            <span class="min-w-0 truncate">{value}</span>
        </div>
    }
}

/// The page's body for one task: the title and the work on the left, the
/// rail of properties, time and details on the right. It is drawn anew for
/// each task, as React's keyed body, so edits in progress start over.
#[component]
fn TaskBody(
    task: Signal<TaskDetail>,
    tasks: RwSignal<Vec<TaskDetail>>,
    feed_filter: RwSignal<FeedFilter>,
    fresh_item_id: RwSignal<Option<String>>,
    on_patch: Callback<TaskPatch>,
    on_post: Callback<String>,
) -> impl IntoView {
    let title = task.with_untracked(|current| current.title);
    let reporter_id = task.with_untracked(|current| current.reporter_id);
    let reporter = person_of(reporter_id);
    let created = task.with_untracked(|current| short_date_of(current.created_at));
    let opened_line = move || task.with(opened_line_of);
    let updated = Signal::derive(move || task.with(|current| short_date_of(&current.updated_at)));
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
    let intro_class = cn(&[COLUMN_PART, "order-1 pt-6 @5xl:pt-10"]);
    let work_class = cn(&[COLUMN_PART, "order-3 flex flex-col gap-10 pt-8 pb-12"]);
    let rail_class = cn(&[COLUMN_PART, RAIL]);
    view! {
        <div class="flex min-h-0 flex-1 flex-col overflow-y-auto @5xl:grid @5xl:grid-cols-[minmax(0,1fr)_20rem] @5xl:grid-rows-[minmax(0,1fr)] @5xl:overflow-hidden @7xl:grid-cols-[minmax(0,1fr)_22rem]">
            <div class="contents @5xl:block @5xl:min-h-0 @5xl:overflow-y-auto">
                <div class=intro_class>
                    <h1 class="text-[26px] leading-tight font-semibold text-balance">{title}</h1>
                    <p class="text-muted-foreground mt-2 text-[13px]">{opened_line}</p>
                </div>
                <div class=work_class>
                    <DescriptionBlock paragraphs=paragraphs on_save=save_description />
                    <ChildIssues
                        items=children
                        next_number=next_number
                        on_change=change_children
                    />
                    <TaskFeed
                        items=feed
                        filter=feed_filter
                        on_filter_change=change_filter
                        fresh_item_id=fresh_item_id
                    >
                        <CommentComposer on_submit=on_post class="mt-5" />
                    </TaskFeed>
                </div>
            </div>
            <aside aria-label="Task properties" class=rail_class>
                <RailSection title="Properties">
                    <PropertyRows task=task on_patch=on_patch />
                </RailSection>
                <RailSection title="Time">
                    <TimeSummary task=task />
                </RailSection>
                <RailSection title="Details">
                    <DetailRow label="Team" value=TEAM_NAME.to_string() />
                    <DetailRow label="Reporter" value=reporter.name.to_string() />
                    <DetailRow label="Created" value=created.clone() />
                    <DetailRow label="Updated" value=updated />
                </RailSection>
            </aside>
        </div>
    }
}

/// A task opened as its own page: a top bar with the way back, arrows and
/// J and K that walk the cycle, copies and a favourite star, the work on
/// the left and a rail of properties, time and details on the right.
#[component]
pub fn TaskDetail02() -> impl IntoView {
    let tasks = RwSignal::new(first_tasks());
    let first_number = tasks.with_untracked(|all| first_number_of(all));
    let shown_number = RwSignal::new(first_number);
    let feed_filter = RwSignal::new(FeedFilter::All);
    let fresh_item_id = RwSignal::new(None::<String>);
    let favourite_numbers = RwSignal::new(Vec::<u32>::new());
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
    let is_favourite = Signal::derive(move || {
        let number = current_number.get();
        favourite_numbers.with(|numbers| numbers.contains(&number))
    });

    // Effects never run on the server, which has no window to listen on.
    Effect::new(move |_| {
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
            shown_number.set(next);
        });
        on_cleanup(move || walk.remove());
    });

    let step = move |delta: i64| {
        let index = position.get_untracked();
        let next = tasks.with_untracked(|all| number_at(all, index, delta));
        if let Some(next) = next {
            shown_number.set(next);
        }
    };
    let previous = Callback::new(move |()| step(-1));
    let next = Callback::new(move |()| step(1));
    let toggle_favourite = Callback::new(move |()| {
        let number = current_number.get_untracked();
        favourite_numbers.update(|numbers| *numbers = toggled_favourites(numbers, number));
    });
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
                on_post=post_comment
            />
        }
    };
    view! {
        <div class="bg-background text-foreground @container flex h-svh min-h-[30rem] flex-col">
            <PageBand
                task=task_signal
                position=place
                total=total
                is_favourite=is_favourite
                on_toggle_favourite=toggle_favourite
                on_previous=previous
                on_next=next
            />
            {body}
        </div>
    }
}
