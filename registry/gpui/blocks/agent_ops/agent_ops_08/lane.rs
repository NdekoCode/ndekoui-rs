use gpui::Role;
use ndekoui_gpui::dnd::{use_draggable, use_droppable};
use ndekoui_gpui::motion::{TravelGroup, use_layout_slide, use_position_travel};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::motion_presets::spring_of;

use super::data::{Lane, LaneId};
use super::session::Task;
use super::task_card::{TaskCardBody, card_look_of};

fn lane_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_xl)
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .at_container(px(768.0), |look| look.p_2())
}

fn dot_look() -> Look {
    Look::new().size_2().flex_shrink_0().rounded_full()
}

fn count_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .text_color(theme().muted_foreground)
        .flex()
        .h_5()
        .min_w_5()
        .items_center()
        .justify_center()
        .rounded(theme().radius_sm)
        .px_1p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn empty_slot_look() -> Look {
    Look::new()
        .hairline_border()
        .text_color(theme().muted_foreground)
        .flex()
        .min_h_16()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
        .border_dashed()
        .px_3()
        .py_2()
        .text_center()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn card_grab_look() -> Look {
    Look::new()
        .cursor_grab()
        .select_none()
        .active(|look| look.cursor_grabbing())
}

fn dot_look_of(lane: LaneId) -> Look {
    match lane {
        LaneId::Running => Look::new().bg(theme().info),
        LaneId::Review => Look::new().bg(theme().warning),
        LaneId::Done => Look::new().bg(theme().success),
    }
}

fn tasks_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "task";
    }
    "tasks"
}

fn lane_tone_of(is_target: bool) -> Look {
    if is_target {
        return Look::new()
            .ring(px(2.0), theme().primary.opacity(0.25))
            .at_container(px(768.0), |look| look.bg(theme().primary.opacity(0.06)));
    }
    Look::new()
        .ring(px(0.0), transparent_black())
        .at_container(px(768.0), |look| look.bg(theme().foreground.opacity(0.03)))
}

fn slot_tone_of(is_target: bool) -> Look {
    if is_target {
        return Look::new().border_color(theme().primary.opacity(0.4));
    }
    Look::new().border_color(theme().foreground.opacity(0.2))
}

struct DraggableCard {
    key: Key,
    task: Task,
    group: TravelGroup,
    pressed: Option<&'static str>,
    on_approve: EventHandler<&'static str>,
    on_send_back: EventHandler<(&'static str, String)>,
    on_move: EventHandler<(&'static str, LaneId)>,
}

component!(DraggableCard);

impl DraggableCard {
    #[track_caller]
    pub fn new(task: Task, group: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            task,
            group,
            pressed: None,
            on_approve: Callback::new(|_| {}),
            on_send_back: Callback::new(|_| {}),
            on_move: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(&'static str) + 'static) -> Self {
        self.on_approve = Callback::new(on_approve);
        self
    }

    pub fn on_send_back(mut self, on_send_back: impl Fn((&'static str, String)) + 'static) -> Self {
        self.on_send_back = Callback::new(on_send_back);
        self
    }

    pub fn on_move(mut self, on_move: impl Fn((&'static str, LaneId)) + 'static) -> Self {
        self.on_move = Callback::new(on_move);
        self
    }
}

impl RenderOnce for DraggableCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            task,
            group,
            pressed,
            on_approve,
            on_send_back,
            on_move,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let travel = spring_of(reduce);
        let layout_id = format!("{}:{}", task.id, task.drops);
        let card_group = group.part(&layout_id);
        let moved = use_position_travel(window, cx, card_group, travel);
        let draggable = use_draggable(window, cx, task.id.to_string());
        let is_dragging = draggable.is_dragging();
        let look = card_look_of(is_dragging);
        let card_look = cn([card_grab_look(), look]);
        div()
            .look(Look::new().relative())
            .child(
                div()
                    .look(card_look)
                    .child(
                        TaskCardBody::new(task)
                            .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                            .on_approve(move |event| on_approve.call(event))
                            .on_send_back(move |event| on_send_back.call(event))
                            .on_move(move |event| on_move.call(event)),
                    )
                    .carried(draggable.handle())
                    .carried(draggable),
            )
            .carried(moved)
    }
}

pub struct BoardLane {
    key: Key,
    lane: &'static Lane,
    tasks: Vec<Task>,
    placement: String,
    group: TravelGroup,
    pressed: Option<&'static str>,
    on_approve: EventHandler<&'static str>,
    on_send_back: EventHandler<(&'static str, String)>,
    on_move: EventHandler<(&'static str, LaneId)>,
}

component!(BoardLane);

#[allow(dead_code)]
impl BoardLane {
    #[track_caller]
    pub fn new(lane: &'static Lane, tasks: Vec<Task>, group: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            lane,
            tasks,
            placement: String::new(),
            group,
            pressed: None,
            on_approve: Callback::new(|_| {}),
            on_send_back: Callback::new(|_| {}),
            on_move: Callback::new(|_| {}),
        }
    }

    pub fn placement(mut self, placement: impl Into<String>) -> Self {
        self.placement = placement.into();
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(&'static str) + 'static) -> Self {
        self.on_approve = Callback::new(on_approve);
        self
    }

    pub fn on_send_back(mut self, on_send_back: impl Fn((&'static str, String)) + 'static) -> Self {
        self.on_send_back = Callback::new(on_send_back);
        self
    }

    pub fn on_move(mut self, on_move: impl Fn((&'static str, LaneId)) + 'static) -> Self {
        self.on_move = Callback::new(on_move);
        self
    }
}

impl RenderOnce for BoardLane {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            lane,
            tasks,
            placement,
            group,
            pressed,
            on_approve,
            on_send_back,
            on_move,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let travel = spring_of(reduce);
        let slide = use_layout_slide(window, cx);
        let lane_id = lane.id.value();
        let droppable = use_droppable(window, cx, lane_id.to_string());
        slide.follow(&placement, &travel, reduce);
        let count = tasks.len();
        let is_empty = count == 0;
        let tasks_word = tasks_word_of(count);
        let is_target = droppable.is_over();
        let own_lane_look = cn([lane_look(), lane_tone_of(is_target)]);
        let slot_look = cn([empty_slot_look(), slot_tone_of(is_target)]);
        let own_dot_look = cn([dot_look(), dot_look_of(lane.id)]);
        div()
            .look(own_lane_look)
            .role(Role::Region)
            .aria_label(lane.label)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_8()
                            .items_center()
                            .gap_2()
                            .at_container(px(768.0), |look| look.px_1()),
                    )
                    .child(div().look(own_dot_look).data("aria-hidden", true))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(lane.label),
                    )
                    .child(
                        div()
                            .look(count_look())
                            .child(MotionNumber::new().value(count as f64))
                            .child(
                                div()
                                    .look(Look::new().sr_only())
                                    .child(format!(" {tasks_word}")),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .role(Role::List)
                    .children(tasks.iter().map(|task| {
                        DraggableCard::new(task.clone(), group)
                            .key(task.id)
                            .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                            .on_approve({
                                let on_approve = on_approve.clone();
                                move |event| on_approve.call(event)
                            })
                            .on_send_back({
                                let on_send_back = on_send_back.clone();
                                move |event| on_send_back.call(event)
                            })
                            .on_move({
                                let on_move = on_move.clone();
                                move |event| on_move.call(event)
                            })
                    })),
            )
            .when(is_empty, |parent| {
                parent.child(div().look(slot_look).child(lane.empty_line))
            })
            .child(droppable.probe())
    }
}
