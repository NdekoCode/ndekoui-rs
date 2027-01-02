use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ArrowUpIcon, MessageCircleIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::CallStatus;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::words::words_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::streamed_text::{StreamedWords, shown_count_of, use_revealed_count};

use super::chat_session::{Phase, WORD_MS, is_answering};
use super::data::{ASSISTANT_NAME, ExchangeId, PERSON_NAME, SUGGESTIONS, ToolLine, exchange_of};

fn field_look() -> Look {
    let ink = theme().foreground;
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, ink.opacity(0.12))
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .dark(move |look| look.bg(ink.opacity(0.04)).ring_color(ink.opacity(0.15)))
        .flex()
        .items_end()
        .gap_2()
        .p_2()
        .transition(Moves::SHADOW, 150, Curve::Default)
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn textarea_look() -> Look {
    Look::new()
        .min_h_12()
        .flex_1()
        .bg(transparent_black())
        .px_1p5()
        .py_1()
        .text_base()
        .line_height(relative(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .md(|look| look.text_size(px(13.0)))
}

fn status_word_of(phase: Phase) -> Option<&'static str> {
    if phase == Phase::Thinking {
        return Some("Thinking");
    }
    if phase == Phase::Reading {
        return Some("Reading your apps");
    }
    None
}

fn tool_status_of(index: usize, tools_shown: usize) -> CallStatus {
    if index < tools_shown {
        return CallStatus::Done;
    }
    CallStatus::Running
}

fn shown_tool_count_of(phase: Phase, tools_shown: usize, tool_count: usize) -> usize {
    if phase != Phase::Reading {
        return tool_count;
    }
    let with_running = tools_shown + 1;
    with_running.min(tool_count)
}

pub fn empty_thread() -> impl IntoElement {
    let place = Look::new()
        .text_color(theme().muted_foreground)
        .m_auto()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .p_6()
        .text_center()
        .text_size(px(13.0));
    let tile = Look::new()
        .keycap_3d()
        .flex()
        .size_9()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg);
    div()
        .look(place)
        .child(div().look(tile).child(MessageCircleIcon::new()))
        .child(
            div()
                .look(Look::new().max_w_56())
                .child("Ask about your calendar, your mail or your notes"),
        )
}

pub fn person_message(text: &str) -> impl IntoElement + use<> {
    let bubble = Look::new()
        .bg(theme().foreground.opacity(0.06))
        .max_w(relative(0.85))
        .rounded(theme().radius_2xl)
        .rounded_br(theme().radius_md)
        .px_3p5()
        .py_2()
        .text_sm()
        .line_height(relative(1.625));
    div()
        .look(Look::new().flex().items_end().justify_end().gap_2())
        .child(div().look(bubble).child(text.to_string()))
        .child(
            Avatar::new()
                .look(Look::new().size_7().flex_shrink_0())
                .seed(PERSON_NAME)
                .role(Role::Image)
                .aria_label(PERSON_NAME),
        )
}

fn status_line(word: &'static str) -> impl IntoElement {
    let line = Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_6()
        .items_center()
        .gap_2()
        .text_size(px(13.0));
    let dot = Look::new()
        .bg(theme().primary)
        .size_1p5()
        .animate(Animation::Pulse)
        .rounded_full();
    div()
        .look(line)
        .child(div().look(dot).data("aria-hidden", true))
        .child(Swap::new().swap_key(word).content(move || word))
}

fn tool_row(tool: &ToolLine, status: CallStatus, is_still: bool) -> impl IntoElement + use<> {
    let row = Look::new()
        .bg(theme().foreground.opacity(0.04))
        .flex()
        .h_9()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .pl_1()
        .pr_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::OPACITY | Moves::MOVE, 300, Curve::OutStrong)
        .starting(|look| {
            let look = look.opacity(0.0);
            if is_still {
                return look;
            }
            look.translate_y(px(4.0))
        });
    div()
        .id(tool.label)
        .look(row)
        .child(BrandTile::new().brand(tool.brand).size(BrandTileSize::Lg))
        .child(
            div()
                .look(Look::new().min_w_0().flex_1().truncate())
                .child(tool.label),
        )
        .child(CallStatusMark::new().status(status))
}

fn tool_list(
    tools: &[ToolLine],
    tools_shown: usize,
    phase: Phase,
    is_still: bool,
) -> impl IntoElement + use<> {
    let count = shown_tool_count_of(phase, tools_shown, tools.len());
    let rows = tools[..count].iter().enumerate();
    div()
        .look(Look::new().flex().flex_col().gap_1p5())
        .role(Role::List)
        .aria_label("Apps read")
        .children(rows.map(|(index, tool)| {
            let status = tool_status_of(index, tools_shown);
            tool_row(tool, status, is_still)
        }))
}

struct Answer {
    key: Key,
    text: &'static str,
    phase: Phase,
    is_active: bool,
}

component!(Answer);

impl RenderOnce for Answer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let words = words_of(self.text);
        let total = words.len();
        let is_streaming = self.phase == Phase::Streaming;
        let is_running = is_streaming && self.is_active;
        let count = use_revealed_count(window, cx, total, is_running, WORD_MS, 1);
        let shown = shown_count_of(is_streaming, count, total);
        div()
            .look(Look::new().text_sm().line_height(relative(1.625)))
            .child(
                StreamedWords::new()
                    .words(words)
                    .shown(shown)
                    .is_streaming(is_streaming),
            )
    }
}

fn has_answer_in(phase: Phase) -> bool {
    let is_streaming = phase == Phase::Streaming;
    let is_done = phase == Phase::Done;
    is_streaming || is_done
}

pub struct AssistantTurn {
    key: Key,
    exchange_id: ExchangeId,
    phase: Phase,
    tools_shown: usize,
    is_active: bool,
}

component!(AssistantTurn);

impl AssistantTurn {
    #[track_caller]
    pub fn new(exchange_id: ExchangeId, phase: Phase) -> Self {
        Self {
            key: Key::here(),
            exchange_id,
            phase,
            tools_shown: 0,
            is_active: false,
        }
    }

    pub fn tools_shown(mut self, tools_shown: usize) -> Self {
        self.tools_shown = tools_shown;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

impl RenderOnce for AssistantTurn {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let phase = self.phase;
        let exchange = exchange_of(self.exchange_id);
        let has_tools = !exchange.tools.is_empty();
        let has_answer = has_answer_in(phase);
        let is_still = prefers_reduced_motion(cx);
        let name = Look::new()
            .text_xs()
            .line_height(rems(1.0))
            .font_weight(FontWeight::MEDIUM);
        let words = div()
            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_2())
            .child(div().look(name).child(ASSISTANT_NAME))
            .children(status_word_of(phase).map(status_line))
            .when(has_tools, |parent| {
                let tools = tool_list(exchange.tools, self.tools_shown, phase, is_still);
                parent.child(tools)
            })
            .when(has_answer, |parent| {
                parent.child(Answer {
                    key: Key::here(),
                    text: exchange.answer,
                    phase,
                    is_active: self.is_active,
                })
            });
        div()
            .look(Look::new().flex().items_start().gap_2p5())
            .child(
                MeshTile::new()
                    .seed(ASSISTANT_NAME)
                    .size(MeshTileSize::Lg)
                    .look(Look::new().mt_0p5()),
            )
            .child(words)
    }
}

pub fn suggestions(
    phase: Phase,
    on_ask: impl Fn(ExchangeId) + Clone + 'static,
) -> impl IntoElement {
    let is_busy = is_answering(phase);
    let buttons = SUGGESTIONS.iter().map(move |suggestion| {
        let ask = on_ask.clone();
        let exchange_id = suggestion.exchange_id;
        Button::new()
            .key(suggestion.label)
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .disabled(is_busy)
            .focusable_when_disabled(true)
            .on_click(move |_| ask(exchange_id))
            .look(Look::new().h_7().text_xs())
            .child(suggestion.label)
    });
    div()
        .look(Look::new().flex().flex_wrap().gap_1p5())
        .role(Role::List)
        .aria_label("Questions to try")
        .children(buttons)
}

fn is_send_key(event: &KeyDownEvent) -> bool {
    let is_enter = html::key_of(event) == WebKey::Enter;
    let is_new_line = event.keystroke.modifiers.shift;
    let is_composing = html::is_composing(event);
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

pub struct Composer {
    key: Key,
    draft: String,
    can_send: bool,
    is_demonstrating: bool,
    is_send_pressed: bool,
    on_draft_change: Callback<String>,
    on_send: Callback<()>,
}

component!(Composer);

impl Composer {
    #[track_caller]
    pub fn new(
        draft: String,
        on_draft_change: impl Fn(String) + 'static,
        on_send: impl Fn(()) + 'static,
    ) -> Self {
        Self {
            key: Key::here(),
            draft,
            can_send: false,
            is_demonstrating: false,
            is_send_pressed: false,
            on_draft_change: Callback::new(on_draft_change),
            on_send: Callback::new(on_send),
        }
    }

    pub fn can_send(mut self, can_send: bool) -> Self {
        self.can_send = can_send;
        self
    }

    pub fn is_demonstrating(mut self, is_demonstrating: bool) -> Self {
        self.is_demonstrating = is_demonstrating;
        self
    }

    pub fn is_send_pressed(mut self, is_send_pressed: bool) -> Self {
        self.is_send_pressed = is_send_pressed;
        self
    }
}

impl RenderOnce for Composer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let can_send = self.can_send;
        let on_send = self.on_send;
        let on_draft_change = self.on_draft_change;
        let handle_keys = {
            let on_send = on_send.clone();
            move |event: KeyDownEvent| {
                if !is_send_key(&event) {
                    return;
                }
                prevent_default();
                if can_send {
                    on_send.call(());
                }
            }
        };
        div()
            .look(field_look())
            .child(
                html::textarea()
                    .look(textarea_look())
                    .value(self.draft)
                    .rows(2)
                    .readonly(self.is_demonstrating)
                    .aria_label("Message to Murmura")
                    .placeholder("Ask about your day")
                    .on_input(move |event| on_draft_change.call(event.value()))
                    .on_key_down(handle_keys),
            )
            .child(
                Button::new()
                    .size(ButtonSize::Icon)
                    .aria_label("Send the message")
                    .disabled(!can_send)
                    .on_click(move |_| on_send.call(()))
                    .look(pressed_solid_of(self.is_send_pressed))
                    .child(ArrowUpIcon::new()),
            )
    }
}
