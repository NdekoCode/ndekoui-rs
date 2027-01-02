pub mod activity_panel;
pub mod comment_composer;
pub mod comment_panel;
pub mod data;
pub mod motion_parts;
pub mod subtask_panel;
pub mod work_glyphs;
pub mod work_model;

use gpui::Role;
use ndekoui_gpui::icons::ChevronRightIcon;
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

use self::activity_panel::ActivityPanel;
use self::comment_composer::CommentComposer;
use self::comment_panel::CommentPanel;
use self::data::{Person, TASK, first_comments, first_events, first_subtasks};
use self::motion_parts::{RollingCount, height_presence_of};
use self::subtask_panel::SubtaskPanel;
use self::work_glyphs::{PeopleStack, ProgressRing, StatusGlyph, status_name_of};
use self::work_model::{
    WorkState, added_subtask, done_count_of, due_label_of, person_of, posted_comment,
    toggled_subtask,
};

const SUBTASKS_TAB: &str = "subtasks";

const COMMENTS_TAB: &str = "comments";

const ACTIVITY_TAB: &str = "activity";

fn first_state() -> WorkState {
    WorkState {
        subtasks: first_subtasks(),
        comments: first_comments(),
        events: first_events(),
    }
}

fn is_work_tab(value: &str) -> bool {
    let is_subtasks = value == SUBTASKS_TAB;
    let is_comments = value == COMMENTS_TAB;
    let is_activity = value == ACTIVITY_TAB;
    is_subtasks || is_comments || is_activity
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

struct TaskHeader {
    key: Key,
}

component!(TaskHeader);

impl TaskHeader {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TaskHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let people = assignees_of();
        let assignee_names = assignee_names_of(&people);
        let status_name = status_name_of(TASK.status);
        let due_label = due_label_of(TASK.due);
        div()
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
                    .child(ChevronRightIcon::new().look(Look::new().size_3()))
                    .child(div().look(Look::new().tabular()).child(TASK.key)),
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
                            .sm(|look| look.text_2xl().line_height(rems(2.0))),
                    )
                    .child(TASK.title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_3()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_4()
                            .gap_y_2()
                            .text_size(px(13.0)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .flex()
                                    .items_center()
                                    .gap_1p5(),
                            )
                            .child(StatusGlyph::new(TASK.status))
                            .child(status_name),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(PeopleStack::new(people))
                            .child(assignee_names),
                    )
                    .child(div().look(Look::new().tabular()).child(due_label)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mt_4()
                            .text_size(px(13.0))
                            .line_height(relative(1.625)),
                    )
                    .child(TASK.description),
            )
    }
}

pub struct TaskDetail03 {
    key: Key,
}

component!(TaskDetail03);
ndekoui_gpui::default_new!(TaskDetail03);

#[allow(dead_code)]
impl TaskDetail03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TaskDetail03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let work = use_signal(window, cx, first_state);
        let tab = use_signal(window, cx, || SUBTASKS_TAB.to_string());
        let current = work();
        let done_count = done_count_of(&current.subtasks);
        let total = current.subtasks.len();
        let comment_count = current.comments.len();
        let event_count = current.events.len();
        let shown_tab = tab();
        let is_comments_tab = shown_tab == COMMENTS_TAB;
        let composer_motion = height_presence_of(should_reduce_motion());
        let composer = use_presence(window, cx, is_comments_tab, composer_motion);
        let change = move |next: String| {
            if is_work_tab(&next) {
                tab.set(next);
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
        let post = move |body: String| {
            let next = posted_comment(&work.peek(), &body);
            work.set(next);
        };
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
                    .child(TaskHeader::new())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .mt_6()
                                    .rounded(theme().radius_xl)
                                    .shadow_css(
                                        &[
                                            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                                .blur_radius(px(2.0)),
                                        ],
                                    ),
                            )
                            .child(
                                Tabs::new()
                                    .look(Look::new().gap_0())
                                    .value(shown_tab)
                                    .on_value_change(change)
                                    .child(
                                        div()
                                            .look(
                                                Look::new().px_3().pt_3().sm(|look| look.px_4().pt_4()),
                                            )
                                            .child(
                                                TabsList::new()
                                                    .look(Look::new().max_w_full())
                                                    .variant(TabsListVariant::Segmented)
                                                    .aria_label("Work on this task")
                                                    .child(
                                                        TabsTab::new()
                                                            .value(SUBTASKS_TAB)
                                                            .child(
                                                                div()
                                                                    .look(Look::new().hidden().sm(|look| look.flex()))
                                                                    .child(ProgressRing::new().done(done_count).total(total)),
                                                            )
                                                            .child("Sub-tasks")
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(theme().muted_foreground)
                                                                            .flex()
                                                                            .text_xs()
                                                                            .line_height(rems(1.0))
                                                                            .tabular(),
                                                                    )
                                                                    .child(RollingCount::new().value(done_count))
                                                                    .child("/")
                                                                    .child(RollingCount::new().value(total)),
                                                            ),
                                                    )
                                                    .child(
                                                        TabsTab::new()
                                                            .value(COMMENTS_TAB)
                                                            .child("Comments")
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
                                                    )
                                                    .child(
                                                        TabsTab::new()
                                                            .value(ACTIVITY_TAB)
                                                            .child("Activity")
                                                            .child(
                                                                RollingCount::new()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(theme().muted_foreground)
                                                                            .text_xs()
                                                                            .line_height(rems(1.0)),
                                                                    )
                                                                    .value(event_count),
                                                            ),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        AnimatedSize::new()
                                            .child(
                                                div()
                                                    .look(Look::new().px_3().py_3().sm(|look| look.px_4()))
                                                    .child(
                                                        TabsPanel::new()
                                                            .value(SUBTASKS_TAB)
                                                            .child(
                                                                SubtaskPanel::new(current.subtasks.clone())
                                                                    .on_toggle(toggle)
                                                                    .on_add(add),
                                                            ),
                                                    )
                                                    .child(
                                                        TabsPanel::new()
                                                            .value(COMMENTS_TAB)
                                                            .child(CommentPanel::new(current.comments.clone())),
                                                    )
                                                    .child(
                                                        TabsPanel::new()
                                                            .value(ACTIVITY_TAB)
                                                            .child(ActivityPanel::new(current.events.clone())),
                                                    ),
                                            ),
                                    )
                                    .when(
                                        composer.is_mounted(),
                                        |parent| {
                                            parent
                                                .child(
                                                    div()
                                                        .look(cn([Look::new().overflow_hidden(), composer.look()]))
                                                        .child(
                                                            CommentComposer::new()
                                                                .look(
                                                                    Look::new().px_3().pb_3().sm(|look| look.px_4().pb_4()),
                                                                )
                                                                .on_submit(post),
                                                        )
                                                        .carried(composer),
                                                )
                                        },
                                    ),
                            ),
                    ),
            )
    }
}
