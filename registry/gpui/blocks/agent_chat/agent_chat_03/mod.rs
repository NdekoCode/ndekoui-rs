pub mod cards;
pub mod data;
pub mod session;

use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ArrowUpIcon, FeatherIcon, LoaderIcon, PlayIcon};
use ndekoui_gpui::motion::{
    EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;

use self::cards::{CanvasCard, CardStatus};
use self::data::{CARD_ORDER, CHECK_LABELS, CardId, FieldId, LIVE_LINE, PROMPT, READY_LINE};
use self::session::{CanvasAction, CanvasState, CheckStatus, Fields, GO_LIVE_MS, session};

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

fn composer_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .flex()
        .items_end()
        .gap_2()
        .rounded(theme().radius_2xl)
        .p_2()
        .transition(Moves::SHADOW, 150, Curve::Default)
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .ring_color(theme().foreground.opacity(0.15))
        })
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

fn canvas_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .min_w_0()
        .flex_1()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_2xl + px(-12.0))
        .p_3()
}

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const CLOSING_FADE: Transition = Transition::tween(0.2, EASE_IN_OUT);

const CLOSING: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: CLOSING_FADE,
    delay: 0.0,
    exit_transition: CLOSING_FADE,
    exit_delay: 0.0,
};

#[derive(Clone, Copy, Debug, PartialEq)]
struct CheckItem {
    label: &'static str,
    status: CheckStatus,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct CardItem {
    card: CardId,
    status: CardStatus,
    is_locked: bool,
}

fn check_word_of(status: CheckStatus) -> &'static str {
    match status {
        CheckStatus::Upcoming => "Upcoming",
        CheckStatus::Running => "In progress",
        CheckStatus::Done => "Done",
    }
}

fn card_status_of(index: usize, cards_ready: usize, live: MorphState) -> CardStatus {
    let is_ready = index < cards_ready;
    if !is_ready {
        return CardStatus::Writing;
    }
    if live == MorphState::Done {
        return CardStatus::Live;
    }
    CardStatus::Draft
}

fn closing_line_of(cards_ready: usize, live: MorphState) -> Option<&'static str> {
    if live == MorphState::Done {
        return Some(LIVE_LINE);
    }
    if cards_ready == 3 {
        return Some(READY_LINE);
    }
    None
}

fn visible_checks_of(state: &CanvasState) -> Vec<CheckItem> {
    let pairs = CHECK_LABELS.into_iter().zip(state.checks);
    let items = pairs.map(|(label, status)| CheckItem { label, status });
    let visible = items.filter(|item| item.status != CheckStatus::Upcoming);
    visible.collect()
}

fn cards_of(state: &CanvasState) -> Vec<CardItem> {
    let is_locked = state.live != MorphState::Idle;
    let shown = CARD_ORDER.iter().take(state.cards_shown).enumerate();
    let cards = shown.map(|(index, card)| CardItem {
        card: *card,
        status: card_status_of(index, state.cards_ready, state.live),
        is_locked,
    });
    cards.collect()
}

fn key_of_check(item: &CheckItem) -> &'static str {
    item.label
}

fn key_of_card(item: &CardItem) -> CardId {
    item.card
}

fn key_of_line(line: &&'static str) -> &'static str {
    line
}

fn is_send_key(event: &KeyDownEvent) -> bool {
    let is_enter = html::key_of(&event) == WebKey::Enter;
    let is_new_line = event.keystroke.modifiers.shift;
    let is_composing = html::is_composing(&event);
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

struct CheckGlyph {
    key: Key,
    status: CheckStatus,
}

component!(CheckGlyph);

impl CheckGlyph {
    #[track_caller]
    pub fn new(status: CheckStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for CheckGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        if status == CheckStatus::Done {
            return DrawnCheck::new()
                .entrance(DrawnCheckEntrance::Draw)
                .into_any_element();
        }
        LoaderIcon::new()
            .look(
                Look::new()
                    .text_color(theme().primary_ink)
                    .size_4()
                    .animate(Animation::Spin),
            )
            .into_any_element()
    }
}

struct CheckRow {
    key: Key,
    item: CheckItem,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(CheckRow);

impl CheckRow {
    #[track_caller]
    pub fn new(item: CheckItem, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            item,
            presence,
            motion,
        }
    }
}

impl RenderOnce for CheckRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let word = check_word_of(item.status);

        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_8()
                            .items_center()
                            .gap_2p5()
                            .text_size(px(13.0)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .size(px(18.0))
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center(),
                            )
                            .child(Swap::new().swap_key(word).content({
                                let item = item.clone();
                                move || CheckGlyph::new(item.status)
                            }))
                            .child(div().look(Look::new().sr_only()).child(word)),
                    )
                    .child(item.label),
            )
            .carried(presence)
    }
}

struct CardRow {
    key: Key,
    item: CardItem,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_active: bool,
    fields: Fields,
    on_edit: EventHandler<(FieldId, String)>,
}

component!(CardRow);

impl CardRow {
    #[track_caller]
    pub fn new(
        item: CardItem,
        presence: PresenceRow,
        motion: PresenceMotion,
        fields: Fields,
    ) -> Self {
        Self {
            key: Key::here(),
            item,
            presence,
            motion,
            is_active: false,
            fields,
            on_edit: Callback::new(|_| {}),
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn((FieldId, String)) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }
}

impl RenderOnce for CardRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            presence,
            motion,
            is_active,
            fields,
            on_edit,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);

        div()
            .look(cn([
                Look::new().mx_neg_1().overflow_hidden().px_1(),
                presence.look(),
            ]))
            .child(
                div().look(Look::new().py_1p5()).child(
                    CanvasCard::new(item.card, item.status, fields)
                        .is_active(is_active)
                        .is_locked(item.is_locked)
                        .on_edit(move |event| on_edit.call(event)),
                ),
            )
            .carried(presence)
    }
}

struct ClosingLine {
    key: Key,
    line: &'static str,
    presence: PresenceRow,
}

component!(ClosingLine);

impl ClosingLine {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            line: "",
            presence,
        }
    }

    pub fn line(mut self, line: &'static str) -> Self {
        self.line = line;
        self
    }
}

impl RenderOnce for ClosingLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { line, presence, .. } = self;

        let presence = use_row_presence(window, cx, presence, CLOSING);

        div()
            .look(cn([
                Look::new().text_sm().line_height(relative(1.625)),
                presence.look(),
            ]))
            .child(line)
            .carried(presence)
    }
}

pub struct AgentChat03 {
    key: Key,
}

component!(AgentChat03);
ndekoui_gpui::default_new!(AgentChat03);

#[allow(dead_code)]
impl AgentChat03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentChat03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let timeouts = use_timeouts(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_field_mounted = use_signal(window, cx, || false);
        let state = session.state();
        let pressed = session.pressed();
        let is_autoplaying = session.is_autoplaying();
        let is_in_view = session.is_in_view();
        let row_motion = row_presence_of(should_reduce_motion());
        let has_asked = state.ask.is_some();
        let ask = state.ask.clone().unwrap_or_default();
        let checks = visible_checks_of(&state);
        let cards = cards_of(&state);
        let closing_line = closing_line_of(state.cards_ready, state.live);
        let closing_lines: Vec<&'static str> = closing_line.into_iter().collect();
        let check_list = use_presence_list(window, cx, &checks, key_of_check, PresenceMode::Sync);
        let card_list = use_presence_list(window, cx, &cards, key_of_card, PresenceMode::Sync);
        let closing_list = use_presence_list(
            window,
            cx,
            &closing_lines,
            key_of_line,
            PresenceMode::PopLayout,
        );
        let check_rows = check_list.rows();
        let card_rows = card_list.rows();
        let closing_rows = closing_list.rows();
        let has_cards = state.cards_shown > 0;
        let is_drafted = state.cards_ready == 3;
        let announcement = closing_line.unwrap_or_default();
        let message = spoken_unless(is_autoplaying, announcement);
        let can_replay = session.is_finished() && !is_autoplaying;
        let is_send_pressed = pressed == Some("send");
        let send_look = pressed_solid_of(is_send_pressed);
        let is_run_pressed = pressed == Some("run");
        let run_look = pressed_solid_of(is_run_pressed);
        let shown_draft = is_field_mounted().then_some(state.draft.clone());
        let handle_keys = {
            let session = session.clone();
            move |event: KeyDownEvent| {
                if !is_send_key(&event) {
                    return;
                }
                prevent_default();
                session.act(CanvasAction::Sent);
            }
        };
        let run_rule = {
            let session = session.clone();
            move |_: ClickEvent| {
                session.act(CanvasAction::Run);
                let go_live = {
                    let session = session.clone();
                    move || session.act(CanvasAction::Live)
                };
                timeouts.schedule(go_live, u64::from(GO_LIVE_MS));
            }
        };
        let edit = {
            let session = session.clone();
            move |(id, text): (FieldId, String)| session.act(CanvasAction::Edited(id, text))
        };
        let fill_prompt = {
            let session = session.clone();
            move |_: ClickEvent| {
                let text = PROMPT.to_string();
                session.act(CanvasAction::Typed(text));
            }
        };

        ClockGate::new()
            .is_active(is_in_view)
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().background)
                            .text_color(theme().foreground)
                            .container()
                            .min_h(vh(100.0))
                            .w_full()
                            .p_3()
                            .at_container(px(768.0), |look| look.p_6()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(64.0))
                                    .flex_col()
                                    .rounded(theme().radius_2xl)
                                    .shadow_css(
                                        &[
                                            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                                .blur_radius(px(2.0)),
                                        ],
                                    )
                                    .dark(|look| look.bg(theme().foreground.opacity(0.02))),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().h_12().items_center().gap_2p5().px_3(),
                                    )
                                    .child(
                                        div()
                                            .look(assistant_tile_look())
                                            .data("aria-hidden", true)
                                            .child(FeatherIcon::new().look(Look::new().size_4())),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Assistant"),
                                    )
                                    .child(
                                        Badge::new()
                                            .variant(BadgeVariant::Secondary)
                                            .child("Support automations"),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().ml_auto())
                                            .child(
                                                ReplayButton::new()
                                                    .is_shown(can_replay)
                                                    .on_replay({
                                                        let session = session.clone();
                                                        move |_| session.restart()
                                                    }),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_3()
                                            .p_3()
                                            .pt_0()
                                            .at_container(
                                                px(768.0),
                                                |look| look.min_h(rems(34.0)).flex_row(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_w_0()
                                                    .flex_col()
                                                    .gap_3()
                                                    .at_container(px(768.0), |look| look.w_80().flex_shrink_0()),
                                            )
                                            .role(Role::Region)
                                            .aria_label("Conversation")
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .min_h_40()
                                                            .flex_1()
                                                            .flex_col()
                                                            .gap_3()
                                                            .px_1()
                                                            .py_2(),
                                                    )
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
                                                                                .max_w_80()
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
                                                                                    "Say what should happen. The rule, the issue and the post are drafted on the canvas.",
                                                                                ),
                                                                        )
                                                                        .child(
                                                                            Button::new()
                                                                                .look(
                                                                                    Look::new()
                                                                                        .h_auto()
                                                                                        .max_w_full()
                                                                                        .rounded(theme().radius_xl)
                                                                                        .px_3()
                                                                                        .py_2()
                                                                                        .text_left()
                                                                                        .whitespace_normal(),
                                                                                )
                                                                                .r#type("button")
                                                                                .variant(ButtonVariant::Outline)
                                                                                .on_click(fill_prompt)
                                                                                .child(PROMPT),
                                                                        ),
                                                                )
                                                        },
                                                    )
                                                    .when(
                                                        has_asked,
                                                        |parent| {
                                                            parent
                                                                .child(
                                                                    div()
                                                                        .look(
                                                                            Look::new()
                                                                                .bg(theme().foreground.opacity(0.06))
                                                                                .max_w(relative(0.9))
                                                                                .self_end()
                                                                                .rounded(theme().radius_2xl)
                                                                                .rounded_br(theme().radius_md)
                                                                                .px_3p5()
                                                                                .py_2()
                                                                                .text_sm()
                                                                                .line_height(relative(1.625)),
                                                                        )
                                                                        .child(ask),
                                                                )
                                                        },
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().flex().flex_col())
                                                            .role(Role::List)
                                                            .aria_label("What the assistant did")
                                                            .children(
                                                                check_rows
                                                                    .into_iter()
                                                                    .map(|row| {
                                                                        CheckRow::new(row.item, row.presence, row_motion)
                                                                            .key(row.key)
                                                                    }),
                                                            ),
                                                    )
                                                    .children(
                                                        closing_rows
                                                            .into_iter()
                                                            .map(|row| {
                                                                ClosingLine::new(row.presence).key(row.key).line(row.item)
                                                            }),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(composer_look())
                                                    .child(
                                                        html::textarea()
                                                            .look(textarea_look())
                                                            .when_some(shown_draft, |parent, text| parent.value(text))
                                                            .rows(2)
                                                            .aria_label("Message to the assistant")
                                                            .placeholder("Say what should happen")
                                                            .on_input({
                                                                let session = session.clone();
                                                                move |event| session.act(CanvasAction::Typed(event.value()))
                                                            })
                                                            .on_key_down(handle_keys)
                                                            .on_mounted(move |_| is_field_mounted.set(true)),
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .look(send_look)
                                                            .r#type("button")
                                                            .size(ButtonSize::Icon)
                                                            .aria_label("Send the message")
                                                            .disabled(has_asked)
                                                            .on_click({
                                                                let session = session.clone();
                                                                move |_| session.act(CanvasAction::Sent)
                                                            })
                                                            .child(ArrowUpIcon::new()),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(canvas_look())
                                            .role(Role::Region)
                                            .aria_label("Canvas")
                                            .when(
                                                !has_cards,
                                                |parent| {
                                                    parent
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(theme().muted_foreground)
                                                                        .m_auto()
                                                                        .max_w_80()
                                                                        .py_10()
                                                                        .text_center()
                                                                        .text_size(px(13.0)),
                                                                )
                                                                .child(
                                                                    "The canvas is empty. What the assistant drafts is written here, card by card.",
                                                                ),
                                                        )
                                                },
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col())
                                                    .role(Role::List)
                                                    .children(
                                                        card_rows
                                                            .into_iter()
                                                            .map(|row| {
                                                                CardRow::new(
                                                                        row.item,
                                                                        row.presence,
                                                                        row_motion,
                                                                        state.fields.clone(),
                                                                    )
                                                                    .key(format!("{:?}", row.key))
                                                                    .is_active(is_in_view)
                                                                    .on_edit(edit)
                                                            }),
                                                    ),
                                            )
                                            .when(
                                                is_drafted,
                                                |parent| {
                                                    parent
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .mt_auto()
                                                                        .flex()
                                                                        .items_center()
                                                                        .justify_between()
                                                                        .gap_3()
                                                                        .transition(Moves::OPACITY, 300, Curve::Default)
                                                                        .starting(|look| look.opacity(0.0)),
                                                                )
                                                                .child(
                                                                    div()
                                                                        .look(
                                                                            Look::new()
                                                                                .text_color(theme().muted_foreground)
                                                                                .text_xs()
                                                                                .line_height(rems(1.0)),
                                                                        )
                                                                        .child("Editable until the rule is live"),
                                                                )
                                                                .child(
                                                                    MorphButton::new()
                                                                        .look(run_look)
                                                                        .r#type("button")
                                                                        .state(state.live)
                                                                        .labels(MorphLabels::new("Run it", "Going live", "Live"))
                                                                        .idle_icon(move || PlayIcon::new().into_any_element())
                                                                        .on_click(run_rule),
                                                                ),
                                                        )
                                                },
                                            ),
                                    ),
                            ),
                    )
                    .child(LiveRegion::new().message(message.to_string()))
                    .child(session.probe()),
            )
    }
}
