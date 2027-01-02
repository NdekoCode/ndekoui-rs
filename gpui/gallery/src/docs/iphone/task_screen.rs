use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::checkbox::Checkbox;

#[derive(PartialEq, Clone)]
struct Task {
    id: &'static str,
    title: &'static str,
    project: &'static str,
    due: Option<&'static str>,
}

const TASKS: [Task; 5] = [
    Task {
        id: "onboarding",
        title: "Review the onboarding copy",
        project: "Design",
        due: Some("10:00"),
    },
    Task {
        id: "invoice",
        title: "Send the October invoice to Halden Studio",
        project: "Finance",
        due: None,
    },
    Task {
        id: "export",
        title: "Fix the date format in exports",
        project: "Web app",
        due: Some("13:30"),
    },
    Task {
        id: "review",
        title: "Prepare the sprint review",
        project: "Team",
        due: Some("15:30"),
    },
    Task {
        id: "venue",
        title: "Confirm the venue with Amara Osei",
        project: "Offsite",
        due: None,
    },
];

const INITIALLY_DONE: &str = "onboarding";

fn title_look() -> Look {
    Look::new()
        .text_sm()
        .line_height(rems(1.25))
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn done_title_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .line_through()
}

fn meta_of(task: &Task) -> String {
    let project = task.project;
    let Some(due) = task.due else {
        return project.to_string();
    };
    format!("{project} · {due}")
}

fn number_of(count: usize) -> f64 {
    let short = u16::try_from(count).unwrap_or(u16::MAX);
    f64::from(short)
}

fn progress_style_of(done_count: usize) -> Look {
    let share = number_of(done_count) / number_of(TASKS.len());
    let hidden_percent = (1.0 - share) * 100.0;
    Look::new().translate_x(relative(-(hidden_percent as f32 / 100.0)))
}

fn title_look_of(is_done: bool) -> Look {
    if is_done {
        return cn([title_look(), done_title_look()]);
    }
    title_look()
}

fn done_after(current: &[&'static str], task_id: &'static str, is_done: bool) -> Vec<&'static str> {
    let others = current.iter().copied().filter(|id| *id != task_id);
    let mut next: Vec<&'static str> = others.collect();
    if is_done {
        next.push(task_id);
    }
    next
}

struct TaskRow {
    key: Key,
    task: &'static Task,
    done_ids: Signal<Vec<&'static str>>,
}

component!(TaskRow);

impl TaskRow {
    #[track_caller]
    pub fn new(task: &'static Task, done_ids: Signal<Vec<&'static str>>) -> Self {
        Self {
            key: Key::here(),
            task,
            done_ids,
        }
    }
}

impl RenderOnce for TaskRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { task, done_ids, .. } = self;

        let is_done = done_ids.read().contains(&task.id);
        let set_done = {
            let task = task.clone();
            move |checked: bool| {
                let next = done_after(&done_ids.peek(), task.id, checked);
                done_ids.set(next);
            }
        };

        div().child(
            html::label()
                .look(
                    Look::new()
                        .flex()
                        .cursor_pointer()
                        .items_start()
                        .gap_3()
                        .py_2p5(),
                )
                .child(
                    Checkbox::new()
                        .look(Look::new().mt_0p5())
                        .checked(is_done)
                        .on_checked_change(set_done),
                )
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                        .child(div().look(title_look_of(is_done)).child(task.title))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(meta_of(task)),
                        ),
                ),
        )
    }
}

pub struct TaskScreen {
    key: Key,
}

component!(TaskScreen);
ndekoui_gpui::default_new!(TaskScreen);

#[allow(dead_code)]
impl TaskScreen {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TaskScreen {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let done_ids = use_signal(window, cx, || vec![INITIALLY_DONE]);
        let done_count = done_ids.read().len();
        let task_count = TASKS.len();

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_1()
                    .flex_col()
                    .gap_5()
                    .px_4()
                    .pt_3()
                    .pb_4(),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().justify_between().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Thursday 5 November"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child("Today"),
                            ),
                    )
                    .child(Avatar::new().seed("Lucas Moreau")),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(MotionNumber::new().value(number_of(done_count)))
                            .child(format!(" of {task_count} done")),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.1))
                                    .h_1()
                                    .overflow_hidden()
                                    .rounded_full(),
                            )
                            .child(
                                div().look(cn([
                                    Look::new()
                                        .bg(theme().primary)
                                        .h_full()
                                        .rounded_full()
                                        .transition(Moves::MOVE, 300, Curve::OutStrong),
                                    progress_style_of(done_count),
                                ])),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(
                        TASKS
                            .iter()
                            .map(|task| TaskRow::new(task, done_ids).key(task.id)),
                    ),
            )
    }
}
