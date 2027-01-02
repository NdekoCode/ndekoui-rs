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

use gpui::Role;
use ndekoui_gpui::page;
use ndekoui_gpui::page::PageKey;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;

use crate::components::hooks::use_is_narrow::use_is_narrow;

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

fn column_part_look() -> Look {
    Look::new()
        .mx_auto()
        .w_full()
        .max_w(rems(46.0))
        .px_4()
        .at_container(px(576.0), |look| look.px_8())
}

/// Under this width, the properties stand between the title and the description.
const RAIL_BELOW_REM: f64 = 64.0;

fn rail_look() -> Look {
    Look::new().mt_6().at_container(px(1024.0), |look| {
        look.hairline_l()
            .border_color(theme().border)
            .mx_0()
            .mt_0()
            .min_h_0()
            .max_w_auto()
            .overflow_y_scroll()
            .px_0()
    })
}

fn position_of(tasks: &[TaskDetail], number: u32) -> usize {
    let found = tasks.iter().position(|task| task.number == number);
    found.unwrap_or(0)
}

fn task_at(tasks: &[TaskDetail], position: usize) -> TaskDetail {
    tasks[position].clone()
}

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

fn patch_task(tasks: Signal<Vec<TaskDetail>>, number: u32, changes: TaskPatch) {
    let mut all = tasks.write();
    replace_task(&mut all, number, move |item| patched_task(item, changes));
}

fn add_comment(tasks: Signal<Vec<TaskDetail>>, number: u32, comment: FeedItem) {
    let mut all = tasks.write();
    replace_task(&mut all, number, move |item| with_comment(item, comment));
}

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

#[derive(Clone, Copy)]
struct Walk {
    script: Script,
    listener: Task,
}

async fn walk_on_keys(script: Script, tasks: Signal<Vec<TaskDetail>>, shown_number: Signal<u32>) {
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
    walk: CopyValue<Option<Walk>>,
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
    let script = follow_walk_script();
    let _ = script.send([has_previous, has_next]);
    let listener = spawn(walk_on_keys(script, tasks, shown_number));
    walk.set(Some(Walk { script, listener }));
}

struct DetailRow {
    key: Key,
    label: &'static str,
    value: String,
}

component!(DetailRow);

impl DetailRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: String::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }
}

impl RenderOnce for DetailRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, value, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_8()
                    .items_center()
                    .gap_2()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w(rems(6.75))
                            .flex_shrink_0(),
                    )
                    .child(label),
            )
            .child(div().look(Look::new().min_w_0().truncate()).child(value))
    }
}

pub struct TaskDetail02 {
    key: Key,
}

component!(TaskDetail02);
ndekoui_gpui::default_new!(TaskDetail02);

#[allow(dead_code)]
impl TaskDetail02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TaskDetail02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tasks = use_signal(window, cx, first_tasks);
        let shown_number = use_signal(window, cx, || first_number_of(&tasks.peek()));
        let feed_filter = use_signal(window, cx, || FeedFilter::All);
        let fresh_item_id = use_signal(window, cx, || None::<String>);
        let favourite_numbers = use_signal(window, cx, Vec::<u32>::new);
        let walk = use_hook(window, cx, || CopyValue::new(None::<Walk>));
        use_effect(window, cx, {
            let shown_number = shown_number.clone();
            let tasks = tasks.clone();
            let walk = walk.clone();
            move || follow_walk(walk, tasks, shown_number)
        });
        use_drop(window, cx, move || stop_walk(walk));
        let page_box = use_is_narrow(window, cx, RAIL_BELOW_REM);
        let is_narrow = page_box.is_narrow();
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
        let intro_look = cn([
            column_part_look(),
            Look::new()
                .pt_6()
                .at_container(px(1024.0), |look| look.pt_10()),
        ]);
        let work_look = cn([
            column_part_look(),
            Look::new().flex().flex_col().gap_10().pt_8().pb_12(),
        ]);
        let own_rail_look = cn([column_part_look(), rail_look()]);
        let step = {
            let tasks = tasks.clone();
            move |delta: i64| {
                let next = number_at(&tasks.peek(), position, delta);
                if let Some(next) = next {
                    shown_number.set(next);
                }
            }
        };
        let toggle_favourite = {
            let number = number.clone();
            move |_: ()| {
                let next = toggled_favourites(&favourite_numbers.peek(), number);
                favourite_numbers.set(next);
            }
        };
        let patch = {
            let number = number.clone();
            let tasks = tasks.clone();
            move |changes: TaskPatch| patch_task(tasks, number, changes)
        };
        let save_description = {
            let number = number.clone();
            let tasks = tasks.clone();
            move |description: Vec<String>| {
                patch_task(tasks, number, TaskPatch::Description(description));
            }
        };
        let change_children = {
            let number = number.clone();
            let tasks = tasks.clone();
            move |items: Vec<ChildIssue>| {
                patch_task(tasks, number, TaskPatch::Children(items));
            }
        };
        let post_comment = {
            let feed_filter = feed_filter.clone();
            let fresh_item_id = fresh_item_id.clone();
            let number = number.clone();
            move |body: String| {
                let comment = comment_of(body);
                fresh_item_id.set(Some(comment.id.clone()));
                add_comment(tasks, number, comment);
                let is_history = *feed_filter.peek() == FeedFilter::History;
                if is_history {
                    feed_filter.set(FeedFilter::All);
                }
            }
        };
        div()
            .child(page_box.probe())
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .flex()
                    .h(vh(100.0))
                    .min_h(rems(30.0))
                    .flex_col(),
            )
            .child(
                PageBand::new(task.clone())
                    .position(place)
                    .total(total)
                    .is_favourite(is_favourite)
                    .on_toggle_favourite(toggle_favourite)
                    .on_previous({
                        let step = step.clone();
                        move |_| step(-1)
                    })
                    .on_next(move |_| step(1)),
            )
            .children([number].into_iter().map(|shown_key| {
                let intro = div()
                    .look(intro_look.clone())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(26.0))
                                    .line_height(relative(1.25))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child(task.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mt_2()
                                    .text_size(px(13.0)),
                            )
                            .child(opened_line.clone()),
                    );
                let work = div()
                    .look(work_look.clone())
                    .child(
                        DescriptionBlock::new(task.description.clone()).on_save(save_description),
                    )
                    .child(
                        ChildIssues::new(task.children.clone())
                            .next_number(next_number)
                            .on_change(change_children),
                    )
                    .child(
                        TaskFeed::new(task.feed.clone(), feed_filter())
                            .on_filter_change({
                                let feed_filter = feed_filter.clone();
                                move |filter: FeedFilter| feed_filter.set(filter)
                            })
                            .when_some(fresh_item_id(), |parent, fresh_item_id| {
                                parent.fresh_item_id(fresh_item_id)
                            })
                            .child(
                                CommentComposer::new()
                                    .look(Look::new().mt_5())
                                    .on_submit(post_comment),
                            ),
                    );
                let rail = div()
                    .look(own_rail_look.clone())
                    .role(Role::Complementary)
                    .aria_label("Task properties")
                    .child(
                        RailSection::new()
                            .title("Properties")
                            .child(PropertyRows::new(task.clone()).on_patch(patch)),
                    )
                    .child(
                        RailSection::new()
                            .title("Time")
                            .child(TimeSummary::new(task.clone())),
                    )
                    .child(
                        RailSection::new()
                            .title("Details")
                            .child(DetailRow::new().label("Team").value(TEAM_NAME))
                            .child(DetailRow::new().label("Reporter").value(reporter.name))
                            .child(DetailRow::new().label("Created").value(created.clone()))
                            .child(DetailRow::new().label("Updated").value(updated.clone())),
                    );
                div()
                    .id(shown_key.to_string())
                    .look(
                        Look::new()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .overflow_y_scroll()
                            .at_container(px(1024.0), |look| {
                                look.grid()
                                    .grid_columns(&[Track::Fr(1.0), Track::Rem(20.0)])
                                    .grid_rows(1)
                                    .overflow_hidden()
                            })
                            .at_container(px(1280.0), |look| {
                                look.grid_columns(&[Track::Fr(1.0), Track::Rem(22.0)])
                            }),
                    )
                    .map(|parent| {
                        if is_narrow {
                            return parent.child(intro).child(rail).child(work);
                        }
                        let column = div()
                            .look(Look::new().min_h_0().overflow_y_scroll())
                            .child(intro)
                            .child(work);
                        parent.child(column).child(rail)
                    })
            }))
    }
}

fn walk_step_of(pressed: &PageKey) -> i64 {
    if pressed.is_letter("j") {
        return 1;
    }
    if pressed.is_letter("k") {
        return -1;
    }
    0
}

pub(super) fn follow_walk_script() -> Script {
    Script::run(|item| async move {
        let Ok([has_previous, has_next]) = item.recv::<[bool; 2]>().await else {
            return;
        };
        let _keys = page::page_keys(move |pressed| {
            let is_ignored = pressed.is_typing || pressed.is_in_menu || !pressed.is_bare();
            if is_ignored {
                return false;
            }
            let step = walk_step_of(pressed);
            let can_step = match step {
                1 => has_next,
                -1 => has_previous,
                _ => false,
            };
            if can_step {
                let _ = item.send(step);
            }
            can_step
        });
        let _ = item.recv::<bool>().await;
    })
}
