use gpui::{FocusHandle, Role};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page, paint};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{ApprovalId, agent_of, approval_of};
use super::session::Decision;

const CHECK_PATH: &str = "M5 10.4 8.6 14 15 6.6";

const SETTLE_MS: u64 = 300;

const DRAW_MS: u64 = 500;
const DRAW_DELAY_MS: u64 = 120;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .rounded(theme().radius_xl)
        .p_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Waiting,
    Moving,
    Done,
}

fn mark_style_of(phase: Phase, should_reduce_motion: bool) -> Look {
    match (phase, should_reduce_motion) {
        (Phase::Waiting, false) => Look::new().opacity(0.0).scale(1.04),
        (Phase::Waiting, true) => Look::new().opacity(0.0),
        (Phase::Moving, _) => Look::new().opacity(1.0).scale(1.0).transition(
            Moves::OPACITY | Moves::MOVE,
            SETTLE_MS,
            Curve::OutStrong,
        ),
        (Phase::Done, _) => Look::new().opacity(1.0),
    }
}

fn hidden_share_of(phase: Phase, should_reduce_motion: bool) -> f32 {
    let is_waiting = phase == Phase::Waiting;
    let is_undrawn = is_waiting && !should_reduce_motion;
    if is_undrawn {
        return 1.0;
    }
    0.0
}

fn stroke_look_of(phase: Phase, should_reduce_motion: bool) -> Look {
    let hidden_share = hidden_share_of(phase, should_reduce_motion);
    let look = Look::new()
        .stroke_dash(&[1.0, 2.0])
        .stroke_offset(hidden_share);
    let is_moving = phase == Phase::Moving;
    if !is_moving {
        return look;
    }
    look.transition(Moves::SIZE, DRAW_MS, Curve::OutStrong)
        .transition_delay(DRAW_DELAY_MS)
}

fn key_of_approval(approval_id: &ApprovalId) -> ApprovalId {
    *approval_id
}

struct CalmMark {
    key: Key,
}

component!(CalmMark);

impl CalmMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalmMark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let phase = use_signal(window, cx, || Phase::Waiting);
        let element = use_signal(window, cx, || None::<FocusHandle>);
        let timeouts = use_timeouts(window, cx);
        use_effect(window, cx, {
            let element = element.clone();
            let phase = phase.clone();
            move || {
                let Some(mounted) = element() else {
                    return;
                };
                let is_waiting = *phase.peek() == Phase::Waiting;
                if !is_waiting {
                    return;
                }
                let phase = phase;
                spawn({
                    let timeouts = timeouts.clone();
                    async move {
                        let _ = page::rect_of(&mounted);
                        phase.set(Phase::Moving);
                        let moves_ms = DRAW_DELAY_MS + DRAW_MS;
                        timeouts.schedule(move || phase.set(Phase::Done), moves_ms);
                    }
                });
            }
        });
        let reduce = should_reduce_motion();
        let current = phase();
        let mark_style = mark_style_of(current, reduce);
        let stroke_look = stroke_look_of(current, reduce);

        html::tag()
            .look(cn([
                mark_style,
                Look::new()
                    .bg(theme().success.opacity(0.1))
                    .text_color(theme().success_foreground)
                    .flex()
                    .size_10()
                    .items_center()
                    .justify_center()
                    .rounded_full(),
            ]))
            .data("aria-hidden", true)
            .on_mounted(move |event| element.set(Some(event)))
            .child(
                paint::vector(20.0, 20.0).look(Look::new().size_5()).shape(
                    paint::path(CHECK_PATH)
                        .look(cn([
                            Look::new().stroke_width(px(1.75)),
                            Look::new().using(|look, vars| look.stroke(vars.current())),
                            stroke_look,
                        ]))
                        .attribute("fill", "none")
                        .attribute("stroke-linecap", "round")
                        .attribute("stroke-linejoin", "round")
                        .attribute("pathLength", "1"),
                ),
            )
    }
}

struct RequestItem {
    key: Key,
    approval_id: ApprovalId,
    presence: PresenceRow,
    motion: PresenceMotion,
    pressed: Option<&'static str>,
    on_decide: EventHandler<(ApprovalId, Decision)>,
}

component!(RequestItem);

impl RequestItem {
    #[track_caller]
    pub fn new(approval_id: ApprovalId, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            approval_id,
            presence,
            motion,
            pressed: None,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn((ApprovalId, Decision)) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for RequestItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            approval_id,
            presence,
            motion,
            pressed,
            on_decide,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let approval = approval_of(approval_id);
        let agent = agent_of(approval.agent_id);
        let approve_control = format!("approve-{}", approval_id.value());
        let is_approve_pressed = pressed.is_some_and(|control| control == approve_control);
        let approve_look = pressed_solid_of(is_approve_pressed);
        let approve_label = format!("Approve: {}", approval.title);
        let deny_label = format!("Deny: {}", approval.title);

        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_2p5()
                            .px_3()
                            .py_2p5()
                            .at_container(px(576.0), |look| look.flex_row().items_center().gap_4()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().items_start().gap_3())
                            .child(MeshTile::new().seed(agent.name).size(MeshTileSize::Lg))
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(approval.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(format!("{} · {}", agent.name, approval.detail)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_shrink_0()
                                    .items_center()
                                    .gap_2()
                                    .pl_10()
                                    .at_container(px(576.0), |look| look.pl_0()),
                            )
                            .child(
                                Button::new()
                                    .look(approve_look)
                                    .r#type("button")
                                    .size(ButtonSize::Sm)
                                    .aria_label(approve_label)
                                    .on_click({
                                        let approval_id = approval_id.clone();
                                        let on_decide = on_decide.clone();
                                        move |_| on_decide.call((approval_id, Decision::Approved))
                                    })
                                    .child("Approve"),
                            )
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .size(ButtonSize::Sm)
                                    .variant(ButtonVariant::Outline)
                                    .aria_label(deny_label)
                                    .on_click(move |_| {
                                        on_decide.call((approval_id, Decision::Denied))
                                    })
                                    .child("Deny"),
                            ),
                    ),
            )
            .carried(presence)
    }
}

pub struct NeedsYou {
    key: Key,
    pending: Vec<ApprovalId>,
    pressed: Option<&'static str>,
    on_decide: EventHandler<(ApprovalId, Decision)>,
}

component!(NeedsYou);

#[allow(dead_code)]
impl NeedsYou {
    #[track_caller]
    pub fn new(pending: Vec<ApprovalId>) -> Self {
        Self {
            key: Key::here(),
            pending,
            pressed: None,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn((ApprovalId, Decision)) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for NeedsYou {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            pending,
            pressed,
            on_decide,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let pending_count = pending.len();
        let pending_value = pending_count as f64;
        let is_empty = pending_count == 0;
        let list = use_presence_list(window, cx, &pending, key_of_approval, PresenceMode::Sync);
        let rows = list.rows();
        let empty = use_presence(window, cx, is_empty, row_motion);

        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Needs you")
            .child(
                div()
                    .look(Look::new().flex().h_9().items_center().gap_2().px_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Needs you"),
                    )
                    .child(
                        div()
                            .look(count_look())
                            .child(MotionNumber::new().value(pending_value)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(
                        rows
                            .into_iter()
                            .map(|row| {
                                RequestItem::new(row.item, row.presence, row_motion)
                                    .key(row.key.value())
                                    .pressed(pressed)
                                    .on_decide({
                                        let on_decide = on_decide.clone();
                                        move |event| on_decide.call(event)
                                    })
                            }),
                    ),
            )
            .when(
                empty.is_mounted(),
                |parent| {
                    parent
                        .child(
                            div()
                                .look(cn([Look::new().overflow_hidden(), empty.look()]))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .items_center()
                                                .gap_3()
                                                .px_3()
                                                .pt_1p5()
                                                .pb_3(),
                                        )
                                        .child(CalmMark::new())
                                        .child(
                                            div()
                                                .look(Look::new().flex().flex_col().gap_0p5())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_size(px(13.0))
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child("Nothing waits on you"),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().muted_foreground)
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child(
                                                            "Agents ask here before they send or change anything",
                                                        ),
                                                ),
                                        ),
                                )
                                .carried(empty),
                        )
                },
            )
    }
}
