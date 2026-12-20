use std::f64::consts::PI;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowUpIcon, CheckIcon, RotateCcwIcon};
use ndekoui_dioxus::progress::number_text;
use ndekoui_dioxus::{cn, use_id};

use crate::components::motion_word_roll::WordRoll;
use crate::components::use_kept_height::use_kept_height;
use crate::components::use_session::{SessionConfig, SessionStep, StepBy};
use crate::components::demonstration::{pressed_quiet_of, pressed_solid_of, spoken_unless};
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Swap;
use crate::components::live_duration::ClockGate;
use crate::components::live_region::LiveRegion;
use crate::components::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use self::parts::collapse::Collapse;
use self::parts::context::{
    Compaction, ContextBudget, ContextPart, LEVEL_LABELS, TURN_COUNT, compaction_line_of,
    free_tokens_of, level_of, reserve_style, share_of, used_tokens_of,
};
use self::parts::token_count::TokenCount;
use self::parts::use_context_demo::{
    CompactStatus, ContextAction, ContextSessionConfig, ContextState, ContextStep, compact_steps,
    context_state_at, reduce_context, send_step, use_context_session,
};

const RING_SIZE: f64 = 28.0;

const RING_STROKE: f64 = 3.0;

const RING_RADIUS: f64 = (RING_SIZE - RING_STROKE) / 2.0;

const RING_CENTER: f64 = RING_SIZE / 2.0;

const CIRCUMFERENCE: f64 = 2.0 * PI * RING_RADIUS;

const WARNING_FROM: f64 = 0.85;

const RING_TRIGGER: &str = "focus-visible:ring-ring focus-visible:ring-offset-background inline-flex size-8 cursor-pointer items-center justify-center rounded-full transition-[background-color,scale] duration-200 outline-none focus-visible:ring-2 focus-visible:ring-offset-2";

const RING_TRACK: &str = "transition-[stroke] duration-300";

const RING_FILL: &str =
    "transition-[stroke-dashoffset,stroke] duration-500 ease-(--ease-out-strong)";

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

/// The demo opens on a conversation already half way to the limit.
const OPENING_TURNS: usize = 6;

const SEND_EVERY_MS: f64 = 1100.0;

const LOOP_AFTER_MS: f64 = 2600.0;

/// The ring's look: calm, or warning near the limit.
struct RingTone {
    trigger: &'static str,
    track: &'static str,
    fill: &'static str,
}

const CALM_TONE: RingTone = RingTone {
    trigger: "hover:bg-foreground/5",
    track: "stroke-foreground/10",
    fill: "stroke-chart-1",
};

const WARNING_TONE: RingTone = RingTone {
    trigger: "bg-warning/10 hover:bg-warning/15",
    track: "stroke-warning/25",
    fill: "stroke-warning",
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

/// Messages go out until the ring warns, the breakdown opens, the older
/// turns are folded and it closes.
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

/// The ring itself: a track, and an arc that closes as the context fills.
#[component]
fn RingGlyph(share: f64, is_warning: bool) -> Element {
    let tone = ring_tone_of(is_warning);
    let track_class = cn(&[RING_TRACK, tone.track]);
    let fill_class = cn(&[RING_FILL, tone.fill]);
    let dash_offset = number_text(dash_offset_of(share));
    let circumference = number_text(CIRCUMFERENCE);
    let radius = number_text(RING_RADIUS);
    rsx! {
        svg {
            "aria-hidden": "true",
            width: "{RING_SIZE}",
            height: "{RING_SIZE}",
            "viewBox": "0 0 {RING_SIZE} {RING_SIZE}",
            class: "-rotate-90",
            circle {
                "cx": "{RING_CENTER}",
                "cy": "{RING_CENTER}",
                "r": "{radius}",
                "fill": "none",
                "stroke-width": "{RING_STROKE}",
                class: track_class,
            }
            circle {
                "cx": "{RING_CENTER}",
                "cy": "{RING_CENTER}",
                "r": "{radius}",
                "fill": "none",
                "stroke-width": "{RING_STROKE}",
                "stroke-linecap": "round",
                "stroke-dasharray": circumference,
                "stroke-dashoffset": dash_offset,
                class: fill_class,
            }
        }
    }
}

#[component]
fn BreakdownRows(budget: ContextBudget) -> Element {
    let free = free_tokens_of(&budget);
    let parts = filled_parts_of(&budget);
    let reserve_dot = reserve_style();
    rsx! {
        ul { "aria-label": "What fills the context", class: "flex flex-col",
            for part in parts {
                li {
                    key: "{part.id.key()}",
                    class: "flex h-7 items-center gap-2.5 text-[13px]",
                    span {
                        "aria-hidden": "true",
                        class: "size-2 shrink-0 rounded-full",
                        style: "background-color:{part.id.fill()}",
                    }
                    span { class: "min-w-0 flex-1 truncate", "{part.label}" }
                    TokenCount { tokens: part.tokens, class: "text-muted-foreground" }
                }
            }
            li { class: "flex h-7 items-center gap-2.5 text-[13px]",
                span {
                    "aria-hidden": "true",
                    class: "bg-foreground/[0.08] size-2 shrink-0 rounded-full",
                }
                span { class: "min-w-0 flex-1 truncate", "Free" }
                TokenCount { tokens: free, class: "text-muted-foreground" }
            }
            li { class: "flex h-7 items-center gap-2.5 text-[13px]",
                span {
                    "aria-hidden": "true",
                    class: "size-2 shrink-0 rounded-full",
                    style: reserve_dot,
                }
                span { class: "min-w-0 flex-1 truncate", "Held for the answer" }
                TokenCount { tokens: budget.reserve, class: "text-muted-foreground" }
            }
        }
    }
}

/// What fills the context, part by part, with Compact when older turns can
/// be folded.
#[component]
fn ContextBreakdown(
    budget: ContextBudget,
    can_compact: bool,
    compact_status: CompactStatus,
    compaction: Option<Compaction>,
    on_compact: EventHandler<()>,
    is_compact_pressed: bool,
    #[props(into)] class: String,
) -> Element {
    let used = used_tokens_of(&budget);
    let level = level_of(&budget);
    let labels: Vec<String> = LEVEL_LABELS
        .iter()
        .map(|label| (*label).to_string())
        .collect();
    let word_class = cn(&["mt-1 text-xs transition-colors duration-200", level.tone()]);
    let is_compact_shown = is_compact_shown_of(can_compact, compact_status);
    let trace = trace_of(compaction, is_compact_shown);
    let button_class = cn(&["self-start", pressed_quiet_of(is_compact_pressed)]);
    let classes = cn(&["flex flex-col gap-3", &class]);
    rsx! {
        div { class: classes,
            div { class: "flex items-start justify-between gap-3",
                div { class: "min-w-0",
                    p { class: "text-sm leading-none font-medium", "Context" }
                    p { class: word_class,
                        WordRoll { text: level.word(), labels }
                    }
                }
                p { class: "text-[13px] tabular-nums",
                    TokenCount { tokens: used, class: "font-medium" }
                    span { class: "text-muted-foreground",
                        " of "
                        TokenCount { tokens: budget.limit }
                    }
                }
            }
            BreakdownRows { budget: budget.clone() }
            if is_compact_shown {
                MorphButton {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    state: morph_state_of(compact_status),
                    labels: compact_labels(),
                    onclick: move |_: MouseEvent| on_compact.call(()),
                    class: button_class,
                }
            }
            if let Some(trace) = trace {
                p { class: "text-muted-foreground flex items-center gap-2 text-xs",
                    CheckIcon { class: "text-success-foreground size-3.5" }
                    {compaction_line_of(trace)}
                }
            }
        }
    }
}

/// A ring for a composer corner that closes toward the limit; it opens and
/// closes the breakdown the page draws.
#[component]
fn ContextRing(
    budget: ContextBudget,
    is_open: bool,
    on_open_change: EventHandler<bool>,
    breakdown_id: String,
    is_pressed: bool,
) -> Element {
    let share = used_share_of(&budget);
    let is_warning = share > WARNING_FROM;
    let percent_label = percent_label_of(share);
    let trigger_label = format!("Context {percent_label} used, open the breakdown");
    let tone = ring_tone_of(is_warning);
    let classes = cn(&[
        RING_TRIGGER,
        "active:scale-[0.97]",
        tone.trigger,
        pressed_quiet_of(is_pressed),
    ]);
    rsx! {
        Tooltip {
            TooltipTrigger {
                class: classes,
                plain: true,
                onclick: move |_| on_open_change.call(!is_open),
                aria_label: trigger_label,
                aria_expanded: "{is_open}",
                aria_controls: breakdown_id,
                RingGlyph { share, is_warning }
            }
            TooltipContent { "{percent_label} of the context used" }
        }
    }
}

/// A ring for a composer corner that closes toward the limit as messages
/// are sent, turns to warning above 85% and opens the breakdown.
#[component]
pub fn Run07() -> Element {
    let demo = use_context_session(session_config());
    let session = demo.session;
    let state = demo.state();
    let budget = demo.budget();
    let breakdown_id = use_id();
    let sent_count = demo.turns().len();
    let next_message = next_message_of(sent_count);
    let swap_key = swap_key_of(next_message);
    let has_next = next_message.is_some();
    let announcement = ring_announcement_of(&budget, sent_count);
    let spoken = spoken_unless(session.is_autoplaying(), &announcement).to_string();
    let pressed = session.pressed();
    let is_send_pressed = pressed == Some("send");
    let kept = use_kept_height();
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[27.5rem] w-full max-w-[26rem] flex-col gap-2",
            ClockGate { is_active: session.is_in_view(),
                div { class: "bg-card hairline-ring ring-border flex flex-col rounded-xl p-2.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                    p { class: "min-h-10 px-1.5 pt-1 text-[13px] leading-5",
                        Swap { swap_key,
                            if let Some(message) = next_message {
                                "{message}"
                            } else {
                                span { class: "text-muted-foreground", "That was the last demo message" }
                            }
                        }
                    }
                    div { class: "mt-2 flex items-center gap-2",
                        Badge { variant: BadgeVariant::Secondary, "Claude Haiku" }
                        span { class: "flex-1" }
                        ContextRing {
                            budget: budget.clone(),
                            is_open: state.is_breakdown_open,
                            on_open_change: move |is_open: bool| demo.set_breakdown_open(is_open),
                            breakdown_id: breakdown_id.clone(),
                            is_pressed: pressed == Some("ring"),
                        }
                        Button {
                            r#type: "button",
                            size: ButtonSize::Icon,
                            "aria-label": "Send this demo message",
                            disabled: !has_next,
                            onclick: move |_: MouseEvent| demo.send(),
                            class: pressed_solid_of(is_send_pressed),
                            ArrowUpIcon {}
                        }
                    }
                    Collapse {
                        open: state.is_breakdown_open,
                        id: breakdown_id.clone(),
                        ContextBreakdown {
                            budget,
                            can_compact: demo.can_compact(),
                            compact_status: state.compact_status,
                            compaction: state.compaction,
                            on_compact: move |_: ()| demo.compact(),
                            is_compact_pressed: pressed == Some("compact"),
                            class: "bg-foreground/[0.03] mt-2.5 rounded-lg p-3",
                        }
                    }
                }
            }
            div { class: "flex h-7 items-center justify-between gap-2",
                p { class: "text-muted-foreground px-1 text-xs",
                    "Each message adds its turn to the context"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_: MouseEvent| demo.replay(),
                    class: "text-muted-foreground",
                    RotateCcwIcon {}
                    "Start over"
                }
            }
            LiveRegion { message: spoken }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
