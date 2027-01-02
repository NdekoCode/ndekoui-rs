use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::marks::RunMark;
use super::model::{Desk, Run, RunState, waiting_text_of};

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_start()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_2p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn bar_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .block()
        .h_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn row_look_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new().bg(theme().foreground.opacity(0.07));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

struct TaskRow {
    key: Key,
    run: Run,
    desk: Signal<Desk>,
}

component!(TaskRow);

impl TaskRow {
    #[track_caller]
    pub fn new(run: Run, desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            run,
            desk,
        }
    }
}

impl RenderOnce for TaskRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { run, desk, .. } = self;

        let desk = desk;
        let id = run.id;
        let is_selected = desk.read().selected == id;
        let is_moving = run.state == RunState::Running;
        div()
            .look(
                Look::new()
                    .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::Default)
                    .motion_reduce(|look| look.no_transition())
                    .starting(|look| look.translate_y(rems(-0.25)).opacity(0.0)),
            )
            .child(
                html::button()
                    .look(cn([row_look(), row_look_of(is_selected)]))
                    .aria_pressed(is_selected)
                    .on_click(move |_| desk.write().select(id))
                    .child(RunMark::new(run.state))
                    .child(
                        html::inline()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .line_clamp(2)
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(run.title.clone()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .mt_0p5()
                                            .block()
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(format!(
                                        "{}, {}",
                                        run.state.label(),
                                        run.progress_text()
                                    )),
                            )
                            .when(is_moving, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.1))
                                                .mt_2()
                                                .block()
                                                .h_1()
                                                .overflow_hidden()
                                                .rounded_full(),
                                        )
                                        .data("aria-hidden", true)
                                        .child(div().look(cn([bar_look(), run.share_style()]))),
                                )
                            }),
                    ),
            )
    }
}

pub struct Tasks {
    key: Key,
    desk: Signal<Desk>,
}

component!(Tasks);

#[allow(dead_code)]
impl Tasks {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderOnce for Tasks {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { desk, .. } = self;

        let desk = desk;
        let runs = desk.read().runs.clone();
        let waiting = desk.read().waiting_count();
        let request = desk.read().request.clone();
        let is_blank = request.trim().is_empty();
        let ask = {
            let desk = desk.clone();
            move |_: FormEvent| {
                prevent_default();
                desk.write().ask();
            }
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .h_full()
                    .min_h_0()
                    .flex_col()
                    .gap_3()
                    .p_3(),
            )
            .child(
                div()
                    .look(Look::new().px_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Tasks"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(waiting_text_of(waiting)),
                    ),
            )
            .child(control::form(
                ask,
                html::tag()
                    .look(Look::new().flex().gap_1p5())
                    .on_key_down(move |_: KeyDownEvent| stop_propagation())
                    .child(
                        Input::new()
                            .aria_label("Ask for something")
                            .placeholder("Ask for something")
                            .value(request)
                            .on_value_change({
                                let desk = desk.clone();
                                move |text: String| desk.write().request = text
                            }),
                    )
                    .child(
                        Button::new()
                            .r#type("submit")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Icon)
                            .disabled(is_blank)
                            .aria_label("Start this task")
                            .child(PlusIcon::new()),
                    ),
            ))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .gap_px()
                            .overflow_y_scroll(),
                    )
                    .role(Role::List)
                    .aria_label("Tasks")
                    .children(
                        runs.into_iter()
                            .map(|run| TaskRow::new(run.clone(), desk).key(run.id.to_string())),
                    ),
            )
    }
}
