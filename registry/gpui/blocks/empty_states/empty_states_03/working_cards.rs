use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::checkbox::Checkbox;

use super::dashboard_card::DashboardCard;
use super::data::{OPEN_TASKS, OpenTask, Person, TEAM, TeamMember};
use super::people::person_of;

fn task_title_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .truncate()
        .text_size(px(13.0))
}

fn done_task_title_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .truncate()
        .text_size(px(13.0))
        .text_color(theme().muted_foreground)
        .line_through()
}

const NO_FOCUS: &str = "No task in progress";

fn with_done(tasks: &[OpenTask], task_id: &str, is_done: bool) -> Vec<OpenTask> {
    let updated = tasks.iter().map(|task| {
        if task.id != task_id {
            return *task;
        }
        OpenTask { is_done, ..*task }
    });
    updated.collect()
}

fn open_count_of(tasks: &[OpenTask]) -> usize {
    let open = tasks.iter().filter(|task| !task.is_done);
    open.count()
}

fn task_title_look_of(is_done: bool) -> Look {
    if is_done {
        return done_task_title_look();
    }
    task_title_look()
}

pub struct PersonAvatar {
    key: Key,
    person: &'static Person,
}

component!(PersonAvatar);

#[allow(dead_code)]
impl PersonAvatar {
    #[track_caller]
    pub fn new(person: &'static Person) -> Self {
        Self {
            key: Key::here(),
            person,
        }
    }
}

impl RenderOnce for PersonAvatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { person, .. } = self;

        Avatar::new()
            .look(Look::new().size_6().text_size(px(10.0)))
            .seed(person.name)
    }
}

pub struct OpenTasksCard {
    key: Key,
}

component!(OpenTasksCard);
ndekoui_gpui::default_new!(OpenTasksCard);

#[allow(dead_code)]
impl OpenTasksCard {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for OpenTasksCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tasks = use_signal(window, cx, || OPEN_TASKS.to_vec());
        let open_count = open_count_of(&tasks.read());
        let open_count_value = open_count as f64;
        let shown = tasks();
        DashboardCard::new()
            .title("Your open tasks")
            .meta(
                div()
                    .look(Look::new().flex().items_center().gap_1().tabular())
                    .child(MotionNumber::new().value(open_count_value))
                    .child(" open")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().mx_neg_1p5().flex().flex_col())
                    .role(Role::List)
                    .children(shown.into_iter().map(|task| {
                        div().id(task.id).child(
                            html::label()
                                .look(
                                    Look::new()
                                        .flex()
                                        .h_9()
                                        .cursor_pointer()
                                        .items_center()
                                        .gap_2p5()
                                        .rounded(theme().radius_md)
                                        .px_1p5()
                                        .hover(|look| look.bg(theme().foreground.opacity(0.03))),
                                )
                                .child(Checkbox::new().checked(task.is_done).on_checked_change({
                                    let task = task.clone();
                                    let tasks = tasks.clone();
                                    move |checked: bool| {
                                        tasks.with_mut(|current| {
                                            *current = with_done(current, task.id, checked);
                                        });
                                    }
                                }))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .w_16()
                                                .flex_shrink_0()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        )
                                        .child(task.key),
                                )
                                .child(
                                    div()
                                        .look(task_title_look_of(task.is_done))
                                        .child(task.title),
                                ),
                        )
                    })),
            )
    }
}

struct TeamRow {
    key: Key,
    member: &'static TeamMember,
}

component!(TeamRow);

impl TeamRow {
    #[track_caller]
    pub fn new(member: &'static TeamMember) -> Self {
        Self {
            key: Key::here(),
            member,
        }
    }
}

impl RenderOnce for TeamRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { member, .. } = self;

        let person = person_of(member.person_id);
        let focus = member.focus.unwrap_or(NO_FOCUS);
        div()
            .look(Look::new().flex().items_center().gap_2p5())
            .child(PersonAvatar::new(person))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(Look::new().truncate().text_size(px(13.0)))
                            .child(person.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(focus),
                    ),
            )
    }
}

pub struct TeamCard {
    key: Key,
}

component!(TeamCard);
ndekoui_gpui::default_new!(TeamCard);

#[allow(dead_code)]
impl TeamCard {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TeamCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        DashboardCard::new()
            .title("Team")
            .meta("Working on now".into_any_element())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .role(Role::List)
                    .children(
                        TEAM.iter()
                            .map(|member| TeamRow::new(member).key(member.person_id)),
                    ),
            )
    }
}
