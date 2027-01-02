use gpui::{Empty, Role};
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::CalendarIcon;
use ndekoui_gpui::prelude::*;

use crate::components::kanban::parts::board::{KanbanBoard, KanbanZone, lane_look, lanes_look};
use crate::components::kanban::parts::lane_head::LaneHead;
use crate::components::kanban::parts::moves::{Zone, cards_in, sent_to, zone_holding};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::sheet::{
    Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle,
};
use crate::components::ui::textarea::Textarea;

fn frame_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(56.0))
        .flex_col()
        .gap_3()
        .rounded(theme().radius_2xl)
        .p_3()
}

fn step_look() -> Look {
    Look::new()
        .flex()
        .min_h_9()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn step_done_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .line_through()
}

#[derive(Clone, Debug, PartialEq)]
struct Step {
    text: &'static str,
    is_done: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Task {
    id: &'static str,
    title: &'static str,
    who: &'static str,
    due: &'static str,
    steps: Vec<Step>,
    note: String,
}

const STAGES: [(&str, &str, &str); 3] = [
    ("plan", "To plan", "var(--series-3)"),
    ("doing", "Under way", "var(--series-1)"),
    ("done", "Done", "var(--series-2)"),
];

fn task(
    id: &'static str,
    title: &'static str,
    who: &'static str,
    due: &'static str,
    done: &[&'static str],
    open: &[&'static str],
) -> Task {
    let done = done.iter().copied().map(|text| Step {
        text,
        is_done: true,
    });
    let open = open.iter().copied().map(|text| Step {
        text,
        is_done: false,
    });
    Task {
        id,
        title,
        who,
        due,
        steps: done.chain(open).collect(),
        note: String::new(),
    }
}

fn first_tasks() -> Vec<Task> {
    vec![
        task(
            "open-1",
            "Kiln demonstration",
            "Nora Beck",
            "12 May",
            &["Book the small kiln", "Ask Jon to help"],
            &["Glaze six test bowls"],
        ),
        task(
            "open-2",
            "Signs for the street",
            "Theo Marsh",
            "9 May",
            &["Measure the gate"],
            &["Draw the arrow sign", "Print two copies"],
        ),
        task(
            "open-3",
            "Clay table for children",
            "Lou Ferrand",
            "12 May",
            &[],
            &["Order 20 kg of clay", "Find low chairs", "Cover the floor"],
        ),
        task(
            "open-4",
            "Tea and cake",
            "Nora Beck",
            "11 May",
            &["Ask the bakery", "Count the cups"],
            &[],
        ),
    ]
}

fn first_zones() -> Vec<Zone> {
    vec![
        Zone::new("plan", &["open-3"]),
        Zone::new("doing", &["open-1", "open-2"]),
        Zone::new("done", &["open-4"]),
    ]
}

fn title_of(tasks: &[Task], id: &str) -> String {
    let found = tasks.iter().find(|task| task.id == id);
    found.map(|task| task.title.to_string()).unwrap_or_default()
}

fn stage_label_of(id: &str) -> String {
    let found = STAGES.into_iter().find(|stage| stage.0 == id);
    found.map(|stage| stage.1.to_string()).unwrap_or_default()
}

fn is_done_zone(zones: &[Zone], id: &str) -> bool {
    let index = zone_holding(zones, id);
    index.is_some_and(|index| zones[index].id == "done")
}

fn done_count_of(task: &Task) -> usize {
    task.steps.iter().filter(|step| step.is_done).count()
}

fn steps_text_of(task: &Task) -> String {
    let done = done_count_of(task);
    let whole = task.steps.len();
    format!("{done} of {whole} steps")
}

fn bar_style_of(task: &Task) -> Look {
    let done = done_count_of(task) as f64;
    let whole = task.steps.len().max(1) as f64;
    let share = done / whole;
    Look::new().scale_x(share as f32)
}

fn step_tone_of(is_done: bool) -> Look {
    if is_done {
        return step_done_look();
    }
    Look::new()
}

fn toggled(tasks: &mut [Task], id: &str, index: usize) {
    let Some(task) = tasks.iter_mut().find(|task| task.id == id) else {
        return;
    };
    let step = &mut task.steps[index];
    step.is_done = !step.is_done;
}

fn noted(tasks: &mut [Task], id: &str, note: String) {
    let found = tasks.iter_mut().find(|task| task.id == id);
    if let Some(task) = found {
        task.note = note;
    }
}

struct TaskFace {
    key: Key,
    task: Task,
}

roots!(TaskFace);

impl TaskFace {
    #[track_caller]
    pub fn new(task: Task) -> Self {
        Self {
            key: Key::here(),
            task,
        }
    }
}

impl RenderRoots for TaskFace {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { task, .. } = self;

        Roots::new()
            .child(
                div()
                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                    .child(task.title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_1()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(Avatar::new().look(Look::new().size_5()).seed(task.who))
                    .child(div().look(Look::new().min_w_0().truncate()).child(task.who))
                    .child(CalendarIcon::new().look(Look::new().ml_auto().size_3().flex_shrink_0()))
                    .child(
                        div()
                            .look(Look::new().flex_shrink_0().tabular())
                            .child(task.due),
                    ),
            )
    }
}

struct TaskSheet {
    key: Key,
    task: Task,
    is_finished: bool,
    on_toggle: EventHandler<usize>,
    on_note: EventHandler<String>,
    on_finish: EventHandler<()>,
}

roots!(TaskSheet);

impl TaskSheet {
    #[track_caller]
    pub fn new(task: Task) -> Self {
        Self {
            key: Key::here(),
            task,
            is_finished: false,
            on_toggle: Callback::new(|_| {}),
            on_note: Callback::new(|_| {}),
            on_finish: Callback::new(|_| {}),
        }
    }

    pub fn is_finished(mut self, is_finished: bool) -> Self {
        self.is_finished = is_finished;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(usize) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_note(mut self, on_note: impl Fn(String) + 'static) -> Self {
        self.on_note = Callback::new(on_note);
        self
    }

    pub fn on_finish(mut self, on_finish: impl Fn(()) + 'static) -> Self {
        self.on_finish = Callback::new(on_finish);
        self
    }
}

impl RenderRoots for TaskSheet {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            task,
            is_finished,
            on_toggle,
            on_note,
            on_finish,
            ..
        } = self;

        let is_complete = done_count_of(&task) == task.steps.len();
        Roots::new()
            .child(
                SheetHeader::new()
                    .child(SheetTitle::new().child(task.title))
                    .child(SheetDescription::new().child(format!(
                        "{}, due {}. {}.",
                        task.who,
                        task.due,
                        steps_text_of(&task)
                    ))),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_5())
                    .child(
                        div()
                            .look(Look::new().mx_neg_2().flex().flex_col())
                            .role(Role::List)
                            .aria_label("Steps")
                            .children(task.steps.iter().enumerate().map(|(index, step)| {
                                div().id(step.text).child(
                                    html::label()
                                        .look(step_look())
                                        .child(
                                            Checkbox::new()
                                                .checked(step.is_done)
                                                .on_checked_change({
                                                    let on_toggle = on_toggle.clone();
                                                    move |_: bool| on_toggle.call(index)
                                                }),
                                        )
                                        .child(
                                            div().look(step_tone_of(step.is_done)).child(step.text),
                                        ),
                                )
                            })),
                    )
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_1p5()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Note")
                            .child(
                                Textarea::new()
                                    .value(task.note.clone())
                                    .placeholder("What the next person should know")
                                    .on_value_change(move |next: String| on_note.call(next)),
                            ),
                    ),
            )
            .child(SheetFooter::new().map(|parent| {
                if is_finished {
                    return parent.child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().success_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("This task is in Done."),
                    );
                }
                parent.child(
                    Button::new()
                        .disabled(!is_complete)
                        .on_click(move |_| on_finish.call(()))
                        .child("Move to Done"),
                )
            }))
    }
}

pub struct Kanban04 {
    key: Key,
}

component!(Kanban04);
ndekoui_gpui::default_new!(Kanban04);

#[allow(dead_code)]
impl Kanban04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Kanban04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let zones = use_signal(window, cx, first_zones);
        let tasks = use_signal(window, cx, first_tasks);
        let opened = use_signal(window, cx, || None::<String>);
        let is_open = use_signal(window, cx, || false);
        let label_of = use_callback(window, cx, {
            let tasks = tasks.clone();
            move |id: String| title_of(&tasks.read(), &id)
        });
        let zone_label_of = use_callback(window, cx, |id: String| stage_label_of(&id));
        let face = use_callback(window, cx, {
            let tasks = tasks.clone();
            move |id: String| {
                let task = tasks.read().iter().find(|task| task.id == id).cloned();
                if let Some(task) = task {
                    TaskFace::new(task).into_any_element()
                } else {
                    Empty.into_any_element()
                }
            }
        });
        let tools = use_callback(window, cx, {
            let is_open = is_open.clone();
            let opened = opened.clone();
            let tasks = tasks.clone();
            move |id: String| {
                let task = tasks.read().iter().find(|task| task.id == id).cloned();
                let Some(task) = task else {
                    return Empty.into_any_element();
                };
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .gap_2()
                            .pl_2p5()
                            .pr_1()
                            .pb_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.1))
                                    .h_1()
                                    .w_10()
                                    .overflow_hidden()
                                    .rounded_full(),
                            )
                            .data("aria-hidden", true)
                            .child(
                                div().look(cn([
                                    bar_style_of(&task),
                                    Look::new()
                                        .bg(theme().primary)
                                        .block()
                                        .h_full()
                                        .origin(0.0, 0.5)
                                        .transition(Moves::MOVE, 200, Curve::Default)
                                        .motion_reduce(|look| look.no_transition()),
                                ])),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(steps_text_of(&task)),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().ml_auto())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .aria_label(format!("Open {}", task.title))
                            .on_click({
                                let is_open = is_open.clone();
                                let opened = opened.clone();
                                move |_| {
                                    opened.set(Some(id.clone()));
                                    is_open.set(true);
                                }
                            })
                            .child("Open"),
                    )
                    .into_any_element()
            }
        });
        let shown_id = opened().unwrap_or_default();
        let shown = tasks
            .read()
            .iter()
            .find(|task| task.id == shown_id)
            .cloned();
        let is_finished = is_done_zone(&zones.read(), &shown_id);
        div()
            .look(frame_look())
            .role(Role::Region)
            .aria_label("Open day board")
            .child(
                div()
                    .look(
                        Look::new()
                            .px_1()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Pottery open day"),
            )
            .child(
                KanbanBoard::new(
                    zones,
                    move |event| label_of.call(event),
                    move |event| zone_label_of.call(event),
                    move |event| face.call(event),
                )
                .tools(move |event| tools.call(event))
                .child(div().look(lanes_look()).children(STAGES.into_iter().map(
                    |(id, title, color)| {
                        KanbanZone::new()
                            .key(id)
                            .look(lane_look())
                            .id(id)
                            .empty("Drop a task here")
                            .header(
                                LaneHead::new()
                                    .title(title)
                                    .color(color)
                                    .count(cards_in(&zones.read(), id).len())
                                    .into_any_element(),
                            )
                    },
                ))),
            )
            .child(
                Sheet::new()
                    .open(is_open())
                    .on_open_change({
                        let is_open = is_open.clone();
                        move |next: bool| is_open.set(next)
                    })
                    .child(SheetContent::new().when_some(shown, |parent, task| {
                        parent.children(
                            TaskSheet::new(task)
                                .is_finished(is_finished)
                                .on_toggle({
                                    let opened = opened.clone();
                                    let tasks = tasks.clone();
                                    move |index: usize| {
                                        let id = opened.peek().clone().unwrap_or_default();
                                        toggled(&mut tasks.write(), &id, index);
                                    }
                                })
                                .on_note({
                                    let opened = opened.clone();
                                    move |note: String| {
                                        let id = opened.peek().clone().unwrap_or_default();
                                        noted(&mut tasks.write(), &id, note);
                                    }
                                })
                                .on_finish(move |_: ()| {
                                    let id = opened.peek().clone().unwrap_or_default();
                                    let next = sent_to(&zones.peek(), &id, "done");
                                    zones.set(next);
                                    is_open.set(false);
                                })
                                .roots(window, cx),
                        )
                    })),
            )
    }
}
