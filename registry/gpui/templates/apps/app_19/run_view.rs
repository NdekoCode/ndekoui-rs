use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::icons::{PauseIcon, PlayIcon, RotateCcwIcon, SendIcon, StopIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::approval_card::ApprovalCard;
use super::marks::StepMark;
use super::model::{Desk, RunState, StepState, StepView};

fn step_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .gap_3()
        .pb_5()
        .before(|look| {
            look.bg(theme().foreground.opacity(0.1))
                .absolute()
                .top_6()
                .bottom_0()
                .left_3()
                .w_px()
                .translate_x(relative(-0.5))
        })
        .last(|look| look.pb_0().before(|look| look.hidden()))
}

fn line_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_size(px(13.0))
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::Default)
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.translate_y(rems(0.25)).opacity(0.0))
}

fn title_look_of(state: StepState) -> Look {
    match state {
        StepState::Ahead => Look::new().text_color(theme().muted_foreground),
        StepState::Skipped => Look::new()
            .text_color(theme().muted_foreground)
            .line_through(),
        _ => Look::new(),
    }
}

struct StepRow {
    key: Key,
    view: StepView,
    is_moving: bool,
}

component!(StepRow);

impl StepRow {
    #[track_caller]
    pub fn new(view: StepView) -> Self {
        Self {
            key: Key::here(),
            view,
            is_moving: false,
        }
    }

    pub fn is_moving(mut self, is_moving: bool) -> Self {
        self.is_moving = is_moving;
        self
    }
}

impl RenderOnce for StepRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            view, is_moving, ..
        } = self;

        let is_skipped = view.state == StepState::Skipped;
        div()
            .look(step_look())
            .child(StepMark::new(view.state).is_moving(is_moving))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().pt_0p5())
                    .child(
                        div()
                            .look(cn([
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                                title_look_of(view.state),
                            ]))
                            .child(view.title),
                    )
                    .children(
                        view.lines
                            .into_iter()
                            .map(|line| div().id(line).look(line_look()).child(line)),
                    )
                    .when(is_skipped, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0)),
                                )
                                .child("Skipped, you said no"),
                        )
                    })
                    .children(view.notes.into_iter().enumerate().map(|(place, note)| {
                        div()
                            .id(place)
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.04))
                                    .mt_2()
                                    .w_fit()
                                    .max_w_full()
                                    .rounded(theme().radius_lg)
                                    .px_3()
                                    .py_1p5()
                                    .text_size(px(13.0)),
                            )
                            .child(note)
                    })),
            )
    }
}

struct RunTools {
    key: Key,
    state: RunState,
    desk: Signal<Desk>,
}

component!(RunTools);

impl RunTools {
    #[track_caller]
    pub fn new(state: RunState, desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            state,
            desk,
        }
    }
}

impl RenderOnce for RunTools {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { state, desk, .. } = self;

        let desk = desk;
        let is_live = matches!(state, RunState::Running | RunState::Paused);
        let is_over = matches!(state, RunState::Done | RunState::Stopped);
        div()
            .look(Look::new().flex().flex_shrink_0().items_center().gap_1())
            .when(state == RunState::Ready, |parent| {
                parent.child(
                    Button::new()
                        .size(ButtonSize::Sm)
                        .on_click({
                            let desk = desk.clone();
                            move |_| desk.write().toggle_pause()
                        })
                        .child(PlayIcon::new())
                        .child("Start"),
                )
            })
            .when(is_live, |parent| {
                parent
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .aria_keyshortcuts("P")
                            .on_click({
                                let desk = desk.clone();
                                move |_| desk.write().toggle_pause()
                            })
                            .map(|parent| {
                                if state == RunState::Running {
                                    return parent.child(PauseIcon::new()).child("Pause");
                                }
                                parent.child(PlayIcon::new()).child("Resume")
                            }),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().destructive_ink))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click({
                                let desk = desk.clone();
                                move |_| desk.write().stop()
                            })
                            .child(StopIcon::new())
                            .child("Stop"),
                    )
            })
            .when(is_over, |parent| {
                parent.child(
                    Button::new()
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click(move |_| desk.write().restart())
                        .child(RotateCcwIcon::new())
                        .child("Run again"),
                )
            })
    }
}

struct NoteForm {
    key: Key,
    desk: Signal<Desk>,
}

component!(NoteForm);

impl NoteForm {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderOnce for NoteForm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { desk, .. } = self;

        let desk = desk;
        let note = desk.read().note.clone();
        let can_note = desk.read().can_note();
        let cannot_send = !can_note || note.trim().is_empty();
        let send = {
            let desk = desk.clone();
            move |_: FormEvent| {
                prevent_default();
                desk.write().send_note();
            }
        };
        control::form(
            send,
            html::tag()
                .look(
                    Look::new()
                        .flex()
                        .flex_shrink_0()
                        .gap_1p5()
                        .px_4()
                        .pt_2()
                        .pb_4()
                        .at_container(px(768.0), |look| look.px_6()),
                )
                .on_key_down(move |_: KeyDownEvent| stop_propagation())
                .child(
                    Input::new()
                        .aria_label("Add an instruction")
                        .placeholder("Add an instruction to this run")
                        .disabled(!can_note)
                        .value(note)
                        .on_value_change(move |text: String| desk.write().note = text),
                )
                .child(
                    Button::new()
                        .r#type("submit")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Icon)
                        .disabled(cannot_send)
                        .aria_label("Send the instruction")
                        .child(SendIcon::new()),
                ),
        )
    }
}

pub struct RunView {
    key: Key,
    desk: Signal<Desk>,
}

component!(RunView);

#[allow(dead_code)]
impl RunView {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderOnce for RunView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { desk, .. } = self;

        let run = desk.read().current();
        let approval = run.approval();
        let result = run.result();
        let is_moving = run.state == RunState::Running;
        let steps = 0..run.step_count();
        let views = steps.filter_map(|index| run.step_view(index));
        div()
            .look(Look::new().flex().h_full().min_h_0().flex_col())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_shrink_0()
                            .items_start()
                            .gap_3()
                            .px_4()
                            .pt_4()
                            .pb_3()
                            .at_container(px(768.0), |look| look.px_6().pt_5()),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_base()
                                            .line_height(rems(1.5))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(run.title.clone()),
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
                                    .child(format!(
                                        "{}, {}",
                                        run.state.label(),
                                        run.progress_text()
                                    )),
                            ),
                    )
                    .child(RunTools::new(run.state, desk)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .gap_5()
                            .overflow_y_scroll()
                            .px_4()
                            .py_2()
                            .at_container(px(768.0), |look| look.px_6()),
                    )
                    .when_some(result, |parent, text| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().success.opacity(0.1))
                                        .rounded(theme().radius_xl)
                                        .p_4()
                                        .transition(Moves::OPACITY, 200, Curve::Default)
                                        .motion_reduce(|look| look.no_transition())
                                        .starting(|look| look.opacity(0.0)),
                                )
                                .role(Role::Region)
                                .aria_label("Result")
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_sm()
                                                .line_height(rems(1.25))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Result"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .mt_1()
                                                .max_w(rems(35.0))
                                                .text_size(px(13.0)),
                                        )
                                        .child(text),
                                ),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new())
                            .role(Role::List)
                            .aria_label("Steps")
                            .children(views.enumerate().map(|(index, view)| {
                                StepRow::new(view)
                                    .key(format!("{}-{index}", run.id))
                                    .is_moving(is_moving)
                            })),
                    )
                    .when_some(approval, |parent, approval| {
                        parent.child(ApprovalCard::new(approval, desk))
                    }),
            )
            .child(NoteForm::new(desk))
    }
}
