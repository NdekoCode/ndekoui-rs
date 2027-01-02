use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{ArrowUpIcon, BotIcon, CheckIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::input::Input;
use crate::components::ui::streamed_text::{StreamedWords, use_revealed_count};

use super::session::{ChatTurn, TurnRole};

const WORD_MS: u32 = 48;

fn list_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .h_72()
        .flex_col()
        .overflow_y_scroll()
        .rounded(theme().radius_xl)
        .p_3()
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn person_bubble_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .max_w(relative(0.85))
        .rounded(theme().radius_2xl)
        .rounded_br(theme().radius_md)
        .px_3p5()
        .py_2()
        .text_sm()
        .line_height(relative(1.625))
}

fn tool_line_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .items_center()
        .gap_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::OPACITY, 300, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn agent_tile_look() -> Look {
    Look::new()
        .gem_plate(theme().primary)
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
}

fn words_of(text: &str) -> Vec<String> {
    let words = text.split(' ').map(String::from);
    words.collect()
}

fn scroll_to_end(mark: String) {
    scroll_to_end_script(&mark);
}

struct StreamedReply {
    key: Key,
    text: String,
    is_active: bool,
}

component!(StreamedReply);

impl StreamedReply {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
            is_active: false,
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

impl RenderOnce for StreamedReply {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            text, is_active, ..
        } = self;

        let words = words_of(&text);
        let total = words.len();
        let count = use_revealed_count(window, cx, total, is_active, WORD_MS, 1);

        html::inline()
            .look(Look::new().text_sm().line_height(relative(1.625)))
            .child(div().look(Look::new().sr_only()).child(text))
            .child(
                div().look(Look::new()).data("aria-hidden", true).child(
                    StreamedWords::new()
                        .words(words)
                        .shown(count)
                        .keeps_place(false),
                ),
            )
    }
}

struct AgentTile {
    key: Key,
}

component!(AgentTile);

impl AgentTile {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(agent_tile_look())
            .data("aria-hidden", true)
            .child(BotIcon::new().look(Look::new().size_3p5()))
    }
}

struct TurnRow {
    key: Key,
    turn: ChatTurn,
    is_active: bool,
    should_stream: bool,
}

component!(TurnRow);

impl TurnRow {
    #[track_caller]
    pub fn new(turn: ChatTurn) -> Self {
        Self {
            key: Key::here(),
            turn,
            is_active: false,
            should_stream: false,
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn should_stream(mut self, should_stream: bool) -> Self {
        self.should_stream = should_stream;
        self
    }
}

impl RenderOnce for TurnRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            turn,
            is_active,
            should_stream,
            ..
        } = self;

        if turn.role == TurnRole::Person {
            return div()
                .look(Look::new().flex().justify_end())
                .child(div().look(person_bubble_look()).child(turn.text.clone()))
                .into_any_element();
        }

        div()
            .look(Look::new().flex().items_start().gap_2p5())
            .child(AgentTile::new())
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1p5())
                    .when_some(turn.tool, |parent, tool| {
                        parent.child(
                            div()
                                .look(tool_line_look())
                                .child(
                                    CheckIcon::new().look(
                                        Look::new()
                                            .text_color(theme().success_foreground)
                                            .size_3p5()
                                            .flex_shrink_0(),
                                    ),
                                )
                                .child(tool),
                        )
                    })
                    .when(should_stream, |parent| {
                        parent.child(
                            StreamedReply::new()
                                .text(turn.text.clone())
                                .is_active(is_active),
                        )
                    })
                    .when(!should_stream, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().text_sm().line_height(relative(1.625)))
                                .child(turn.text.clone()),
                        )
                    }),
            )
            .into_any_element()
    }
}

pub struct TestChat {
    key: Key,
    agent_name: String,
    turns: Vec<ChatTurn>,
    draft: String,
    is_answering: bool,
    is_active: bool,
    should_reduce_motion: bool,
    pressed: Option<&'static str>,
    on_draft_change: EventHandler<String>,
    on_send: EventHandler<()>,
}

component!(TestChat);

#[allow(dead_code)]
impl TestChat {
    #[track_caller]
    pub fn new(turns: Vec<ChatTurn>) -> Self {
        Self {
            key: Key::here(),
            agent_name: String::new(),
            turns,
            draft: String::new(),
            is_answering: false,
            is_active: false,
            should_reduce_motion: false,
            pressed: None,
            on_draft_change: Callback::new(|_| {}),
            on_send: Callback::new(|_| {}),
        }
    }

    pub fn agent_name(mut self, agent_name: impl Into<String>) -> Self {
        self.agent_name = agent_name.into();
        self
    }

    pub fn draft(mut self, draft: impl Into<String>) -> Self {
        self.draft = draft.into();
        self
    }

    pub fn is_answering(mut self, is_answering: bool) -> Self {
        self.is_answering = is_answering;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn should_reduce_motion(mut self, should_reduce_motion: bool) -> Self {
        self.should_reduce_motion = should_reduce_motion;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_draft_change(mut self, on_draft_change: impl Fn(String) + 'static) -> Self {
        self.on_draft_change = Callback::new(on_draft_change);
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(()) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }
}

impl RenderOnce for TestChat {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            agent_name,
            turns,
            draft,
            is_answering,
            is_active,
            should_reduce_motion,
            pressed,
            on_draft_change,
            on_send,
            ..
        } = self;

        let field_id = use_id(window, cx);
        let label_for = field_id.clone();
        let list_mark = use_id(window, cx);
        let is_list_mounted = use_signal(window, cx, || false);
        let turn_count = turns.len();
        let is_empty = turn_count == 0;
        let has_text = !draft.trim().is_empty();
        let can_send = has_text && !is_answering;
        let should_stream = !should_reduce_motion;
        let is_send_pressed = pressed == Some("send");
        let send_look = cn([
            Look::new().flex_shrink_0(),
            pressed_solid_of(is_send_pressed),
        ]);
        let shown_mark = is_list_mounted().then(|| list_mark.clone());
        use_reactive_effect(
            window,
            cx,
            (turn_count, is_answering, shown_mark.clone()),
            move |(_turn_count, _is_answering, shown_mark)| {
                let Some(mark) = shown_mark else {
                    return;
                };
                scroll_to_end(mark);
            },
        );
        let submit = move |_: FormEvent| {
            prevent_default();
            on_send.call(());
        };

        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                html::tag()
                    .look(list_look())
                    .when_some(
                        shown_mark,
                        |parent, mark| {
                            parent.data(format!("ndekoui-chat={}", mark), true)
                        },
                    )
                    .on_mounted(move |_| is_list_mounted.set(true))
                    .when(
                        is_empty,
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .m_auto()
                                                .max_w_80()
                                                .text_center()
                                                .text_size(px(13.0)),
                                        )
                                        .child(
                                            "Ask what a customer would ask. The replies are canned for this demo: nothing is sent to a model.",
                                        ),
                                )
                        },
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .role(Role::List)
                            .aria_label("Test conversation")
                            .children(
                                turns
                                    .iter()
                                    .map(|turn| {
                                        TurnRow::new(turn.clone())
                                            .key(turn.id)
                                            .is_active(is_active)
                                            .should_stream(should_stream)
                                    }),
                            ),
                    )
                    .when(
                        is_answering,
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex()
                                                .items_center()
                                                .gap_2()
                                                .pt_3()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .bg(theme().primary)
                                                        .size_1p5()
                                                        .animate(Animation::Pulse)
                                                        .rounded_full(),
                                                )
                                                .data("aria-hidden", true),
                                        )
                                        .child(format!("{agent_name} is thinking")),
                                )
                        },
                    ),
            )
            .child(
                control::form(
                    submit,
                    div()
                        .look(Look::new().flex().items_center().gap_2())
                        .child(
                            html::label()
                                .look(Look::new().sr_only())
                                .r#for(label_for)
                                .child("Message to test the agent"),
                        )
                        .child(
                            Input::new()
                                .id(field_id)
                                .placeholder("Ask as a customer")
                                .value(draft)
                                .on_value_change(move |text: String| {
                                    on_draft_change.call(text)
                                }),
                        )
                        .child(
                            Button::new()
                                .look(send_look)
                                .r#type("submit")
                                .size(ButtonSize::Icon)
                                .aria_label("Send the message")
                                .disabled(!can_send)
                                .child(ArrowUpIcon::new()),
                        ),
                ),
            )
    }
}

pub(super) fn scroll_to_end_script(mark: &str) {
    page::scroll_to_end_on(&format!("ndekoui-chat={mark}"), false);
}
