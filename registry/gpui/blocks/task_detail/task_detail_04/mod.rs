pub mod comment_composer;
pub mod conversation_pane;
pub mod data;
pub mod motion_parts;
pub mod subtask_panel;
pub mod work_glyphs;
pub mod work_model;

use gpui::Role;
use ndekoui_gpui::icons::ChevronRightIcon;
use ndekoui_gpui::prelude::*;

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

fn conversation_look() -> Look {
    Look::new()
        .max_lg(|look| look.min_h(rems(28.0)))
        .lg(|look| look.sticky().top_8().h(vh(100.0) + px(-64.0)))
}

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

fn main_look_of(pane: &str) -> Look {
    if pane != TASK_PANE {
        return cn([
            Look::new().min_w_0(),
            Look::new().max_lg(|look| look.hidden()),
        ]);
    }
    Look::new().min_w_0()
}

fn conversation_look_of(pane: &str) -> Look {
    if pane != CONVERSATION_PANE {
        return cn([
            conversation_look(),
            Look::new().max_lg(|look| look.hidden()),
        ]);
    }
    conversation_look()
}

struct FactsLine {
    key: Key,
}

component!(FactsLine);

impl FactsLine {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FactsLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let people = assignees_of();
        let assignee_names = assignee_names_of(&people);
        let status_name = status_name_of(TASK.status);
        let due_label = due_label_of(TASK.due);
        div()
            .look(
                Look::new()
                    .mt_4()
                    .grid()
                    .grid_columns(&[Track::Rem(6.5), Track::Fr(1.0)])
                    .gap_x_3()
                    .gap_y_2p5()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child("Status"),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1p5())
                    .child(StatusGlyph::new(TASK.status))
                    .child(status_name),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child("Assignees"),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().items_center().gap_2())
                    .child(PeopleStack::new(people))
                    .child(div().look(Look::new().truncate()).child(assignee_names)),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child("Due"),
            )
            .child(div().look(Look::new().tabular()).child(due_label))
    }
}

struct SubtaskSection {
    key: Key,
    subtasks: Vec<Subtask>,
    on_toggle: EventHandler<String>,
    on_add: EventHandler<String>,
}

component!(SubtaskSection);

impl SubtaskSection {
    #[track_caller]
    pub fn new(subtasks: Vec<Subtask>) -> Self {
        Self {
            key: Key::here(),
            subtasks,
            on_toggle: Callback::new(|_| {}),
            on_add: Callback::new(|_| {}),
        }
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(String) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_add(mut self, on_add: impl Fn(String) + 'static) -> Self {
        self.on_add = Callback::new(on_add);
        self
    }
}

impl RenderOnce for SubtaskSection {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            subtasks,
            on_toggle,
            on_add,
            ..
        } = self;

        let done_count = done_count_of(&subtasks);
        let total = subtasks.len();
        div()
            .look(Look::new().mt_8())
            .role(Role::Region)
            .aria_label("Sub-tasks")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2().px_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Sub-tasks"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(ProgressRing::new().done(done_count).total(total))
                            .child(
                                div()
                                    .look(Look::new().flex().tabular())
                                    .data("aria-hidden", true)
                                    .child(RollingCount::new().value(done_count))
                                    .child("/")
                                    .child(RollingCount::new().value(total)),
                            )
                            .child(
                                div()
                                    .look(Look::new().sr_only())
                                    .child(format!("{done_count} of {total} done")),
                            ),
                    ),
            )
            .child(
                div().look(Look::new().mt_2()).child(
                    SubtaskPanel::new(subtasks)
                        .on_toggle(move |event| on_toggle.call(event))
                        .on_add(move |event| on_add.call(event)),
                ),
            )
    }
}

fn answer(
    timeouts: Timeouts,
    work: Signal<WorkState>,
    typing: Signal<Option<Typing>>,
    reply: TaskComment,
    reply_index: usize,
) {
    let typing_id = format!("reply-{reply_index}");
    let shown = Typing {
        id: typing_id.clone(),
        author_id: reply.author_id,
    };
    let start_typing = {
        let timeouts = timeouts.clone();
        move || {
            typing.set(Some(shown));
            let arrive = {
                let reply = reply.clone();
                let typing = typing.clone();
                let typing_id = typing_id.clone();
                let work = work.clone();
                move || {
                    let arrived = TaskComment {
                        id: typing_id,
                        seq: next_seq(),
                        ..reply
                    };
                    typing.set(None);
                    let next = with_comment(&work.peek(), arrived);
                    work.set(next);
                }
            };
            timeouts.schedule(arrive, TYPING_LASTS_MS);
        }
    };
    timeouts.schedule(start_typing, TYPING_STARTS_AFTER_MS);
}

pub struct TaskDetail04 {
    key: Key,
}

component!(TaskDetail04);
ndekoui_gpui::default_new!(TaskDetail04);

#[allow(dead_code)]
impl TaskDetail04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TaskDetail04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let work = use_signal(window, cx, first_state);
        let typing = use_signal(window, cx, || None::<Typing>);
        let replies_used = use_signal(window, cx, || 0usize);
        let pane = use_signal(window, cx, || TASK_PANE.to_string());
        let timeouts = use_timeouts(window, cx);
        let current = work();
        let comment_count = current.comments.len();
        let shown_pane = pane();
        let main_look = main_look_of(&shown_pane);
        let own_conversation_look = conversation_look_of(&shown_pane);
        let change = move |next: String| {
            if is_pane(&next) {
                pane.set(next);
            }
        };
        let toggle = {
            let work = work.clone();
            move |subtask_id: String| {
                let next = toggled_subtask(&work.peek(), &subtask_id);
                work.set(next);
            }
        };
        let add = {
            let work = work.clone();
            move |title: String| {
                let next = added_subtask(&work.peek(), &title);
                work.set(next);
            }
        };
        let post = {
            let typing = typing.clone();
            move |body: String| {
                let next = posted_comment(&work.peek(), &body);
                work.set(next);
                let used = *replies_used.peek();
                let replies = later_replies();
                let found = replies.get(used);
                let Some(reply) = found.cloned() else {
                    return;
                };
                replies_used.set(used + 1);
                answer(timeouts, work, typing, reply, used);
            }
        };
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .min_h(vh(100.0))
                    .px_4()
                    .py_6()
                    .sm(|look| look.px_8())
                    .lg(|look| look.py_8()),
            )
            .child(
                div()
                    .look(Look::new().mx_auto().max_w(rems(72.0)))
                    .child(
                        Tabs::new()
                            .look(Look::new().mb_5().lg(|look| look.hidden()))
                            .value(shown_pane)
                            .on_value_change(change)
                            .child(
                                TabsList::new()
                                    .variant(TabsListVariant::Segmented)
                                    .aria_label("Part of the task to show")
                                    .child(TabsTab::new().value(TASK_PANE).child("Task"))
                                    .child(
                                        TabsTab::new()
                                            .value(CONVERSATION_PANE)
                                            .child("Conversation")
                                            .child(
                                                RollingCount::new()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .value(comment_count),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().gap_8().lg(|look| {
                                look.grid_columns(&[Track::Fr(1.0), Track::Rem(24.0)])
                                    .items_start()
                            }))
                            .child(
                                div()
                                    .look(main_look)
                                    .role(Role::Main)
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex()
                                                    .items_center()
                                                    .gap_1()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .role(Role::Navigation)
                                            .aria_label("Breadcrumb")
                                            .child(div().child(TASK.project))
                                            .child(
                                                ChevronRightIcon::new().look(Look::new().size_3()),
                                            )
                                            .child(
                                                div().look(Look::new().tabular()).child(TASK.key),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .mt_2()
                                                    .text_xl()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance()
                                                    .sm(|look| {
                                                        look.text_2xl().line_height(rems(2.0))
                                                    }),
                                            )
                                            .child(TASK.title),
                                    )
                                    .child(FactsLine::new())
                                    .child(
                                        div()
                                            .look(Look::new().mt_8())
                                            .role(Role::Region)
                                            .aria_label("Description")
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child("Description"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .mt_2()
                                                            .text_size(px(13.0))
                                                            .line_height(relative(1.625)),
                                                    )
                                                    .child(TASK.description),
                                            ),
                                    )
                                    .child(
                                        SubtaskSection::new(current.subtasks.clone())
                                            .on_toggle(toggle)
                                            .on_add(add),
                                    ),
                            )
                            .child(
                                ConversationPane::new(
                                    current.comments.clone(),
                                    current.events.clone(),
                                )
                                .look(own_conversation_look)
                                .when_some(typing(), |parent, typing| parent.typing(typing))
                                .on_post(post),
                            ),
                    ),
            )
    }
}
