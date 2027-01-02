use gpui::Empty;
use ndekoui_gpui::page;
use ndekoui_gpui::page::PageKey;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;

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
    script: Script,
    listener: ndekoui_gpui::state::Task,
}

async fn walk_on_keys(
    script: Script,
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
        open_if_some(next, on_open_task.clone());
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
    let script = follow_walk_script();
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

pub struct TaskDrawer {
    key: Key,
    tasks: Signal<Vec<Task>>,
    sequence: Signal<Vec<u32>>,
    open_task_id: Signal<Option<u32>>,
    shown_task_id: Signal<Option<u32>>,
    on_open_task: EventHandler<u32>,
    on_close: EventHandler<()>,
    on_patch: EventHandler<(u32, TaskPatch)>,
    on_comment: EventHandler<(u32, FeedItem)>,
}

component!(TaskDrawer);

#[allow(dead_code)]
impl TaskDrawer {
    #[track_caller]
    pub fn new(
        tasks: Signal<Vec<Task>>,
        sequence: Signal<Vec<u32>>,
        open_task_id: Signal<Option<u32>>,
        shown_task_id: Signal<Option<u32>>,
    ) -> Self {
        Self {
            key: Key::here(),
            tasks,
            sequence,
            open_task_id,
            shown_task_id,
            on_open_task: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
            on_patch: Callback::new(|_| {}),
            on_comment: Callback::new(|_| {}),
        }
    }

    pub fn on_open_task(mut self, on_open_task: impl Fn(u32) + 'static) -> Self {
        self.on_open_task = Callback::new(on_open_task);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }

    pub fn on_patch(mut self, on_patch: impl Fn((u32, TaskPatch)) + 'static) -> Self {
        self.on_patch = Callback::new(on_patch);
        self
    }

    pub fn on_comment(mut self, on_comment: impl Fn((u32, FeedItem)) + 'static) -> Self {
        self.on_comment = Callback::new(on_comment);
        self
    }
}

impl RenderOnce for TaskDrawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            tasks,
            sequence,
            open_task_id,
            shown_task_id,
            on_open_task,
            on_close,
            on_patch,
            on_comment,
            ..
        } = self;

        let feed_filter = use_signal(window, cx, || FeedFilter::All);
        let fresh_item_id = use_signal(window, cx, || None::<String>);
        let walk = use_hook(window, cx, || CopyValue::new(None::<Walk>));
        use_effect(window, cx, {
            let on_open_task = on_open_task.clone();
            let open_task_id = open_task_id.clone();
            let sequence = sequence.clone();
            let shown_task_id = shown_task_id.clone();
            let tasks = tasks.clone();
            let walk = walk.clone();
            move || {
                follow_walk(
                    walk,
                    tasks,
                    sequence,
                    open_task_id,
                    shown_task_id,
                    on_open_task.clone(),
                );
            }
        });
        use_drop(window, cx, move || stop_walk(walk));
        let all = tasks();
        let found = task_of(&all, shown_task_id());
        let Some(task) = found else {
            return Empty.into_any_element();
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
        let patch = {
            let number = number.clone();
            let on_patch = on_patch.clone();
            move |changes: TaskPatch| on_patch.call((number, changes))
        };
        let save_description = {
            let number = number.clone();
            let on_patch = on_patch.clone();
            move |description: Vec<String>| {
                on_patch.call((number, TaskPatch::Description(description)));
            }
        };
        let change_children = {
            let number = number.clone();
            move |items: Vec<ChildIssue>| {
                on_patch.call((number, TaskPatch::Children(items)));
            }
        };
        let post_comment = {
            let feed_filter = feed_filter.clone();
            let fresh_item_id = fresh_item_id.clone();
            let number = number.clone();
            move |body: String| {
                let comment = comment_of(body);
                fresh_item_id.set(Some(comment.id.clone()));
                on_comment.call((number, comment));
                let is_history = *feed_filter.peek() == FeedFilter::History;
                if is_history {
                    feed_filter.set(FeedFilter::All);
                }
            }
        };
        let parent_line = task.parent.map(parent_line_of);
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
                                let on_open_task = on_open_task.clone();
                                move |_| open_if_some(previous_number, on_open_task.clone())
                            })
                            .on_next(move |_| open_if_some(next_task_number, on_open_task.clone())),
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
                                    .child(task.title.clone()),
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
                                    .child(PropertyRows::new(task.clone()).on_patch(patch.clone())),
                            )
                            .child(
                                div().look(Look::new().mt_8()).child(
                                    DescriptionBlock::new(task.description.clone())
                                        .on_save(save_description.clone()),
                                ),
                            )
                            .child(
                                div().look(Look::new().mt_8()).child(
                                    ChildIssues::new(task.children.clone())
                                        .next_number(next_number)
                                        .on_change(change_children.clone()),
                                ),
                            )
                            .child(
                                div().look(Look::new().mt_8()).child(
                                    TaskFeed::new(task.feed.clone(), feed_filter())
                                        .on_filter_change({
                                            let feed_filter = feed_filter.clone();
                                            move |filter: FeedFilter| feed_filter.set(filter)
                                        })
                                        .when_some(fresh_item_id(), |parent, fresh_item_id| {
                                            parent.fresh_item_id(fresh_item_id)
                                        }),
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
            )
            .into_any_element()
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
