use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{CheckIcon, EllipsisIcon};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::lib::agent_run::{Timespan, format_cost, series_color_of};
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::mesh_tile::MeshTile;

use super::data::{AgentId, LANES, Lane, LaneId, agent_of};
use super::session::Task;

pub fn card_surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_lg)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn menu_trigger_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .my_neg_1()
        .ml_auto()
        .mr_neg_1()
        .size_6()
}

fn approval_look() -> Look {
    Look::new()
        .bg(theme().warning.opacity(0.1))
        .flex()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_md)
        .p_2p5()
        .transition(Moves::OPACITY, 300, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn sent_back_line_of(note: &str) -> String {
    if note.is_empty() {
        return "Sent back by you".to_string();
    }
    format!("Sent back by you: {note}")
}

fn timespan_of(task: &Task) -> Timespan {
    Timespan {
        started_at: Some(task.started_at),
        ended_at: task.ended_at,
    }
}

fn other_lanes_of(lane: LaneId) -> Vec<&'static Lane> {
    let others = LANES.iter().filter(|candidate| candidate.id != lane);
    others.collect()
}

fn dragging_look_of(is_dragging: bool) -> Look {
    if is_dragging {
        return Look::new().opacity(0.4);
    }
    Look::new()
}

pub fn card_look_of(is_dragging: bool) -> Look {
    cn([card_surface_look(), dragging_look_of(is_dragging)])
}

fn focus_field(id: &str) {
    page::focus_id(id);
}

fn run_approve(on_approve: Option<EventHandler<&'static str>>, task_id: &'static str) {
    let Some(on_approve) = on_approve else {
        return;
    };
    on_approve.call(task_id);
}

fn run_move(
    on_move: Option<EventHandler<(&'static str, LaneId)>>,
    task_id: &'static str,
    lane: LaneId,
) {
    let Some(on_move) = on_move else {
        return;
    };
    on_move.call((task_id, lane));
}

struct AgentChip {
    key: Key,
    agent_id: AgentId,
}

component!(AgentChip);

impl AgentChip {
    #[track_caller]
    pub fn new(agent_id: AgentId) -> Self {
        Self {
            key: Key::here(),
            agent_id,
        }
    }
}

impl RenderOnce for AgentChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { agent_id, .. } = self;

        let agent = agent_of(agent_id);
        let color = series_color_of(agent.series);
        div()
            .look(
                Look::new()
                    .flex()
                    .min_w_0()
                    .items_center()
                    .gap_1p5()
                    .text_xs()
                    .line_height(rems(1.0))
                    .font_weight(FontWeight::MEDIUM),
            )
            .child(MeshTile::new().seed(agent.name).color(color))
            .child(div().look(Look::new().truncate()).child(agent.name))
    }
}

struct Approval {
    key: Key,
    task_id: &'static str,
    request: &'static str,
    is_approve_pressed: bool,
    on_approve: Option<EventHandler<&'static str>>,
    on_send_back: Option<EventHandler<(&'static str, String)>>,
}

component!(Approval);

impl Approval {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            task_id: "",
            request: "",
            is_approve_pressed: false,
            on_approve: None,
            on_send_back: None,
        }
    }

    pub fn task_id(mut self, task_id: &'static str) -> Self {
        self.task_id = task_id;
        self
    }

    pub fn request(mut self, request: &'static str) -> Self {
        self.request = request;
        self
    }

    pub fn is_approve_pressed(mut self, is_approve_pressed: bool) -> Self {
        self.is_approve_pressed = is_approve_pressed;
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(&'static str) + 'static) -> Self {
        self.on_approve = Some(Callback::new(on_approve));
        self
    }

    pub fn on_send_back(mut self, on_send_back: impl Fn((&'static str, String)) + 'static) -> Self {
        self.on_send_back = Some(Callback::new(on_send_back));
        self
    }
}

impl RenderOnce for Approval {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            task_id,
            request,
            is_approve_pressed,
            on_approve,
            on_send_back,
            ..
        } = self;

        let note_id = use_id(window, cx);
        let is_asking = use_signal(window, cx, || false);
        let note = use_signal(window, cx, String::new);
        let approve_look = pressed_solid_of(is_approve_pressed);
        let field_id = note_id.clone();
        let ask = {
            let is_asking = is_asking.clone();
            move |_| {
                is_asking.set(true);
                focus_field(&field_id);
            }
        };
        let send_back = {
            let note = note.clone();
            let task_id = task_id;
            move |_: FormEvent| {
                prevent_default();
                let Some(on_send_back) = on_send_back.clone() else {
                    return;
                };
                let text = note();
                let trimmed = text.trim();
                let note_text = trimmed.to_string();
                on_send_back.call((task_id, note_text));
            }
        };
        div()
            .look(approval_look())
            .child(
                div()
                    .look(Look::new().text_xs().line_height(rems(1.25)))
                    .child(request),
            )
            .when(!is_asking(), |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_wrap().items_center().gap_2())
                        .child(
                            Button::new()
                                .look(approve_look)
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .on_click(move |_| run_approve(on_approve.clone(), task_id))
                                .child("Approve"),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .on_click(ask)
                                .child("Request changes"),
                        ),
                )
            })
            .child(
                Fold::new().open(is_asking()).child(control::form(
                    send_back,
                    div()
                        .look(Look::new().flex().flex_col().gap_2())
                        .child(
                            html::label()
                                .look(Look::new().sr_only())
                                .r#for(note_id.clone())
                                .child("What should change"),
                        )
                        .child(
                            Input::new()
                                .id(note_id.clone())
                                .size(ControlSize::Sm)
                                .placeholder("What should change?")
                                .value(note())
                                .on_value_change(move |value: String| note.set(value)),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().items_center().gap_2())
                                .child(
                                    Button::new()
                                        .r#type("submit")
                                        .size(ButtonSize::Sm)
                                        .child("Send back"),
                                )
                                .child(
                                    Button::new()
                                        .r#type("button")
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Ghost)
                                        .on_click(move |_| is_asking.set(false))
                                        .child("Cancel"),
                                ),
                        ),
                )),
            )
    }
}

struct CardMenu {
    key: Key,
    task_id: &'static str,
    title: &'static str,
    lane: LaneId,
    on_move: Option<EventHandler<(&'static str, LaneId)>>,
}

component!(CardMenu);

impl CardMenu {
    #[track_caller]
    pub fn new(lane: LaneId) -> Self {
        Self {
            key: Key::here(),
            task_id: "",
            title: "",
            lane,
            on_move: None,
        }
    }

    pub fn task_id(mut self, task_id: &'static str) -> Self {
        self.task_id = task_id;
        self
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn on_move(mut self, on_move: impl Fn((&'static str, LaneId)) + 'static) -> Self {
        self.on_move = Some(Callback::new(on_move));
        self
    }
}

impl RenderOnce for CardMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            task_id,
            title,
            lane,
            on_move,
            ..
        } = self;

        let variant_looks = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let trigger_look = cn([variant_looks, menu_trigger_look()]);
        let label = format!("Move {title}");
        let targets = other_lanes_of(lane);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .data(format!("card-menu={task_id}"), true)
                    .aria_label(label)
                    .child(EllipsisIcon::new()),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().min_w(rems(11.0)))
                    .align(Align::End)
                    .children(targets.into_iter().map(|target| {
                        DropdownMenuItem::new()
                            .key(target.id.value())
                            .on_click({
                                let on_move = on_move.clone();
                                let target = target.clone();
                                let task_id = task_id;
                                move |_| run_move(on_move.clone(), task_id, target.id)
                            })
                            .child(format!("Move to {}", target.label))
                    })),
            )
    }
}

pub struct TaskCardBody {
    key: Key,
    task: Task,
    pressed: Option<&'static str>,
    is_overlay: bool,
    on_approve: Option<EventHandler<&'static str>>,
    on_send_back: Option<EventHandler<(&'static str, String)>>,
    on_move: Option<EventHandler<(&'static str, LaneId)>>,
}

component!(TaskCardBody);

#[allow(dead_code)]
impl TaskCardBody {
    #[track_caller]
    pub fn new(task: Task) -> Self {
        Self {
            key: Key::here(),
            task,
            pressed: None,
            is_overlay: false,
            on_approve: None,
            on_send_back: None,
            on_move: None,
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn is_overlay(mut self, is_overlay: bool) -> Self {
        self.is_overlay = is_overlay;
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(&'static str) + 'static) -> Self {
        self.on_approve = Some(Callback::new(on_approve));
        self
    }

    pub fn on_send_back(mut self, on_send_back: impl Fn((&'static str, String)) + 'static) -> Self {
        self.on_send_back = Some(Callback::new(on_send_back));
        self
    }

    pub fn on_move(mut self, on_move: impl Fn((&'static str, LaneId)) + 'static) -> Self {
        self.on_move = Some(Callback::new(on_move));
        self
    }
}

impl RenderOnce for TaskCardBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            task,
            pressed,
            is_overlay,
            on_approve,
            on_send_back,
            on_move,
            ..
        } = self;

        let is_running = task.lane == LaneId::Running;
        let is_in_review = task.lane == LaneId::Review;
        let shows_approval = is_in_review && !is_overlay;
        let shows_approved = task.lane == LaneId::Done && task.was_approved;
        let sent_note = task.note.as_deref();
        let note_line = sent_note.map(sent_back_line_of);
        let cost = format_cost(task.cost_usd);
        let timespan = timespan_of(&task);
        let approve_key = format!("approve-{}", task.id);
        let is_approve_pressed = pressed == Some(approve_key.as_str());
        div()
            .look(Look::new().flex().flex_col().gap_2().p_2p5())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(AgentChip::new(task.agent_id))
                    .when(!is_overlay, |parent| {
                        parent.child(
                            CardMenu::new(task.lane)
                                .task_id(task.id)
                                .title(task.title)
                                .when_some(on_move, |parent, on_move| {
                                    parent.on_move(move |event| on_move.call(event))
                                }),
                        )
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(task.title),
            )
            .when_some(note_line, |parent, line| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.25)),
                        )
                        .child(line),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(LiveDuration::new().item(timespan).is_running(is_running))
                    .child(div().look(Look::new()).data("aria-hidden", true).child("·"))
                    .child(div().look(Look::new().tabular()).child(cost))
                    .when(shows_approved, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().ml_auto().flex().items_center().gap_1())
                                .child(
                                    CheckIcon::new().look(
                                        Look::new()
                                            .text_color(theme().success_foreground)
                                            .size_3p5(),
                                    ),
                                )
                                .child("Approved by you"),
                        )
                    }),
            )
            .when(shows_approval, |parent| {
                parent.child(
                    Approval::new()
                        .task_id(task.id)
                        .request(task.request)
                        .is_approve_pressed(is_approve_pressed)
                        .when_some(on_approve, |parent, on_approve| {
                            parent.on_approve(move |event| on_approve.call(event))
                        })
                        .when_some(on_send_back, |parent, on_send_back| {
                            parent.on_send_back(move |event| on_send_back.call(event))
                        }),
                )
            })
    }
}
