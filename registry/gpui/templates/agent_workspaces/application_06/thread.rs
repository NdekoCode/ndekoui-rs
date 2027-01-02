use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};

use super::agent_turn::{AgentTurn, OperatorTile};
use super::chips::AttachmentChip;
use super::data::{
    FOLLOW_UP_REPLY, LIVE_ID, NEW_ID, effort_word_of, past_session_of, skill_of, tool_of,
};
use super::session::{Decision, Turn, WorkspaceState};

fn person_bubble_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .max_w(relative(0.85))
        .self_end()
        .rounded(theme().radius_2xl)
        .rounded_br(theme().radius_md)
        .px_3p5()
        .py_2()
        .text_sm()
        .line_height(relative(1.625))
}

struct PersonBubble {
    key: Key,
    text: String,
}

component!(PersonBubble);

impl PersonBubble {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for PersonBubble {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { text, .. } = self;

        div().look(person_bubble_look()).child(text)
    }
}

fn settings_line_of(turn: &Turn) -> String {
    let effort = effort_word_of(turn.effort);
    let mut parts = vec![format!("{effort} effort")];
    for id in &turn.tool_ids {
        let tool = tool_of(*id);
        parts.push(tool.name.to_string());
    }
    for id in &turn.skill_ids {
        let skill = skill_of(*id);
        parts.push(skill.name.to_string());
    }
    parts.join(", ")
}

struct PersonMessage {
    key: Key,
    turn: Turn,
}

component!(PersonMessage);

impl PersonMessage {
    #[track_caller]
    pub fn new(turn: Turn) -> Self {
        Self {
            key: Key::here(),
            turn,
        }
    }
}

impl RenderOnce for PersonMessage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { turn, .. } = self;

        let has_files = !turn.attachments.is_empty();
        let settings = settings_line_of(&turn);

        div()
            .look(
                Look::new()
                    .flex()
                    .max_w(relative(0.85))
                    .flex_col()
                    .items_end()
                    .gap_1p5()
                    .self_end(),
            )
            .when(has_files, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_wrap().justify_end().gap_1p5())
                        .role(Role::List)
                        .aria_label("Sent with this message")
                        .children(turn.attachments.iter().cloned().map(|attachment| {
                            AttachmentChip::new(attachment.clone()).key(attachment.id.clone())
                        })),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.06))
                            .rounded(theme().radius_2xl)
                            .rounded_br(theme().radius_md)
                            .px_3p5()
                            .py_2()
                            .text_sm()
                            .line_height(relative(1.625)),
                    )
                    .child(turn.text.clone()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_right()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(settings),
            )
    }
}

struct CannedReply {
    key: Key,
    text: String,
}

roots!(CannedReply);

impl CannedReply {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderRoots for CannedReply {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { text, .. } = self;

        Roots::new().child(PersonBubble::new().text(text)).child(
            div()
                .look(Look::new().flex().items_start().gap_2p5())
                .child(OperatorTile::new())
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .min_w_0()
                                .flex_1()
                                .pt_1()
                                .text_sm()
                                .line_height(relative(1.625)),
                        )
                        .child(FOLLOW_UP_REPLY),
                ),
        )
    }
}

struct EmptySession {
    key: Key,
}

component!(EmptySession);

impl EmptySession {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for EmptySession {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .m_auto()
                    .flex()
                    .w_full()
                    .max_w_96()
                    .flex_col()
                    .items_center()
                    .gap_1p5()
                    .py_6()
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_base()
                            .line_height(rems(1.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .balance(),
                    )
                    .child("Describe the work"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0))
                            .line_height(relative(1.625))
                            .balance(),
                    )
                    .child(
                        "Attach a photo or a file, switch on the tools it may use and set how hard it thinks. Each step shows here as it happens.",
                    ),
            )
    }
}

struct PastSummary {
    key: Key,
    id: &'static str,
}

roots!(PastSummary);

impl PastSummary {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            id: "",
        }
    }

    pub fn id(mut self, id: &'static str) -> Self {
        self.id = id;
        self
    }
}

impl RenderRoots for PastSummary {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { id, .. } = self;

        let session = past_session_of(id);

        Roots::new()
            .child(PersonBubble::new().text(session.prompt.to_string()))
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2p5())
                    .child(OperatorTile::new())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .gap_2()
                                    .pt_1(),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_sm().line_height(relative(1.625)))
                                    .child(session.summary),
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
                                        "A summary of an earlier session. It cannot be continued here.",
                                    ),
                            ),
                    ),
            )
    }
}

struct TurnView {
    key: Key,
    turn: Turn,
    pressed: Option<&'static str>,
    is_active: bool,
    on_decide: EventHandler<Decision>,
}

roots!(TurnView);

impl TurnView {
    #[track_caller]
    pub fn new(turn: Turn) -> Self {
        Self {
            key: Key::here(),
            turn,
            pressed: None,
            is_active: false,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(Decision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderRoots for TurnView {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            turn,
            pressed,
            is_active,
            on_decide,
            ..
        } = self;

        Roots::new().child(PersonMessage::new(turn.clone())).child(
            AgentTurn::new(turn)
                .pressed(pressed)
                .is_active(is_active)
                .on_decide(move |event| on_decide.call(event)),
        )
    }
}

pub struct Thread {
    key: Key,
    state: WorkspaceState,
    pressed: Option<&'static str>,
    is_active: bool,
    on_decide: EventHandler<Decision>,
}

component!(Thread);

#[allow(dead_code)]
impl Thread {
    #[track_caller]
    pub fn new(state: WorkspaceState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            is_active: false,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(Decision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for Thread {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            state,
            pressed,
            is_active,
            on_decide,
            ..
        } = self;

        let follow = use_follow_bottom(window, cx, FollowBottomOptions::default());
        let active_id = state.active_id;
        let is_live = active_id == LIVE_ID;
        let is_new = active_id == NEW_ID;
        let is_other = !is_live;
        let is_past = is_other && !is_new;
        let has_turns = !state.turns.is_empty();
        let has_new_lines = !state.new_lines.is_empty();
        let shows_live_empty = is_live && !has_turns;
        let shows_new_empty = is_new && !has_new_lines;
        let new_lines = state.new_lines.iter().cloned().enumerate();

        div()
            .look(Look::new().min_h_0().flex_1().overflow_y_scroll())
            .track_scroll(&follow.handle())
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .min_h_full()
                            .w_full()
                            .max_w(rems(42.0))
                            .flex_col()
                            .gap_5()
                            .px_4()
                            .py_5(),
                    )
                    .when(shows_live_empty, |parent| parent.child(EmptySession::new()))
                    .when(is_live, |parent| {
                        parent.children(state.turns.iter().cloned().flat_map(|turn| {
                            TurnView::new(turn.clone())
                                .key(turn.id)
                                .pressed(pressed)
                                .is_active(is_active)
                                .on_decide({
                                    let on_decide = on_decide.clone();
                                    move |event| on_decide.call(event)
                                })
                                .roots(window, cx)
                        }))
                    })
                    .when(shows_new_empty, |parent| parent.child(EmptySession::new()))
                    .when(is_new, |parent| {
                        parent.children(new_lines.flat_map(|(index, text)| {
                            CannedReply::new().key(index).text(text).roots(window, cx)
                        }))
                    })
                    .when(is_past, |parent| {
                        parent.children(PastSummary::new().id(active_id).roots(window, cx))
                    }),
            )
            .child(follow.probe())
    }
}
