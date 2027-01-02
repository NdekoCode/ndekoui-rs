use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::approval_card::ApprovalCard;
use super::cited_answer::CitedAnswer;
use super::data::{
    ASSISTANT_NAME, ASSISTANT_SERIES, ChatLine, FOLLOW_UP_REPLY, LIVE_ID, LIVE_SUGGESTIONS, NEW_ID,
    NEW_SUGGESTIONS, Speaker, chat_of,
};
use super::session::{ChatState, Decision, RequestView, Stage, request_view_of, shows_answer_of};
use super::thinking_block::ThinkingBlock;
use super::work_line::WorkLine;

fn suggestion_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .w_full()
        .cursor_pointer()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.07)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
}

fn is_stopped_mid_answer(state: &ChatState) -> bool {
    let is_stopped = state.stage == Stage::Stopped;
    let was_answering = state.stopped_from == Some(Stage::Answering);
    is_stopped && was_answering
}

struct AssistantTile {
    key: Key,
}

component!(AssistantTile);

impl AssistantTile {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AssistantTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let color = series_color_of(ASSISTANT_SERIES);
        MeshTile::new()
            .seed(ASSISTANT_NAME)
            .color(color)
            .size(MeshTileSize::Lg)
    }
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

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.06))
                    .max_w(relative(0.85))
                    .self_end()
                    .rounded(theme().radius_2xl)
                    .rounded_br(theme().radius_md)
                    .px_3p5()
                    .py_2()
                    .text_sm()
                    .line_height(relative(1.625)),
            )
            .child(text)
    }
}

struct AssistantLine {
    key: Key,
    text: &'static str,
}

component!(AssistantLine);

impl AssistantLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: "",
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }
}

impl RenderOnce for AssistantLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { text, .. } = self;

        div()
            .look(Look::new().flex().items_start().gap_2p5())
            .child(AssistantTile::new())
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .pt_1()
                            .text_sm()
                            .line_height(relative(1.625)),
                    )
                    .child(text),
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
                .child(AssistantTile::new())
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

fn line_of(line: &ChatLine) -> AnyElement {
    if line.from == Speaker::Person {
        return PersonBubble::new().text(line.text).into_any_element();
    }
    AssistantLine::new().text(line.text).into_any_element()
}

struct EmptyChat {
    key: Key,
    suggestions: &'static [&'static str],
    on_suggest: EventHandler<&'static str>,
}

component!(EmptyChat);

impl EmptyChat {
    #[track_caller]
    pub fn new(suggestions: &'static [&'static str]) -> Self {
        Self {
            key: Key::here(),
            suggestions,
            on_suggest: Callback::new(|_| {}),
        }
    }

    pub fn on_suggest(mut self, on_suggest: impl Fn(&'static str) + 'static) -> Self {
        self.on_suggest = Callback::new(on_suggest);
        self
    }
}

impl RenderOnce for EmptyChat {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            suggestions,
            on_suggest,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .m_auto()
                    .flex()
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .items_center()
                    .gap_5()
                    .py_6()
                    .text_center(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().items_center().gap_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_base()
                                    .line_height(rems(1.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child("Ask about your shipments"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .max_w_80()
                                    .text_size(px(13.0))
                                    .line_height(relative(1.625))
                                    .balance(),
                            )
                            .child(
                                "The plan, every tool call and the cost of the run show in the details while the answer is written.",
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().w_full().flex_col().gap_1p5())
                    .role(Role::List)
                    .aria_label("Suggested questions")
                    .children(
                        suggestions
                            .iter()
                            .copied()
                            .map(|text| {
                                div()
                                    .id(text)
                                    .look(Look::new().flex())
                                    .child(
                                        html::button()
                                            .look(suggestion_look())
                                            .on_click({
                                                let on_suggest = on_suggest.clone();
                                                let text = text;
                                                move |_| on_suggest.call(text)
                                            })
                                            .child(text),
                                    )
                            }),
                    ),
            )
    }
}

struct LiveChat {
    key: Key,
    state: ChatState,
    pressed: Option<&'static str>,
    is_active: bool,
    on_decide: EventHandler<Decision>,
    can_show_details: bool,
    on_show_details: EventHandler<()>,
    on_suggest: EventHandler<&'static str>,
}

roots!(LiveChat);

impl LiveChat {
    #[track_caller]
    pub fn new(state: ChatState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            is_active: false,
            on_decide: Callback::new(|_| {}),
            can_show_details: false,
            on_show_details: Callback::new(|_| {}),
            on_suggest: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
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

    pub fn can_show_details(mut self, can_show_details: bool) -> Self {
        self.can_show_details = can_show_details;
        self
    }

    pub fn on_show_details(mut self, on_show_details: impl Fn(()) + 'static) -> Self {
        self.on_show_details = Callback::new(on_show_details);
        self
    }

    pub fn on_suggest(mut self, on_suggest: impl Fn(&'static str) + 'static) -> Self {
        self.on_suggest = Callback::new(on_suggest);
        self
    }
}

impl RenderRoots for LiveChat {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            state,
            pressed,
            is_active,
            on_decide,
            can_show_details,
            on_show_details,
            on_suggest,
            ..
        } = self;

        let Some(question) = state.question.clone() else {
            return Roots::new().child(
                EmptyChat::new(LIVE_SUGGESTIONS).on_suggest(move |event| on_suggest.call(event)),
            );
        };
        let stage = state.stage;
        let request_view = request_view_of(&state);
        let shows_request = request_view != RequestView::None;
        let shows_plan = !state.plan.is_empty();
        let shows_answer = shows_answer_of(&state);
        let is_answering = stage == Stage::Answering;
        let is_streaming = is_answering || is_stopped_mid_answer(&state);
        let is_running = is_answering && is_active;
        Roots::new()
            .child(PersonBubble::new().text(question))
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2p5())
                    .child(AssistantTile::new())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .gap_3()
                                    .pt_1(),
                            )
                            .child(div().look(Look::new().sr_only()).child(ASSISTANT_NAME))
                            .child(
                                ThinkingBlock::new(stage)
                                    .is_active(is_active)
                                    .when_some(state.started_at, |parent, started_at| {
                                        parent.started_at(started_at)
                                    })
                                    .when_some(
                                        state.thought_ended_at,
                                        |parent, thought_ended_at| {
                                            parent.thought_ended_at(thought_ended_at)
                                        },
                                    ),
                            )
                            .when(shows_plan, |parent| {
                                parent.child(
                                    WorkLine::new(state.plan.clone(), stage)
                                        .when_some(state.started_at, |parent, started_at| {
                                            parent.started_at(started_at)
                                        })
                                        .when_some(state.ended_at, |parent, ended_at| {
                                            parent.ended_at(ended_at)
                                        })
                                        .can_show_details(can_show_details)
                                        .on_show_details(move |event| on_show_details.call(event)),
                                )
                            })
                            .when(shows_request, |parent| {
                                parent.child(
                                    ApprovalCard::new(request_view)
                                        .when_some(pressed, |parent, pressed| {
                                            parent.pressed(pressed)
                                        })
                                        .on_decide(move |event| on_decide.call(event)),
                                )
                            })
                            .when(shows_answer, |parent| {
                                parent.child(
                                    CitedAnswer::new()
                                        .is_streaming(is_streaming)
                                        .is_running(is_running)
                                        .when_some(
                                            state.demo_lit_source,
                                            |parent, demo_lit_source| {
                                                parent.demo_lit_source(demo_lit_source)
                                            },
                                        ),
                                )
                            }),
                    ),
            )
            .children(
                state
                    .follow_ups
                    .iter()
                    .enumerate()
                    .flat_map(|(index, text)| {
                        CannedReply::new()
                            .key(index)
                            .text(text.clone())
                            .roots(window, cx)
                    }),
            )
    }
}

pub struct Thread {
    key: Key,
    state: ChatState,
    pressed: Option<&'static str>,
    is_active: bool,
    on_decide: EventHandler<Decision>,
    can_show_details: bool,
    on_show_details: EventHandler<()>,
    on_suggest: EventHandler<&'static str>,
}

component!(Thread);

#[allow(dead_code)]
impl Thread {
    #[track_caller]
    pub fn new(state: ChatState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            is_active: false,
            on_decide: Callback::new(|_| {}),
            can_show_details: false,
            on_show_details: Callback::new(|_| {}),
            on_suggest: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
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

    pub fn can_show_details(mut self, can_show_details: bool) -> Self {
        self.can_show_details = can_show_details;
        self
    }

    pub fn on_show_details(mut self, on_show_details: impl Fn(()) + 'static) -> Self {
        self.on_show_details = Callback::new(on_show_details);
        self
    }

    pub fn on_suggest(mut self, on_suggest: impl Fn(&'static str) + 'static) -> Self {
        self.on_suggest = Callback::new(on_suggest);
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
            can_show_details,
            on_show_details,
            on_suggest,
            ..
        } = self;

        let follow = use_follow_bottom(window, cx, FollowBottomOptions::default());
        let active_id = state.active_id;
        let is_live = active_id == LIVE_ID;
        let is_new = active_id == NEW_ID;
        let is_writable = is_live || is_new;
        let is_past = !is_writable;
        let has_new_lines = !state.new_lines.is_empty();
        let shows_new_empty = is_new && !has_new_lines;
        let new_lines = state.new_lines.clone();
        let past_lines = chat_of(active_id).lines;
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
                    .when(is_live, |parent| {
                        parent.children(
                            LiveChat::new(state)
                                .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                                .is_active(is_active)
                                .on_decide(move |event| on_decide.call(event))
                                .can_show_details(can_show_details)
                                .on_show_details(move |event| on_show_details.call(event))
                                .on_suggest({
                                    let on_suggest = on_suggest.clone();
                                    move |event| on_suggest.call(event)
                                })
                                .roots(window, cx),
                        )
                    })
                    .when(shows_new_empty, |parent| {
                        parent.child(
                            EmptyChat::new(NEW_SUGGESTIONS)
                                .on_suggest(move |event| on_suggest.call(event)),
                        )
                    })
                    .when(is_new, |parent| {
                        parent.children(new_lines.into_iter().enumerate().flat_map(
                            |(index, text)| {
                                CannedReply::new().key(index).text(text).roots(window, cx)
                            },
                        ))
                    })
                    .when(is_past, |parent| {
                        parent.children(past_lines.iter().map(|line| line_of(line)))
                    }),
            )
            .child(follow.probe())
    }
}
