use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{ChevronRightIcon, PlusIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::components::ui::progress::Progress;

use super::parts::library::{card_look, enter_look};

fn row_look() -> Look {
    Look::new()
        .group("group")
        .flex()
        .min_h_9()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn task_text_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .bg(transparent_black())
        .py_1p5()
        .text_size(px(13.0))
        .when_data("done", |look| {
            look.text_color(theme().muted_foreground).line_through()
        })
}

/// A text field cannot strike its text: the line is that of the same text over it, unseen.
fn strike_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .py_1p5()
        .truncate()
        .text_size(px(13.0))
        .text_color(transparent_black())
        .line_through()
        .text_decoration_color(theme().muted_foreground)
        .pointer_events_none()
}

fn remove_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_hover("group", |look| look.opacity(1.0))
        .focus_visible(|look| look.opacity(1.0))
}

fn fold_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_md)
        .px_2()
        .py_1()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("panel-open", |look| look.svg_look(|look| look.rotate(90.0)))
        .svg_look(|look| look.size_3p5().transition(Moves::MOVE, 150, Curve::Default))
}

#[derive(Clone, Debug, PartialEq)]
struct Task {
    id: u32,
    text: String,
    is_done: bool,
}

fn first_tasks() -> Vec<Task> {
    let texts = [
        ("Passports and the printed tickets", true),
        ("Charger, the long cable", false),
        ("Rain jacket", false),
        ("Snacks for the train", true),
        ("Leave the spare key with Mira", false),
    ];
    let numbered = texts.into_iter().zip(1..);
    numbered
        .map(|((text, is_done), id)| Task {
            id,
            text: text.to_string(),
            is_done,
        })
        .collect()
}

fn next_id_of(tasks: &[Task]) -> u32 {
    let highest = tasks.iter().map(|task| task.id).max();
    highest.unwrap_or(0) + 1
}

fn with_state(tasks: &[Task], is_done: bool) -> Vec<Task> {
    let kept = tasks.iter().filter(|task| task.is_done == is_done);
    kept.cloned().collect()
}

fn add_task(tasks: &mut Vec<Task>, text: &str) {
    let id = next_id_of(tasks);
    tasks.push(Task {
        id,
        text: text.trim().to_string(),
        is_done: false,
    });
}

fn toggle_task(tasks: &mut [Task], id: u32) {
    let found = tasks.iter_mut().find(|task| task.id == id);
    if let Some(task) = found {
        task.is_done = !task.is_done;
    }
}

fn rename_task(tasks: &mut [Task], id: u32, text: String) {
    let found = tasks.iter_mut().find(|task| task.id == id);
    if let Some(task) = found {
        task.text = text;
    }
}

struct TaskRow {
    key: Key,
    task: Task,
    on_toggle: EventHandler<u32>,
    on_rename: EventHandler<(u32, String)>,
    on_remove: EventHandler<u32>,
}

component!(TaskRow);

impl TaskRow {
    #[track_caller]
    pub fn new(task: Task) -> Self {
        Self {
            key: Key::here(),
            task,
            on_toggle: Callback::new(|_| {}),
            on_rename: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(u32) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_rename(mut self, on_rename: impl Fn((u32, String)) + 'static) -> Self {
        self.on_rename = Callback::new(on_rename);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(u32) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for TaskRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            task,
            on_toggle,
            on_rename,
            on_remove,
            ..
        } = self;

        let id = task.id;
        div()
            .look(cn([row_look(), enter_look()]))
            .child(
                Checkbox::new()
                    .checked(task.is_done)
                    .aria_label(format!("Done: {}", task.text))
                    .on_checked_change({
                        let id = id.clone();
                        move |_| on_toggle.call(id)
                    }),
            )
            .child(
                div()
                    .look(Look::new().relative().flex().min_w_0().flex_1())
                    .child(
                        html::input()
                            .look(task_text_look())
                            .data("done", task.is_done)
                            .aria_label("Item text")
                            .value(task.text.clone())
                            .on_input({
                                let id = id.clone();
                                move |event| on_rename.call((id, event.value()))
                            }),
                    )
                    .when(task.is_done, |field| {
                        field.child(div().look(strike_look()).child(task.text.clone()))
                    }),
            )
            .child(
                Button::new()
                    .look(remove_look())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(format!("Remove {}", task.text))
                    .on_click(move |_| on_remove.call(id))
                    .child(XIcon::new()),
            )
    }
}

pub struct Notes04 {
    key: Key,
}

component!(Notes04);
ndekoui_gpui::default_new!(Notes04);

#[allow(dead_code)]
impl Notes04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notes04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tasks = use_signal(window, cx, first_tasks);
        let draft = use_signal(window, cx, String::new);
        let open_tasks = with_state(&tasks.read(), false);
        let done_tasks = with_state(&tasks.read(), true);
        let total = open_tasks.len() + done_tasks.len();
        let done = done_tasks.len();
        let has_done = done > 0;
        let is_finished = has_done && open_tasks.is_empty();
        let cannot_add = draft.read().trim().is_empty();
        let toggle = {
            let tasks = tasks.clone();
            move |id: u32| toggle_task(&mut tasks.write(), id)
        };
        let rename = {
            let tasks = tasks.clone();
            move |(id, text): (u32, String)| rename_task(&mut tasks.write(), id, text)
        };
        let remove = {
            let tasks = tasks.clone();
            move |id: u32| tasks.write().retain(|task| task.id != id)
        };
        let add = {
            let draft = draft.clone();
            let tasks = tasks.clone();
            move |_: FormEvent| {
                prevent_default();
                let text = std::mem::take(&mut *draft.write());
                if text.trim().is_empty() {
                    return;
                }
                add_task(&mut tasks.write(), &text);
            }
        };
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .flex()
                    .w_full()
                    .max_w_96()
                    .flex_col()
                    .gap_3()
                    .p_3(),
            ]))
            .role(Role::Region)
            .aria_label("Checklist note")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2p5().px_2().pt_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_baseline()
                                    .justify_between()
                                    .gap_3(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Weekend in the hills"),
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
                                    .child(format!("{done} of {total}")),
                            ),
                    )
                    .child(
                        Progress::new()
                            .value(done as f64)
                            .max(total.max(1) as f64)
                            .aria_label("Items done"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(open_tasks.into_iter().map(|task| {
                        TaskRow::new(task.clone())
                            .key(task.id.to_string())
                            .on_toggle(toggle)
                            .on_rename(rename)
                            .on_remove(remove)
                    })),
            )
            .when(total == 0, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .px_2()
                                .text_size(px(13.0)),
                        )
                        .child("Nothing on the list yet. Add the first item below."),
                )
            })
            .when(is_finished, |parent| {
                parent.child(
                    div()
                        .look(cn([
                            enter_look(),
                            Look::new()
                                .text_color(theme().success_foreground)
                                .px_2()
                                .text_size(px(13.0)),
                        ]))
                        .role(Role::Status)
                        .child("Everything is packed."),
                )
            })
            .child(control::form(
                add,
                div()
                    .look(Look::new().flex().items_center().gap_2p5().px_2())
                    .child(
                        PlusIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    )
                    .child(
                        html::input()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .bg(transparent_black())
                                    .py_1p5()
                                    .text_size(px(13.0))
                                    .placeholder(|look| look.text_color(theme().muted_foreground)),
                            )
                            .aria_label("New item")
                            .placeholder("Add an item")
                            .value(draft())
                            .on_input(move |event| draft.set(event.value())),
                    )
                    .child(
                        Button::new()
                            .r#type("submit")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Sm)
                            .disabled(cannot_add)
                            .child("Add"),
                    ),
            ))
            .when(has_done, |parent| {
                parent.child(
                    Collapsible::new()
                        .default_open(true)
                        .child(
                            div()
                                .look(Look::new().flex().items_center().justify_between())
                                .child(
                                    CollapsibleTrigger::new()
                                        .look(fold_look())
                                        .child(ChevronRightIcon::new())
                                        .child(format!("Done, {done}")),
                                )
                                .child(
                                    Button::new()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click(move |_| {
                                            tasks.write().retain(|task| !task.is_done)
                                        })
                                        .child("Clear done"),
                                ),
                        )
                        .child(
                            CollapsibleContent::new().child(
                                div()
                                    .look(Look::new().flex().flex_col())
                                    .role(Role::List)
                                    .children(done_tasks.into_iter().map(|task| {
                                        TaskRow::new(task.clone())
                                            .key(task.id.to_string())
                                            .on_toggle(toggle)
                                            .on_rename(rename)
                                            .on_remove(remove)
                                    })),
                            ),
                        ),
                )
            })
    }
}
