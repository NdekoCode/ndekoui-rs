pub mod composer;
pub mod data;
pub mod run_panel;
pub mod session;

use gpui::Role;
use ndekoui_gpui::icons::{FeatherIcon, ListChecksIcon, XIcon};
use ndekoui_gpui::motion::{PresenceMotion, use_presence};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::hooks::use_session::use_session;
use crate::components::lib::agent_run::{RunSnapshot, pending_approvals_of};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::words::words_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::streamed_text::{StreamedWords, shown_count_of, use_revealed_count};

use self::composer::Composer;
use self::data::{
    ANSWER, CONVERSATION_TITLE, DENIED_LINE, FOLLOW_UP_REPLY, PERSON_NAME, PROMPT, SENT_LINE,
    SOURCES, Source,
};
use self::run_panel::{RunPanel, done_steps_of};
use self::session::{ChatAction, Phase, is_over, session};

const WORD_MS: u32 = 48;

fn assistant_tile_look() -> Look {
    Look::new()
        .gem_plate(theme().primary)
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
}

fn source_tile_look() -> Look {
    Look::new()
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
        .starting(|look| look.scale(0.9).opacity(0.0))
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

fn run_aside_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .hidden()
        .w_80()
        .flex_shrink_0()
        .overflow_y_scroll()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .at_container(px(768.0), |look| look.flex())
}

fn suggestion_look() -> Look {
    Look::new()
        .h_auto()
        .max_w_full()
        .rounded(theme().radius_xl)
        .px_3()
        .py_2()
        .text_left()
        .whitespace_normal()
}

fn status_word_of(phase: Phase) -> Option<&'static str> {
    match phase {
        Phase::Thinking => Some("Thinking"),
        Phase::Reading => Some("Reading your sources"),
        Phase::Sending => Some("Sending the email"),
        _ => None,
    }
}

fn closing_line_of(phase: Phase) -> Option<&'static str> {
    match phase {
        Phase::Done => Some(SENT_LINE),
        Phase::Stopped => Some(DENIED_LINE),
        _ => None,
    }
}

fn announcement_of(phase: Phase) -> &'static str {
    if phase == Phase::Waiting {
        return "The assistant asks to send an email. Allow or deny it.";
    }
    closing_line_of(phase).unwrap_or_default()
}

fn approval_title_of(run: &RunSnapshot) -> Option<String> {
    let pending = pending_approvals_of(run);
    let first = pending.first()?;
    Some(first.title.clone())
}

fn can_send_in(has_asked: bool, phase: Phase) -> bool {
    let is_finished = is_over(phase);
    let is_running = has_asked && !is_finished;
    !is_running
}

fn shown_sources_of(shown: usize) -> Vec<&'static Source> {
    let sources = SOURCES.iter().take(shown);
    sources.collect()
}

fn numbered(texts: &[String]) -> Vec<(usize, String)> {
    let pairs = texts.iter().cloned().enumerate();
    pairs.collect()
}

fn assistant_tile() -> AnyElement {
    div()
        .look(assistant_tile_look())
        .data("aria-hidden", true)
        .child(FeatherIcon::new().look(Look::new().size_4()))
        .into_any_element()
}

struct StreamedAnswer {
    key: Key,
    phase: Phase,
    is_active: bool,
}

component!(StreamedAnswer);

impl StreamedAnswer {
    #[track_caller]
    pub fn new(phase: Phase) -> Self {
        Self {
            key: Key::here(),
            phase,
            is_active: false,
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

impl RenderOnce for StreamedAnswer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            phase, is_active, ..
        } = self;

        let words = words_of(ANSWER);
        let total = words.len();
        let is_streaming = phase == Phase::Streaming;
        let is_running = is_streaming && is_active;
        let count = use_revealed_count(window, cx, total, is_running, WORD_MS, 1);
        let shown = shown_count_of(is_streaming, count, total);

        div()
            .look(Look::new().text_sm().line_height(relative(1.625)))
            .child(
                StreamedWords::new()
                    .words(words)
                    .shown(shown)
                    .keeps_place(false),
            )
    }
}

struct StatusLine {
    key: Key,
    word: String,
}

component!(StatusLine);

impl StatusLine {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            word: String::new(),
        }
    }

    pub fn word(mut self, word: impl Into<String>) -> Self {
        self.word = word.into();
        self
    }
}

impl RenderOnce for StatusLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { word, .. } = self;

        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .h_7()
                    .items_center()
                    .gap_2()
                    .text_size(px(13.0)),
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
            .child(
                Swap::new()
                    .swap_key(word.clone())
                    .content(move || word.clone()),
            )
    }
}

struct SourceTiles {
    key: Key,
    shown: usize,
}

component!(SourceTiles);

impl SourceTiles {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            shown: 0,
        }
    }

    pub fn shown(mut self, shown: usize) -> Self {
        self.shown = shown;
        self
    }
}

impl RenderOnce for SourceTiles {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shown, .. } = self;

        let sources = shown_sources_of(shown);

        div()
            .look(Look::new().flex().flex_wrap().gap_1p5())
            .role(Role::List)
            .aria_label("Sources read")
            .children(sources.into_iter().map(|source| {
                div()
                    .id(source.id)
                    .look(source_tile_look())
                    .child(BrandTile::new().brand(source.brand).size(BrandTileSize::Lg))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().line_height(relative(1.25)))
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(source.title),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(source.product),
                            ),
                    )
            }))
    }
}

struct PersonMessage {
    key: Key,
    text: String,
}

component!(PersonMessage);

impl PersonMessage {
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

impl RenderOnce for PersonMessage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { text, .. } = self;

        div()
            .look(Look::new().flex().items_end().justify_end().gap_2())
            .child(div().look(person_bubble_look()).child(text))
            .child(
                Avatar::new()
                    .look(
                        Look::new()
                            .hidden()
                            .size_7()
                            .at_container(px(448.0), |look| look.flex()),
                    )
                    .seed(PERSON_NAME)
                    .role(Role::Image)
                    .aria_label(PERSON_NAME),
            )
    }
}

struct AssistantTurn {
    key: Key,
    phase: Phase,
    sources_shown: usize,
    is_active: bool,
    motion: PresenceMotion,
}

component!(AssistantTurn);

impl AssistantTurn {
    #[track_caller]
    pub fn new(phase: Phase, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            phase,
            sources_shown: 0,
            is_active: false,
            motion,
        }
    }

    pub fn sources_shown(mut self, sources_shown: usize) -> Self {
        self.sources_shown = sources_shown;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

impl RenderOnce for AssistantTurn {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            phase,
            sources_shown,
            is_active,
            motion,
            ..
        } = self;

        let status_word = status_word_of(phase);
        let closing_line = closing_line_of(phase);
        let status_presence = use_presence(window, cx, status_word.is_some(), motion);
        let closing_presence = use_presence(window, cx, closing_line.is_some(), motion);
        let kept_word = use_hook(window, cx, || CopyValue::new(String::new()));
        if let Some(word) = status_word {
            kept_word.set(word.to_string());
        }
        let kept_line = use_hook(window, cx, || CopyValue::new(String::new()));
        if let Some(line) = closing_line {
            kept_line.set(line.to_string());
        }
        let word = kept_word.cloned();
        let line = kept_line.cloned();
        let shows_answer = phase >= Phase::Streaming;

        div()
            .look(Look::new().flex().items_start().gap_2p5())
            .child(assistant_tile())
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_3())
                    .when(status_presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([Look::new().overflow_hidden(), status_presence.look()]))
                                .child(StatusLine::new().word(word))
                                .carried(status_presence),
                        )
                    })
                    .child(SourceTiles::new().shown(sources_shown))
                    .when(shows_answer, |parent| {
                        parent.child(StreamedAnswer::new(phase).is_active(is_active))
                    })
                    .when(closing_presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new()
                                        .overflow_hidden()
                                        .text_sm()
                                        .line_height(relative(1.625)),
                                    closing_presence.look(),
                                ]))
                                .child(line)
                                .carried(closing_presence),
                        )
                    }),
            )
    }
}

pub struct AgentChat01 {
    key: Key,
}

component!(AgentChat01);
ndekoui_gpui::default_new!(AgentChat01);

#[allow(dead_code)]
impl AgentChat01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentChat01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let follow = use_follow_bottom(window, cx, FollowBottomOptions::default());
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_sheet_open = use_signal(window, cx, || false);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let is_in_view = session.is_in_view();
        let pressed = session.pressed();
        let row_motion = row_presence_of(should_reduce_motion());
        let phase = state.phase;
        let sources_shown = state.sources_shown;
        let approval = approval_title_of(&state.run);
        let has_asked = state.question.is_some();
        let can_send = can_send_in(has_asked, phase);
        let done_steps = done_steps_of(&state.run);
        let total_steps = state.run.plan.len();
        let follow_count = state.follow_ups.len();
        let follow_ups = numbered(&state.follow_ups);
        let question = state.question.clone().unwrap_or_default();
        let can_replay = session.is_finished() && !is_autoplaying;
        let announcement = announcement_of(phase);
        let message = spoken_unless(is_autoplaying, announcement);
        let sheet_expanded = is_sheet_open().to_string();
        use_reactive_effect(window, cx, (phase, sources_shown, follow_count), {
            let follow = follow.clone();
            move |_| {
                follow.follow();
            }
        });

        ClockGate::new()
            .is_active(is_in_view)
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().background)
                            .text_color(theme().foreground)
                            .container()
                            .relative()
                            .h(vh(100.0))
                            .min_h(rems(36.0))
                            .w_full()
                            .overflow_hidden(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .h_full()
                                    .max_w(rems(72.0))
                                    .gap_3()
                                    .p_3()
                                    .at_container(px(768.0), |look| look.p_4()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().min_w_0().flex_1().flex_col().gap_3(),
                                    )
                                    .role(Role::Region)
                                    .aria_label("Conversation")
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .h_9()
                                                    .flex_shrink_0()
                                                    .items_center()
                                                    .gap_2p5(),
                                            )
                                            .child(assistant_tile())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .min_w_0()
                                                            .flex_1()
                                                            .flex_col()
                                                            .line_height(relative(1.25)),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .truncate()
                                                                    .text_sm()
                                                                    .line_height(rems(1.25))
                                                                    .font_weight(FontWeight::MEDIUM),
                                                            )
                                                            .child(CONVERSATION_TITLE),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child("Assistant"),
                                                    ),
                                            )
                                            .child(
                                                ReplayButton::new()
                                                    .is_shown(can_replay)
                                                    .on_replay({
                                                        let session = session.clone();
                                                        move |_| session.restart()
                                                    }),
                                            )
                                            .child(
                                                Button::new()
                                                    .look(
                                                        Look::new().at_container(px(768.0), |look| look.hidden()),
                                                    )
                                                    .r#type("button")
                                                    .variant(ButtonVariant::Outline)
                                                    .size(ButtonSize::Sm)
                                                    .aria_expanded(sheet_expanded == "true")
                                                    .on_click({
                                                        let is_sheet_open = is_sheet_open.clone();
                                                        move |_| is_sheet_open.set(true)
                                                    })
                                                    .child(ListChecksIcon::new())
                                                    .child("Run")
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new().text_color(theme().muted_foreground).tabular(),
                                                            )
                                                            .child(format!("{done_steps}/{total_steps}")),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_h_0()
                                                    .flex_1()
                                                    .flex_col()
                                                    .gap_4()
                                                    .overflow_y_scroll()
                                                    .py_2(),
                                            )
                                            .track_scroll(&follow.handle())
                                            .when(
                                                !has_asked,
                                                |parent| {
                                                    parent
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .m_auto()
                                                                        .flex()
                                                                        .max_w_96()
                                                                        .flex_col()
                                                                        .items_center()
                                                                        .gap_3()
                                                                        .text_center(),
                                                                )
                                                                .child(
                                                                    div()
                                                                        .look(
                                                                            Look::new()
                                                                                .text_color(theme().muted_foreground)
                                                                                .text_size(px(13.0)),
                                                                        )
                                                                        .child(
                                                                            "Ask about your accounts. The assistant reads your tools and asks before it sends anything.",
                                                                        ),
                                                                )
                                                                .child(
                                                                    Button::new()
                                                                        .look(suggestion_look())
                                                                        .r#type("button")
                                                                        .variant(ButtonVariant::Outline)
                                                                        .on_click({
                                                                            let session = session.clone();
                                                                            move |_| {
                                                                                let text = PROMPT.to_string();
                                                                                session.act(ChatAction::Typed(text));
                                                                            }
                                                                        })
                                                                        .child(PROMPT),
                                                                ),
                                                        )
                                                },
                                            )
                                            .when(
                                                has_asked,
                                                |parent| {
                                                    parent
                                                        .child(PersonMessage::new().text(question))
                                                        .child(
                                                            AssistantTurn::new(phase, row_motion)
                                                                .sources_shown(sources_shown)
                                                                .is_active(is_in_view),
                                                        )
                                                },
                                            )
                                            .children(
                                                follow_ups
                                                    .into_iter()
                                                    .map(|(index, text)| {
                                                        div()
                                                            .id(index)
                                                            .look(Look::new().flex().flex_col().gap_4())
                                                            .child(PersonMessage::new().text(text))
                                                            .child(
                                                                div()
                                                                    .look(Look::new().flex().items_start().gap_2p5())
                                                                    .child(assistant_tile())
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new().pt_1().text_sm().line_height(relative(1.625)),
                                                                            )
                                                                            .child(FOLLOW_UP_REPLY),
                                                                    ),
                                                            )
                                                    }),
                                            )
                                            .child(follow.probe()),
                                    )
                                    .child(
                                        Composer::new()
                                            .when_some(
                                                approval,
                                                |parent, approval| parent.approval(approval),
                                            )
                                            .draft(state.draft.clone())
                                            .can_send(can_send)
                                            .when_some(
                                                pressed,
                                                |parent, pressed| parent.pressed(pressed),
                                            )
                                            .on_draft_change({
                                                let session = session.clone();
                                                move |text: String| session.act(ChatAction::Typed(text))
                                            })
                                            .on_send({
                                                let session = session.clone();
                                                move |_| session.act(ChatAction::Sent)
                                            })
                                            .on_decide({
                                                let session = session.clone();
                                                move |decision| session.act(ChatAction::Decided(decision))
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .look(run_aside_look())
                                    .role(Role::Complementary)
                                    .aria_label("Run")
                                    .child(
                                        RunPanel::new(state.run.clone()).look(Look::new().w_full()),
                                    ),
                            )
                            .child(
                                InlineSheet::new()
                                    .look(
                                        Look::new()
                                            .z(10)
                                            .at_container(px(768.0), |look| look.hidden()),
                                    )
                                    .label("Run")
                                    .close_label("Close the run")
                                    .side(InlineSheetSide::Bottom)
                                    .closer(InlineSheetCloser::None)
                                    .is_modal(false)
                                    .is_open(is_sheet_open())
                                    .on_close({
                                        let is_sheet_open = is_sheet_open.clone();
                                        move |_| is_sheet_open.set(false)
                                    })
                                    .panel_look(
                                        Look::new().max_h_4_5().gap_3().overflow_y_scroll().p_4(),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().items_center().justify_between())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child("Run"),
                                            )
                                            .child(
                                                Button::new()
                                                    .look(Look::new().text_color(theme().muted_foreground))
                                                    .r#type("button")
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::IconSm)
                                                    .aria_label("Close the run")
                                                    .on_click(move |_| is_sheet_open.set(false))
                                                    .child(XIcon::new()),
                                            ),
                                    )
                                    .child(RunPanel::new(state.run.clone())),
                            ),
                    )
                    .child(LiveRegion::new().message(message.to_string()))
                    .child(session.probe()),
            )
    }
}
