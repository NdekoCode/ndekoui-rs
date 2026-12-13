use std::f64::consts::PI;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowUpIcon, CheckIcon, RotateCcwIcon};
use ndekoui_leptos::progress::number_text;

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
    Compaction, ContextBudget, ContextPart, ContextPartId, LEVEL_LABELS, TURN_COUNT,
    compaction_line_of, free_tokens_of, level_of, reserve_style, share_of, used_tokens_of,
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

fn part_in(budget: &ContextBudget, id: ContextPartId) -> Option<ContextPart> {
    let found = budget.parts.iter().find(|part| part.id == id);
    found.cloned()
}

fn part_key_of(part: &ContextPart) -> ContextPartId {
    part.id
}

/// The ring itself: a track, and an arc that closes as the context fills.
#[component]
fn RingGlyph(share: Signal<f64>, is_warning: Signal<bool>) -> impl IntoView {
    let view_box = format!("0 0 {RING_SIZE} {RING_SIZE}");
    let track_class = move || cn(&[RING_TRACK, ring_tone_of(is_warning.get()).track]);
    let fill_class = move || cn(&[RING_FILL, ring_tone_of(is_warning.get()).fill]);
    let dash_offset = move || number_text(dash_offset_of(share.get()));
    let circumference = number_text(CIRCUMFERENCE);
    let radius = number_text(RING_RADIUS);
    view! {
        <svg aria-hidden="true" width=RING_SIZE height=RING_SIZE viewBox=view_box class="-rotate-90">
            <circle
                cx=RING_CENTER
                cy=RING_CENTER
                r=radius.clone()
                fill="none"
                stroke-width=RING_STROKE
                class=track_class
            ></circle>
            <circle
                cx=RING_CENTER
                cy=RING_CENTER
                r=radius
                fill="none"
                stroke-width=RING_STROKE
                stroke-linecap="round"
                stroke-dasharray=circumference
                stroke-dashoffset=dash_offset
                class=fill_class
            ></circle>
        </svg>
    }
}

/// A part of the breakdown: its dot, its name and its tokens.
#[component]
fn BreakdownRow(part: ContextPart, budget: Signal<ContextBudget>) -> impl IntoView {
    let id = part.id;
    let tokens = Signal::derive(move || {
        let found = budget.with(|budget| part_in(budget, id));
        found.map_or(0.0, |part| part.tokens)
    });
    let dot_style = format!("background-color:{}", id.fill());
    view! {
        <li class="flex h-7 items-center gap-2.5 text-[13px]">
            <span aria-hidden="true" class="size-2 shrink-0 rounded-full" style=dot_style></span>
            <span class="min-w-0 flex-1 truncate">{part.label}</span>
            <TokenCount tokens=tokens class="text-muted-foreground" />
        </li>
    }
}

#[component]
fn BreakdownRows(budget: Signal<ContextBudget>) -> impl IntoView {
    let free = Signal::derive(move || budget.with(free_tokens_of));
    let reserve = Signal::derive(move || budget.with(|budget| budget.reserve));
    let parts = move || budget.with(filled_parts_of);
    let reserve_dot = reserve_style();
    view! {
        <ul aria-label="What fills the context" class="flex flex-col">
            <For each=parts key=part_key_of let:part>
                <BreakdownRow part=part budget=budget />
            </For>
            <li class="flex h-7 items-center gap-2.5 text-[13px]">
                <span aria-hidden="true" class="bg-foreground/[0.08] size-2 shrink-0 rounded-full"></span>
                <span class="min-w-0 flex-1 truncate">"Free"</span>
                <TokenCount tokens=free class="text-muted-foreground" />
            </li>
            <li class="flex h-7 items-center gap-2.5 text-[13px]">
                <span aria-hidden="true" class="size-2 shrink-0 rounded-full" style=reserve_dot></span>
                <span class="min-w-0 flex-1 truncate">"Held for the answer"</span>
                <TokenCount tokens=reserve class="text-muted-foreground" />
            </li>
        </ul>
    }
}

/// What fills the context, part by part, with Compact when older turns can
/// be folded.
#[component]
fn ContextBreakdown(
    budget: Signal<ContextBudget>,
    can_compact: Signal<bool>,
    compact_status: Signal<CompactStatus>,
    compaction: Signal<Option<Compaction>>,
    on_compact: Callback<()>,
    is_compact_pressed: Signal<bool>,
    #[prop(into)] class: String,
) -> impl IntoView {
    let used = Signal::derive(move || budget.with(used_tokens_of));
    let limit = Signal::derive(move || budget.with(|budget| budget.limit));
    let level = Memo::new(move |_| budget.with(level_of));
    let word = Signal::derive(move || level.get().word().to_string());
    let labels: Vec<String> = LEVEL_LABELS
        .iter()
        .map(|label| (*label).to_string())
        .collect();
    let word_class = move || {
        cn(&[
            "mt-1 text-xs transition-colors duration-200",
            level.get().tone(),
        ])
    };
    let is_compact_shown =
        Signal::derive(move || is_compact_shown_of(can_compact.get(), compact_status.get()));
    let trace = Signal::derive(move || trace_of(compaction.get(), is_compact_shown.get()));
    let state = Signal::derive(move || morph_state_of(compact_status.get()));
    let button_class = Signal::derive(move || {
        let pressed = pressed_quiet_of(is_compact_pressed.get());
        cn(&["self-start", pressed])
    });
    let classes = cn(&["flex flex-col gap-3", &class]);
    let trace_line = move || {
        let trace = trace.get()?;
        let line = compaction_line_of(trace);
        let view = view! {
            <p class="text-muted-foreground flex items-center gap-2 text-xs">
                <CheckIcon class="text-success-foreground size-3.5" />
                {line}
            </p>
        };
        Some(view)
    };
    view! {
        <div class=classes>
            <div class="flex items-start justify-between gap-3">
                <div class="min-w-0">
                    <p class="text-sm leading-none font-medium">"Context"</p>
                    <p class=word_class>
                        <WordRoll text=word labels=labels />
                    </p>
                </div>
                <p class="text-[13px] tabular-nums">
                    <TokenCount tokens=used class="font-medium" />
                    <span class="text-muted-foreground">
                        " of " <TokenCount tokens=limit />
                    </span>
                </p>
            </div>
            <BreakdownRows budget=budget />
            <Show when=move || is_compact_shown.get()>
                <MorphButton
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    state=state
                    labels=compact_labels()
                    on_click=move |_: ev::MouseEvent| on_compact.run(())
                    class=button_class
                />
            </Show>
            {trace_line}
        </div>
    }
}

/// A ring for a composer corner that closes toward the limit; it opens and
/// closes the breakdown the page draws.
#[component]
fn ContextRing(
    budget: Signal<ContextBudget>,
    is_open: Signal<bool>,
    on_open_change: Callback<bool>,
    breakdown_id: String,
    is_pressed: Signal<bool>,
) -> impl IntoView {
    let share = Signal::derive(move || budget.with(used_share_of));
    let is_warning = Signal::derive(move || share.get() > WARNING_FROM);
    let percent_label = move || percent_label_of(share.get());
    let trigger_label = move || format!("Context {} used, open the breakdown", percent_label());
    let classes = Signal::derive(move || {
        let tone = ring_tone_of(is_warning.get());
        let pressed = pressed_quiet_of(is_pressed.get());
        cn(&[RING_TRIGGER, "active:scale-[0.97]", tone.trigger, pressed])
    });
    let toggle = Callback::new(move |_: ev::MouseEvent| {
        let open = is_open.get_untracked();
        on_open_change.run(!open);
    });
    let expanded = move || is_open.get().to_string();
    view! {
        <Tooltip>
            <TooltipTrigger
                class=classes
                plain=true
                on_click=toggle
                attr:aria-label=trigger_label
                attr:aria-expanded=expanded
                attr:aria-controls=breakdown_id
            >
                <RingGlyph share=share is_warning=is_warning />
            </TooltipTrigger>
            <TooltipContent>{percent_label} " of the context used"</TooltipContent>
        </Tooltip>
    }
}

/// The message the demo sends next, or a note once every message went out.
#[component]
fn NextMessage(next_message: Signal<Option<&'static str>>) -> impl IntoView {
    let key = Signal::derive(move || swap_key_of(next_message.get()));
    let content = move || {
        let Some(message) = next_message.get() else {
            return view! {
                <span class="text-muted-foreground">"That was the last demo message"</span>
            }
            .into_any();
        };
        message.into_any()
    };
    view! {
        <p class="min-h-10 px-1.5 pt-1 text-[13px] leading-5">
            <Swap swap_key=key>{content}</Swap>
        </p>
    }
}

/// A ring for a composer corner that closes toward the limit as messages
/// are sent, turns to warning above 85% and opens the breakdown.
#[component]
pub fn Run07() -> impl IntoView {
    let demo = use_context_session(session_config());
    let session = demo.session;
    let node_ref: NodeRef<Div> = session.node_ref;
    let budget = Signal::from(demo.budget);
    let is_autoplaying = session.is_autoplaying;
    let pressed = session.pressed;
    let breakdown_id = ndekoui_leptos::use_id();
    let sent_count = Signal::derive(move || demo.turns().len());
    let next_message = Signal::derive(move || next_message_of(sent_count.get()));
    let has_no_next = Signal::derive(move || next_message.get().is_none());
    let compaction = Signal::derive(move || demo.compaction());
    let compact_status = Signal::derive(move || demo.compact_status());
    let can_compact = Signal::from(demo.can_compact);
    let is_breakdown_open = Signal::derive(move || demo.is_breakdown_open());
    let is_ring_pressed = Signal::derive(move || pressed.get() == Some("ring"));
    let is_compact_pressed = Signal::derive(move || pressed.get() == Some("compact"));
    let send_class = Signal::derive(move || {
        let is_send_pressed = pressed.get() == Some("send");
        pressed_solid_of(is_send_pressed).to_string()
    });
    let spoken = Signal::derive(move || {
        let announcement = budget.with(|budget| ring_announcement_of(budget, sent_count.get()));
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    let set_breakdown_open = Callback::new(move |is_open: bool| demo.set_breakdown_open(is_open));
    let compact = Callback::new(move |()| demo.compact());
    let ring_controls = breakdown_id.clone();
    use_kept_height(node_ref);
    view! {
        <div node_ref=node_ref class="flex min-h-[27.5rem] w-full max-w-[26rem] flex-col gap-2">
            <ClockGate is_active=session.is_in_view>
                <div class="bg-card hairline-ring ring-border flex flex-col rounded-xl p-2.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                    <NextMessage next_message=next_message />
                    <div class="mt-2 flex items-center gap-2">
                        <Badge variant=BadgeVariant::Secondary>"Claude Haiku"</Badge>
                        <span class="flex-1"></span>
                        <ContextRing
                            budget=budget
                            is_open=is_breakdown_open
                            on_open_change=set_breakdown_open
                            breakdown_id=ring_controls
                            is_pressed=is_ring_pressed
                        />
                        <Button
                            r#type="button"
                            size=ButtonSize::Icon
                            attr:aria-label="Send this demo message"
                            disabled=has_no_next
                            on_click=move |_: ev::MouseEvent| demo.send()
                            class=send_class
                        >
                            <ArrowUpIcon />
                        </Button>
                    </div>
                    <Collapse open=is_breakdown_open id=breakdown_id>
                        <ContextBreakdown
                            budget=budget
                            can_compact=can_compact
                            compact_status=compact_status
                            compaction=compaction
                            on_compact=compact
                            is_compact_pressed=is_compact_pressed
                            class="bg-foreground/[0.03] mt-2.5 rounded-lg p-3"
                        />
                    </Collapse>
                </div>
            </ClockGate>
            <div class="flex h-7 items-center justify-between gap-2">
                <p class="text-muted-foreground px-1 text-xs">
                    "Each message adds its turn to the context"
                </p>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_: ev::MouseEvent| demo.replay()
                    class="text-muted-foreground"
                >
                    <RotateCcwIcon />
                    "Start over"
                </Button>
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}
