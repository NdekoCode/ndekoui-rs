use gpui::Role;
use ndekoui_gpui::icons::{CheckIcon, ChevronDownIcon, ListChecksIcon, UndoIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;

#[derive(Clone)]
struct Task {
    title: &'static str,
    text: &'static str,
    action: &'static str,
    minutes: usize,
}

const TASKS: [Task; 5] = [
    Task {
        title: "Name your shop",
        text: "It appears on the receipts and on the van.",
        action: "Name the shop",
        minutes: 1,
    },
    Task {
        title: "Add your first loaf",
        text: "A photo, a price and the days you bake it.",
        action: "Add a loaf",
        minutes: 3,
    },
    Task {
        title: "Set the opening hours",
        text: "Customers can only order for the days you are open.",
        action: "Set the hours",
        minutes: 2,
    },
    Task {
        title: "Invite a baker",
        text: "They see the list for the night, and nothing about money.",
        action: "Send an invitation",
        minutes: 1,
    },
    Task {
        title: "Take a test order",
        text: "Buy one loaf from yourself. It costs nothing and is never baked.",
        action: "Order a loaf",
        minutes: 2,
    },
];

const RING_LENGTH: f64 = 100.53;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(28.0))
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn head_look() -> Look {
    Look::new()
        .flex()
        .min_h_11()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .px_4()
        .text_left()
        .text_size(px(13.0))
        .focus_visible(|look| look.inset_ring(px(2.0), theme().ring.opacity(0.4)))
}

fn mark_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().foreground.opacity(0.25))
        .flex()
        .size_5()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::Default)
        .when_data("done", |look| {
            look.bg(theme().success.opacity(0.15))
                .text_color(theme().success_foreground)
                .ring_color(transparent_black())
        })
}

#[derive(Clone, Debug, PartialEq)]
struct Checklist {
    done: Vec<usize>,
    open: Option<usize>,
    is_hidden: bool,
}

impl Checklist {
    fn new() -> Self {
        Self {
            done: vec![0],
            open: Some(1),
            is_hidden: false,
        }
    }

    fn is_done(&self, index: usize) -> bool {
        self.done.contains(&index)
    }

    fn toggle_open(&mut self, index: usize) {
        if self.open == Some(index) {
            self.open = None;
            return;
        }
        self.open = Some(index);
    }

    fn finish(&mut self, index: usize) {
        if !self.is_done(index) {
            self.done.push(index);
        }
        let mut indexes = 0..TASKS.len();
        self.open = indexes.find(|index| !self.is_done(*index));
    }

    fn undo(&mut self, index: usize) {
        self.done.retain(|kept| *kept != index);
    }

    fn is_complete(&self) -> bool {
        self.done.len() == TASKS.len()
    }

    fn minutes_left(&self) -> usize {
        let indexes = 0..TASKS.len();
        let waiting = indexes.filter(|index| !self.is_done(*index));
        waiting.map(|index| TASKS[index].minutes).sum()
    }

    fn message(&self) -> String {
        if self.is_complete() {
            return "Your shop is ready to open".to_string();
        }
        let minutes = count_of(self.minutes_left(), "minute", None);
        format!("About {minutes} left")
    }

    fn ring_style(&self) -> Look {
        let share = self.done.len() as f64 / TASKS.len() as f64;
        let hidden = RING_LENGTH * (1.0 - share);
        Look::new()
            .stroke_dash(&[RING_LENGTH as f32])
            .stroke_offset(hidden as f32)
    }
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

fn title_look_of(is_done: bool) -> Look {
    if is_done {
        return Look::new()
            .min_w_0()
            .flex_1()
            .text_color(theme().muted_foreground);
    }
    Look::new()
        .min_w_0()
        .flex_1()
        .font_weight(FontWeight::MEDIUM)
}

struct TaskRow {
    key: Key,
    index: usize,
    list: Signal<Checklist>,
}

component!(TaskRow);

impl TaskRow {
    #[track_caller]
    pub fn new(list: Signal<Checklist>) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            list,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for TaskRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { index, list, .. } = self;

        div()
            .look(
                Look::new()
                    .hairline_b()
                    .border_color(theme().border)
                    .last(|look| look.border_b_0()),
            )
            .child(
                html::button()
                    .look(head_look())
                    .aria_expanded(list.read().open == Some(index))
                    .on_click({
                        let index = index.clone();
                        let list = list.clone();
                        move |_| list.write().toggle_open(index)
                    })
                    .child(
                        div()
                            .look(mark_look())
                            .data("done", present_if(list.read().is_done(index)).is_some())
                            .when(list.read().is_done(index), |parent| {
                                parent.child(CheckIcon::new().look(Look::new().size_3()))
                            }),
                    )
                    .child(
                        div()
                            .look(title_look_of(list.read().is_done(index)))
                            .child(TASKS[index].title),
                    )
                    .child(
                        ChevronDownIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_4()
                                .transition(Moves::MOVE, 200, Curve::Default)
                                .in_data("aria-expanded", |look| look.rotate(180.0))
                                .motion_reduce(|look| look.no_transition()),
                        ),
                    ),
            )
            .child(
                Fold::new().open(list.read().open == Some(index)).child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col()
                                .items_start()
                                .gap_3()
                                .pr_4()
                                .pb_4()
                                .pl_12(),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0)),
                                )
                                .child(TASKS[index].text),
                        )
                        .map(|parent| {
                            if list.read().is_done(index) {
                                return parent.child(
                                    Button::new()
                                        .look(Look::new().ml_neg_2())
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click(move |_| list.write().undo(index))
                                        .child(UndoIcon::new())
                                        .child("Mark as not done"),
                                );
                            }
                            parent.child(
                                Button::new()
                                    .size(ButtonSize::Sm)
                                    .on_click({
                                        let index = index.clone();
                                        move |_| list.write().finish(index)
                                    })
                                    .child(TASKS[index].action),
                            )
                        }),
                ),
            )
    }
}

pub struct Tour02 {
    key: Key,
}

component!(Tour02);
ndekoui_gpui::default_new!(Tour02);

#[allow(dead_code)]
impl Tour02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tour02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let list = use_signal(window, cx, Checklist::new);
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .gap_2(),
            )
            .role(Role::Region)
            .aria_label("Getting started")
            .map(|parent| {
                if list.read().is_hidden {
                    return parent.child(
                        Button::new()
                            .look(Look::new().mx_auto())
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| list.write().is_hidden = false)
                            .child(ListChecksIcon::new())
                            .child("Show the checklist"),
                    );
                }
                parent.child(
                    div()
                        .look(card_look())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .hairline_b()
                                        .border_color(theme().border)
                                        .flex()
                                        .items_center()
                                        .gap_3()
                                        .p_4(),
                                )
                                .child(
                                    paint::vector(40.0, 40.0)
                                        .look(Look::new().size_10().flex_shrink_0().rotate(-90.0))
                                        .data("aria-hidden", true)
                                        .shape(
                                            paint::circle(20.0, 20.0, 16.0)
                                                .look(cn([
                                                    Look::new().stroke_width(px(4.0)),
                                                    Look::new()
                                                        .stroke(theme().foreground.opacity(0.1)),
                                                ]))
                                                .attribute("fill", "none"),
                                        )
                                        .shape(
                                            paint::circle(20.0, 20.0, 16.0)
                                                .look(cn([
                                                    Look::new().stroke_width(px(4.0)),
                                                    Look::new()
                                                        .stroke(theme().primary)
                                                        .transition(
                                                            Moves::SIZE,
                                                            300,
                                                            Curve::OutStrong,
                                                        )
                                                        .motion_reduce(|look| look.no_transition()),
                                                    list.read().ring_style(),
                                                ]))
                                                .attribute("fill", "none")
                                                .attribute("stroke-linecap", "round"),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_sm()
                                                        .line_height(rems(1.25))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .tabular(),
                                                )
                                                .child(format!(
                                                    "{} of {} done",
                                                    list.read().done.len(),
                                                    TASKS.len()
                                                )),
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
                                                .role(Role::Status)
                                                .child(list.read().message()),
                                        ),
                                )
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::IconSm)
                                        .aria_label("Hide the checklist")
                                        .on_click({
                                            let list = list.clone();
                                            move |_| list.write().is_hidden = true
                                        })
                                        .child(XIcon::new()),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col())
                                .role(Role::List)
                                .children(
                                    (0..TASKS.len())
                                        .map(|index| TaskRow::new(list).key(index).index(index)),
                                ),
                        ),
                )
            })
    }
}
