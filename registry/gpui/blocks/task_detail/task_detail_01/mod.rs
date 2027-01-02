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

use gpui::Role;
use ndekoui_gpui::page::PageKey;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::{html, page};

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

fn task_row_look() -> Look {
    Look::new()
        .flex()
        .h_11()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .px_3()
        .text_left()
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn current_row_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.06))
        .hover(|look| look.bg(theme().primary.opacity(0.08)))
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

fn header_meta_of(tasks: &[TaskDetail]) -> String {
    let count = count_label(tasks.len(), "task", "tasks");
    format!("Nov 2 to Nov 15 · {count}")
}

fn row_look_of(is_open: bool, shown: u32, number: u32) -> Look {
    let is_shown = shown == number;
    let is_current = is_open && is_shown;
    let current_look = is_current.then(|| current_row_look());
    let current_looks = current_look.unwrap_or_default();
    cn([task_row_look(), current_looks])
}

fn parent_line_of(parent: ParentTask) -> String {
    let key = key_of(parent.number);
    format!("Part of {key} {}", parent.title)
}

fn show_task(open_number: Signal<Option<u32>>, shown_number: Signal<u32>, number: u32) {
    open_number.set(Some(number));
    shown_number.set(number);
}

fn patch_task(tasks: Signal<Vec<TaskDetail>>, number: u32, changes: TaskPatch) {
    let mut all = tasks.write();
    replace_task(&mut all, number, move |item| patched_task(item, changes));
}

fn add_comment(tasks: Signal<Vec<TaskDetail>>, number: u32, comment: FeedItem) {
    let mut all = tasks.write();
    replace_task(&mut all, number, move |item| with_comment(item, comment));
}

#[derive(Clone, Copy)]
struct Walk {
    script: Script,
    listener: Task,
}

async fn walk_on_keys(
    script: Script,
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
    let script = follow_walk_script();
    let _ = script.send([has_previous, has_next]);
    let listener = spawn(walk_on_keys(script, tasks, open_number, shown_number));
    walk.set(Some(Walk { script, listener }));
}

pub struct TaskDetail01 {
    key: Key,
}

component!(TaskDetail01);
ndekoui_gpui::default_new!(TaskDetail01);

#[allow(dead_code)]
impl TaskDetail01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TaskDetail01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tasks = use_signal(window, cx, first_tasks);
        let open_number = use_signal(window, cx, || None::<u32>);
        let shown_number = use_signal(window, cx, || first_number_of(&tasks.peek()));
        let feed_filter = use_signal(window, cx, || FeedFilter::All);
        let fresh_item_id = use_signal(window, cx, || None::<String>);
        let walk = use_hook(window, cx, || CopyValue::new(None::<Walk>));
        use_effect(window, cx, {
            let open_number = open_number.clone();
            let shown_number = shown_number.clone();
            let tasks = tasks.clone();
            let walk = walk.clone();
            move || follow_walk(walk, tasks, open_number, shown_number)
        });
        use_drop(window, cx, move || stop_walk(walk));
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
        let step = {
            let open_number = open_number.clone();
            let shown_number = shown_number.clone();
            let tasks = tasks.clone();
            move |delta: i64| {
                let next = number_at(&tasks.peek(), position, delta);
                if let Some(next) = next {
                    show_task(open_number, shown_number, next);
                }
            }
        };
        let handle_open_change = {
            let open_number = open_number.clone();
            move |next_open: bool| {
                if !next_open {
                    open_number.set(None);
                }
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
        let parent_line = task.parent.map(parent_line_of);
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .min_h(vh(100.0))
                    .px_4()
                    .py_6()
                    .sm(|look| look.px_8().py_10()),
            )
            .child(
                div()
                    .look(Look::new().mx_auto().max_w(rems(42.0)))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Cycle 14"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(header_meta),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .children_look(|look| {
                                        look.not_last(|look| {
                                            look.border_b(theme().hairline)
                                                .border_color(theme().border)
                                        })
                                    })
                                    .mt_4()
                                    .overflow_hidden()
                                    .rounded(theme().radius_xl)
                                    .shadow_css(&[BoxShadow::new(
                                        px(0.0),
                                        px(1.0),
                                        black().opacity(0.04),
                                    )
                                    .blur_radius(px(2.0))]),
                            )
                            .role(Role::List)
                            .children(all.iter().map(|item| {
                                div().id(item.number.to_string()).child(
                                    html::button()
                                        .look(row_look_of(is_open, shown, item.number))
                                        .aria_haspopup("dialog")
                                        .on_click({
                                            let item_number = item.number;
                                            {
                                                let open_number = open_number.clone();
                                                let shown_number = shown_number.clone();
                                                move |_| {
                                                    show_task(
                                                        open_number,
                                                        shown_number,
                                                        item_number,
                                                    )
                                                }
                                            }
                                        })
                                        .child(StatusGlyph::new(item.status))
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .hidden()
                                                        .w(rems(3.5))
                                                        .flex_shrink_0()
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular()
                                                        .sm(|look| look.block()),
                                                )
                                                .child(key_of(item.number)),
                                        )
                                        .child(IssueTypeGem::new(item.kind))
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .min_w_0()
                                                        .flex_1()
                                                        .truncate()
                                                        .text_size(px(13.0)),
                                                )
                                                .child(item.title),
                                        )
                                        .child(PeopleStack::new(people_of(&item.assignee_ids))),
                                )
                            })),
                    ),
            )
            .child(
                Sheet::new()
                    .open(is_open)
                    .on_open_change(handle_open_change)
                    .child(
                        SheetContent::new()
                            .look(
                                Look::new()
                                    .w_calc(1.0, px(-16.0))
                                    .max_w(rems(42.0))
                                    .gap_0()
                                    .overflow_hidden()
                                    .p_0(),
                            )
                            .show_close_button(false)
                            .child(
                                DrawerBar::new()
                                    .position(place)
                                    .total(total)
                                    .link(link)
                                    .on_previous({
                                        let step = step.clone();
                                        move |_| step(-1)
                                    })
                                    .on_next(move |_| step(1)),
                            )
                            .children([number].into_iter().map(|shown_key| {
                                div()
                                    .id(shown_key.to_string())
                                    .look(
                                        Look::new()
                                            .container()
                                            .min_h_0()
                                            .flex_1()
                                            .overflow_y_scroll()
                                            .px_5()
                                            .pb_6(),
                                    )
                                    .child(TaskBand::new(task.clone()))
                                    .child(
                                        SheetTitle::new()
                                            .look(
                                                Look::new()
                                                    .mt_5()
                                                    .text_xl()
                                                    .line_height(relative(1.375))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance(),
                                            )
                                            .child(task.title),
                                    )
                                    .when_some(parent_line.clone(), |parent, line| {
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .mt_1()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(line),
                                        )
                                    })
                                    .child(
                                        div()
                                            .look(Look::new().mt_5())
                                            .child(PropertyRows::new(task.clone()).on_patch(patch)),
                                    )
                                    .child(
                                        div().look(Look::new().mt_8()).child(
                                            DescriptionBlock::new(task.description.clone())
                                                .on_save(save_description),
                                        ),
                                    )
                                    .child(
                                        div().look(Look::new().mt_8()).child(
                                            ChildIssues::new(task.children.clone())
                                                .next_number(next_number)
                                                .on_change(change_children),
                                        ),
                                    )
                                    .child(
                                        div().look(Look::new().mt_8()).child(
                                            TaskFeed::new(task.feed.clone(), feed_filter())
                                                .on_filter_change({
                                                    let feed_filter = feed_filter.clone();
                                                    move |filter: FeedFilter| {
                                                        feed_filter.set(filter)
                                                    }
                                                })
                                                .when_some(
                                                    fresh_item_id(),
                                                    |parent, fresh_item_id| {
                                                        parent.fresh_item_id(fresh_item_id)
                                                    },
                                                ),
                                        ),
                                    )
                            }))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .relative()
                                            .flex_shrink_0()
                                            .px_5()
                                            .pt_3()
                                            .pb_4()
                                            .before(|look| {
                                                look.gradient(
                                                    0.0,
                                                    &[
                                                        (theme().card, 0.0),
                                                        (theme().card.opacity(0.0), 1.0),
                                                    ],
                                                )
                                                .pointer_events_none()
                                                .absolute()
                                                .left_0()
                                                .right_0()
                                                .top_neg_4()
                                                .h_4()
                                            }),
                                    )
                                    .child(CommentComposer::new().on_submit(post_comment)),
                            ),
                    ),
            )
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
