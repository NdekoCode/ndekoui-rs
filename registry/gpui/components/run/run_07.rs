use std::f64::consts::PI;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{ArrowUpIcon, CheckIcon, RotateCcwIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::progress::number_text;
use ndekoui_gpui::{html, paint};

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of, spoken_unless};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::parts::collapse::Collapse;
use super::parts::context::{
    Compaction, ContextBudget, ContextPart, LEVEL_LABELS, TURN_COUNT, compaction_line_of,
    free_tokens_of, level_of, reserve_style, share_of, used_tokens_of,
};
use super::parts::token_count::TokenCount;
use super::parts::use_context_demo::{
    CompactStatus, ContextAction, ContextSessionConfig, ContextState, ContextStep, compact_steps,
    context_state_at, reduce_context, send_step, use_context_session,
};

const RING_SIZE: f64 = 28.0;

const RING_STROKE: f64 = 3.0;

const RING_RADIUS: f64 = (RING_SIZE - RING_STROKE) / 2.0;

const RING_CENTER: f64 = RING_SIZE / 2.0;

const CIRCUMFERENCE: f64 = 2.0 * PI * RING_RADIUS;

const WARNING_FROM: f64 = 0.85;

fn ring_trigger_look() -> Look {
    Look::new()
        .flex()
        .size_8()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::COLORS | Moves::MOVE, 200, Curve::Default)
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(2.0), theme().background)
        })
}

fn ring_track_look() -> Look {
    Look::new().transition(Moves::COLORS, 300, Curve::Default)
}

fn ring_fill_look() -> Look {
    Look::new().transition(Moves::SIZE | Moves::COLORS, 500, Curve::OutStrong)
}

const MESSAGES: [&str; 12] = [
    "Start the quarterly review for Brightmoor Supply",
    "Use the Q3 invoices I attached",
    "Check their pricing page as well",
    "Which lines are above the list price?",
    "Add the contract terms on bulk orders",
    "How much did we overpay in total?",
    "Split that by month",
    "Draft an email asking for a credit",
    "Make it shorter and less formal",
    "Attach the comparison as a CSV",
    "Add a line about the October order",
    "Send it to accounts once I approve",
];

const OPENING_TURNS: usize = 6;

const SEND_EVERY_MS: f64 = 1100.0;

const LOOP_AFTER_MS: f64 = 2600.0;

#[derive(Clone)]
struct RingTone {
    trigger: fn() -> Look,
    track: fn() -> Look,
    fill: fn() -> Look,
}

const CALM_TONE: RingTone = RingTone {
    trigger: || Look::new().hover(|look| look.bg(theme().foreground.opacity(0.05))),
    track: || Look::new().stroke(theme().foreground.opacity(0.1)),
    fill: || Look::new().stroke(theme().chart_1),
};

const WARNING_TONE: RingTone = RingTone {
    trigger: || {
        Look::new()
            .bg(theme().warning.opacity(0.1))
            .hover(|look| look.bg(theme().warning.opacity(0.15)))
    },
    track: || Look::new().stroke(theme().warning.opacity(0.25)),
    fill: || Look::new().stroke(theme().warning),
};

fn compact_labels() -> MorphLabels {
    MorphLabels::new("Compact older turns", "Compacting", "Compacted")
}

fn percent_label_of(share: f64) -> String {
    let percent = (share * 100.0).round();
    let percent_text = number_text(percent);
    format!("{percent_text}%")
}

fn dash_offset_of(share: f64) -> f64 {
    let bounded = share.clamp(0.0, 1.0);
    let remaining = 1.0 - bounded;
    CIRCUMFERENCE * remaining
}

fn ring_tone_of(is_warning: bool) -> RingTone {
    if is_warning {
        return WARNING_TONE;
    }
    CALM_TONE
}

fn morph_state_of(status: CompactStatus) -> MorphState {
    if status == CompactStatus::Compacting {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn trace_of(compaction: Option<Compaction>, is_compact_shown: bool) -> Option<Compaction> {
    if is_compact_shown {
        return None;
    }
    compaction
}

fn is_compact_shown_of(can_compact: bool, status: CompactStatus) -> bool {
    let is_compacting = status == CompactStatus::Compacting;
    can_compact || is_compacting
}

fn used_share_of(budget: &ContextBudget) -> f64 {
    let used = used_tokens_of(budget);
    share_of(used, budget)
}

fn filled_parts_of(budget: &ContextBudget) -> Vec<ContextPart> {
    let filled = budget.parts.iter().filter(|part| part.tokens > 0.0);
    filled.cloned().collect()
}

fn send_steps() -> Vec<ContextStep> {
    let counts = (OPENING_TURNS + 1)..=TURN_COUNT;
    let steps = counts.map(|count| send_step(SEND_EVERY_MS, count));
    steps.collect()
}

fn ring_step(after: f64, is_open: bool) -> ContextStep {
    let step = SessionStep::new(after, ContextAction::Breakdown(is_open));
    step.by(StepBy::Demo).press("ring")
}

fn session_config() -> ContextSessionConfig {
    let mut script = send_steps();
    script.push(ring_step(900.0, true));
    script.extend(compact_steps());
    script.push(ring_step(2400.0, false));
    let resting = ContextState {
        is_breakdown_open: true,
        ..context_state_at(TURN_COUNT)
    };
    let initial = context_state_at(OPENING_TURNS);
    SessionConfig::new(reduce_context, initial, resting, script, LOOP_AFTER_MS)
}

fn next_message_of(sent_count: usize) -> Option<&'static str> {
    MESSAGES.get(sent_count).copied()
}

fn ring_announcement_of(budget: &ContextBudget, sent_count: usize) -> String {
    if sent_count == OPENING_TURNS {
        return String::new();
    }
    let share = used_share_of(budget);
    let percent = percent_label_of(share);
    let level = level_of(budget);
    let word = level.word();
    format!("Message sent. Context {percent} used, {word}")
}

fn swap_key_of(next_message: Option<&'static str>) -> String {
    let key = next_message.unwrap_or("done");
    key.to_string()
}

struct RingGlyph {
    key: Key,
    share: f64,
    is_warning: bool,
}

component!(RingGlyph);

impl RingGlyph {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            share: 0.0,
            is_warning: false,
        }
    }

    pub fn share(mut self, share: f64) -> Self {
        self.share = share;
        self
    }

    pub fn is_warning(mut self, is_warning: bool) -> Self {
        self.is_warning = is_warning;
        self
    }
}

impl RenderOnce for RingGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            share, is_warning, ..
        } = self;

        let tone = ring_tone_of(is_warning);
        let track_look = cn([ring_track_look(), (tone.track)()]);
        let fill_look = cn([ring_fill_look(), (tone.fill)()]);
        let dash_offset = number_text(dash_offset_of(share));
        let circumference = number_text(CIRCUMFERENCE);
        let radius = number_text(RING_RADIUS);
        paint::vector(RING_SIZE as f32, RING_SIZE as f32)
            .look(cn([
                Look::new().h(px(RING_SIZE as f32)),
                Look::new().w(px(RING_SIZE as f32)),
                Look::new().rotate(-90.0),
            ]))
            .data("aria-hidden", true)
            .shape(
                paint::circle(
                    RING_CENTER as f32,
                    RING_CENTER as f32,
                    paint::number(&radius),
                )
                .look(track_look)
                .attribute("fill", "none")
                .attribute("stroke-width", RING_STROKE),
            )
            .shape(
                paint::circle(
                    RING_CENTER as f32,
                    RING_CENTER as f32,
                    paint::number(&radius),
                )
                .look(fill_look)
                .attribute("fill", "none")
                .attribute("stroke-width", RING_STROKE)
                .attribute("stroke-linecap", "round")
                .attribute("stroke-dasharray", circumference)
                .attribute("stroke-dashoffset", dash_offset),
            )
    }
}

struct BreakdownRows {
    key: Key,
    budget: ContextBudget,
}

component!(BreakdownRows);

impl BreakdownRows {
    #[track_caller]
    pub fn new(budget: ContextBudget) -> Self {
        Self {
            key: Key::here(),
            budget,
        }
    }
}

impl RenderOnce for BreakdownRows {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { budget, .. } = self;

        let free = free_tokens_of(&budget);
        let parts = filled_parts_of(&budget);
        let reserve_dot = reserve_style();
        div()
            .look(Look::new().flex().flex_col())
            .role(Role::List)
            .aria_label("What fills the context")
            .children(parts.into_iter().map(|part| {
                div()
                    .id(part.id.key())
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .items_center()
                            .gap_2p5()
                            .text_size(px(13.0)),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().size_2().flex_shrink_0().rounded_full(),
                                Look::new().bg(css_color(part.id.fill())),
                            ]))
                            .data("aria-hidden", true),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(part.label),
                    )
                    .child(
                        TokenCount::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .tokens(part.tokens),
                    )
            }))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .items_center()
                            .gap_2p5()
                            .text_size(px(13.0)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.08))
                                    .size_2()
                                    .flex_shrink_0()
                                    .rounded_full(),
                            )
                            .data("aria-hidden", true),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child("Free"),
                    )
                    .child(
                        TokenCount::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .tokens(free),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .items_center()
                            .gap_2p5()
                            .text_size(px(13.0)),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().size_2().flex_shrink_0().rounded_full(),
                                reserve_dot,
                            ]))
                            .data("aria-hidden", true),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child("Held for the answer"),
                    )
                    .child(
                        TokenCount::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .tokens(budget.reserve),
                    ),
            )
    }
}

struct ContextBreakdown {
    key: Key,
    budget: ContextBudget,
    can_compact: bool,
    compact_status: CompactStatus,
    compaction: Option<Compaction>,
    on_compact: EventHandler<()>,
    is_compact_pressed: bool,
    look: Look,
}

component!(ContextBreakdown);

impl ContextBreakdown {
    #[track_caller]
    pub fn new(budget: ContextBudget, compact_status: CompactStatus) -> Self {
        Self {
            key: Key::here(),
            budget,
            can_compact: false,
            compact_status,
            compaction: None,
            on_compact: Callback::new(|_| {}),
            is_compact_pressed: false,
            look: Look::new(),
        }
    }

    pub fn can_compact(mut self, can_compact: bool) -> Self {
        self.can_compact = can_compact;
        self
    }

    pub fn compaction(mut self, compaction: Compaction) -> Self {
        self.compaction = Some(compaction);
        self
    }

    pub fn on_compact(mut self, on_compact: impl Fn(()) + 'static) -> Self {
        self.on_compact = Callback::new(on_compact);
        self
    }

    pub fn is_compact_pressed(mut self, is_compact_pressed: bool) -> Self {
        self.is_compact_pressed = is_compact_pressed;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ContextBreakdown {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            budget,
            can_compact,
            compact_status,
            compaction,
            on_compact,
            is_compact_pressed,
            look,
            ..
        } = self;

        let used = used_tokens_of(&budget);
        let level = level_of(&budget);
        let labels: Vec<String> = LEVEL_LABELS
            .iter()
            .map(|label| (*label).to_string())
            .collect();
        let word_look = cn([
            Look::new()
                .mt_1()
                .text_xs()
                .line_height(rems(1.0))
                .transition(Moves::COLORS, 200, Curve::Default),
            level.tone(),
        ]);
        let is_compact_shown = is_compact_shown_of(can_compact, compact_status);
        let trace = trace_of(compaction, is_compact_shown);
        let button_look = cn([
            Look::new().self_start(),
            pressed_quiet_of(is_compact_pressed),
        ]);
        let looks = cn([Look::new().flex().flex_col().gap_3(), look]);
        div()
            .look(looks)
            .child(
                div()
                    .look(Look::new().flex().items_start().justify_between().gap_3())
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(relative(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Context"),
                            )
                            .child(
                                div()
                                    .look(word_look)
                                    .child(WordRoll::new().text(level.word()).labels(labels)),
                            ),
                    )
                    .child(
                        html::inline()
                            .look(Look::new().text_size(px(13.0)).tabular())
                            .child(
                                TokenCount::new()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .tokens(used),
                            )
                            .child(
                                html::inline()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(" of ")
                                    .child(TokenCount::new().tokens(budget.limit)),
                            ),
                    ),
            )
            .child(BreakdownRows::new(budget.clone()))
            .when(is_compact_shown, |parent| {
                parent.child(
                    MorphButton::new()
                        .look(button_look)
                        .r#type("button")
                        .size(ButtonSize::Sm)
                        .variant(ButtonVariant::Outline)
                        .state(morph_state_of(compact_status))
                        .labels(compact_labels())
                        .on_click(move |_: ClickEvent| on_compact.call(())),
                )
            })
            .when_some(trace, |parent, trace| {
                parent.child(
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
                        .child(
                            CheckIcon::new().look(
                                Look::new()
                                    .text_color(theme().success_foreground)
                                    .size_3p5(),
                            ),
                        )
                        .child(compaction_line_of(trace)),
                )
            })
    }
}

#[allow(dead_code)]
struct ContextRing {
    key: Key,
    budget: ContextBudget,
    is_open: bool,
    on_open_change: EventHandler<bool>,
    breakdown_id: String,
    is_pressed: bool,
}

component!(ContextRing);

#[allow(dead_code)]
impl ContextRing {
    #[track_caller]
    pub fn new(budget: ContextBudget) -> Self {
        Self {
            key: Key::here(),
            budget,
            is_open: false,
            on_open_change: Callback::new(|_| {}),
            breakdown_id: String::new(),
            is_pressed: false,
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn on_open_change(mut self, on_open_change: impl Fn(bool) + 'static) -> Self {
        self.on_open_change = Callback::new(on_open_change);
        self
    }

    pub fn breakdown_id(mut self, breakdown_id: impl Into<String>) -> Self {
        self.breakdown_id = breakdown_id.into();
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }
}

impl RenderOnce for ContextRing {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            budget,
            is_open,
            on_open_change,
            is_pressed,
            ..
        } = self;

        let share = used_share_of(&budget);
        let is_warning = share > WARNING_FROM;
        let percent_label = percent_label_of(share);
        let trigger_label = format!("Context {percent_label} used, open the breakdown");
        let tone = ring_tone_of(is_warning);
        let looks = cn([
            ring_trigger_look(),
            Look::new().active(|look| look.scale(0.97)),
            (tone.trigger)(),
            pressed_quiet_of(is_pressed),
        ]);
        Tooltip::new()
            .child(
                TooltipTrigger::new()
                    .look(looks)
                    .plain(true)
                    .on_click({
                        let is_open = is_open.clone();
                        move |_| on_open_change.call(!is_open)
                    })
                    .aria_label(trigger_label)
                    .aria_expanded(is_open)
                    .child(RingGlyph::new().share(share).is_warning(is_warning)),
            )
            .child(TooltipContent::new().child(format!("{percent_label} of the context used")))
    }
}

pub struct Run07 {
    key: Key,
}

component!(Run07);
ndekoui_gpui::default_new!(Run07);

#[allow(dead_code)]
impl Run07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Run07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let demo = use_context_session(window, cx, session_config());
        let session = demo.session;
        let state = demo.state();
        let budget = demo.budget();
        let breakdown_id = use_id(window, cx);
        let sent_count = demo.turns().len();
        let next_message = next_message_of(sent_count);
        let swap_key = swap_key_of(next_message);
        let has_next = next_message.is_some();
        let announcement = ring_announcement_of(&budget, sent_count);
        let spoken = spoken_unless(session.is_autoplaying(), &announcement).to_string();
        let pressed = session.pressed();
        let is_send_pressed = pressed == Some("send");
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(27.5))
                    .w_full()
                    .max_w(rems(26.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                ClockGate::new().is_active(session.is_in_view()).child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().card)
                                .ring(theme().hairline, theme().border)
                                .flex()
                                .flex_col()
                                .rounded(theme().radius_xl)
                                .p_2p5()
                                .shadow_css(&[BoxShadow::new(
                                    px(0.0),
                                    px(1.0),
                                    black().opacity(0.04),
                                )
                                .blur_radius(px(2.0))]),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .min_h_10()
                                        .px_1p5()
                                        .pt_1()
                                        .text_size(px(13.0))
                                        .line_height(rems(1.25)),
                                )
                                .child(Swap::new().swap_key(swap_key).content(move || {
                                    if let Some(message) = next_message {
                                        message.into_any_element()
                                    } else {
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child("That was the last demo message")
                                            .into_any_element()
                                    }
                                })),
                        )
                        .child(
                            div()
                                .look(Look::new().mt_2().flex().items_center().gap_2())
                                .child(
                                    Badge::new()
                                        .variant(BadgeVariant::Secondary)
                                        .child("Claude Haiku"),
                                )
                                .child(div().look(Look::new().flex_1()))
                                .child(
                                    ContextRing::new(budget.clone())
                                        .is_open(state.is_breakdown_open)
                                        .on_open_change({
                                            let demo = demo.clone();
                                            move |is_open: bool| demo.set_breakdown_open(is_open)
                                        })
                                        .breakdown_id(breakdown_id.clone())
                                        .is_pressed(pressed == Some("ring")),
                                )
                                .child(
                                    Button::new()
                                        .look(pressed_solid_of(is_send_pressed))
                                        .r#type("button")
                                        .size(ButtonSize::Icon)
                                        .aria_label("Send this demo message")
                                        .disabled(!has_next)
                                        .on_click({
                                            let demo = demo.clone();
                                            move |_: ClickEvent| demo.send()
                                        })
                                        .child(ArrowUpIcon::new()),
                                ),
                        )
                        .child(
                            Collapse::new()
                                .open(state.is_breakdown_open)
                                .id(breakdown_id.clone())
                                .child(
                                    ContextBreakdown::new(budget, state.compact_status)
                                        .look(
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.03))
                                                .mt_2p5()
                                                .rounded(theme().radius_lg)
                                                .p_3(),
                                        )
                                        .can_compact(demo.can_compact())
                                        .when_some(state.compaction, |parent, compaction| {
                                            parent.compaction(compaction)
                                        })
                                        .on_compact({
                                            let demo = demo.clone();
                                            move |_: ()| demo.compact()
                                        })
                                        .is_compact_pressed(pressed == Some("compact")),
                                ),
                        ),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .px_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Each message adds its turn to the context"),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_: ClickEvent| demo.replay())
                            .child(RotateCcwIcon::new())
                            .child("Start over"),
                    ),
            )
            .child(LiveRegion::new().message(spoken))
            .child(session.probe())
            .child(kept.probe())
    }
}
