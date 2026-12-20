use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, CircleXIcon, FileTextIcon, MailIcon, RotateCcwIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_presence_list, use_row_presence, use_swap,
};
use ndekoui_dioxus::time::now_ms;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::hooks::use_agent_run::use_now;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{
    ApprovalRequest, ApprovalStatus, RiskLevel, SeriesSlot, series_color_of,
};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::{rise_presence_of, row_presence_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::textarea::Textarea;

/// What the agent would do, shown before it does it.
#[derive(Clone, Debug, PartialEq)]
pub enum ApprovalPreview {
    Email {
        to: &'static str,
        subject: &'static str,
        body: &'static str,
    },
    File {
        path: &'static str,
        lines: &'static [&'static str],
    },
}

/// Where a request is: waiting, being approved, approved (check shown),
/// then folded into its trace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApprovalPhase {
    Waiting,
    Approving,
    Confirmed,
    Approved,
    Denied,
}

/// The agent that asks, by its name and its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApprovalAgent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

/// A request and where it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct ApprovalEntry {
    pub request: ApprovalRequest,
    pub agent: ApprovalAgent,
    pub preview: ApprovalPreview,
    /// The verb of the outcome for the trace line: "Sent", "Written".
    pub outcome: &'static str,
    pub phase: ApprovalPhase,
    /// Why it was denied, empty when no reason was given.
    pub reason: String,
    pub can_undo: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PressKey {
    Approve,
}

const MAX_PEEKS: usize = 2;

const PEEK_PX: usize = 7;

const RECENT_MS: f64 = 60_000.0;

/// Once the approval went through, the key is no longer an action: it
/// wears the result.
const APPROVED_LOOK: &str = "bg-success/15 text-success-foreground shadow-none ring-0";

const EMPTY: &str = "hairline-border border-foreground/20 flex flex-col items-center gap-3 rounded-xl border-dashed px-4 py-8 text-center";

const UNDO_LINE: &str = "bg-foreground/25 absolute inset-x-2 bottom-1 h-px origin-left scale-x-0 transition-transform duration-[5000ms] ease-linear starting:scale-x-100";

/// motion's own fade for opacity, which the peeks leave unset.
const PEEK_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const PEEK_PRESENCE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: PEEK_FADE,
    delay: 0.0,
    exit_transition: PEEK_FADE,
    exit_delay: 0.0,
};

fn is_waiting_phase(phase: ApprovalPhase) -> bool {
    matches!(
        phase,
        ApprovalPhase::Waiting | ApprovalPhase::Approving | ApprovalPhase::Confirmed
    )
}

fn resolved_at_of(entry: &ApprovalEntry) -> f64 {
    entry.request.resolved_at.unwrap_or_default()
}

fn approve_state_of(phase: ApprovalPhase) -> MorphState {
    match phase {
        ApprovalPhase::Approving => MorphState::Busy,
        ApprovalPhase::Confirmed => MorphState::Done,
        _ => MorphState::Idle,
    }
}

fn approve_labels() -> MorphLabels {
    MorphLabels::new("Approve", "Approving", "Approved")
}

fn approve_look_of(phase: ApprovalPhase, is_pressed: bool) -> &'static str {
    if phase == ApprovalPhase::Confirmed {
        return APPROVED_LOOK;
    }
    pressed_solid_of(is_pressed)
}

fn waiting_words_of(count: usize) -> Vec<WordRollWord> {
    if count == 0 {
        return vec!["Nothing".into(), "waiting".into()];
    }
    let value = count as f64;
    let count_word = WordRollWord::node(
        "count",
        count.to_string(),
        rsx! {
            MotionNumber { value }
        },
    );
    vec![count_word, "waiting".into()]
}

fn relative_time_of(resolved_at: f64, now: f64) -> String {
    let elapsed = now - resolved_at;
    if elapsed < RECENT_MS {
        return "just now".to_string();
    }
    let share = elapsed / RECENT_MS;
    let minutes = share.floor();
    if minutes == 1.0 {
        return "1 min ago".to_string();
    }
    format!("{minutes} min ago")
}

fn trace_text_of(entry: &ApprovalEntry) -> String {
    if entry.phase == ApprovalPhase::Approved {
        return format!(
            "{} by {}, approved by you,",
            entry.outcome, entry.agent.name
        );
    }
    "Denied by you,".to_string()
}

fn px_of(value: usize) -> String {
    if value == 0 {
        return "0".to_string();
    }
    format!("{value}px")
}

fn peek_style_of(depth: usize, peek_room: usize) -> String {
    let step = depth as f64;
    let scale = 1.0 - step * 0.04;
    let offset = depth * PEEK_PX;
    let room = px_of(peek_room);
    format!("transform:translateY({offset}px) scale({scale});bottom:{room};z-index:-{depth}")
}

fn joined_style_of(lead: &str, look: &str) -> String {
    if look.is_empty() {
        return lead.to_string();
    }
    format!("{lead};{look}")
}

fn peeks_of(waiting_count: usize) -> Vec<usize> {
    let behind = waiting_count.saturating_sub(1);
    let shown = behind.min(MAX_PEEKS);
    (1..=shown).collect()
}

fn waiting_of(entries: &[ApprovalEntry]) -> Vec<ApprovalEntry> {
    let mut waiting = Vec::new();
    for entry in entries {
        if is_waiting_phase(entry.phase) {
            waiting.push(entry.clone());
        }
    }
    waiting
}

/// The decided requests, the oldest decision first.
fn traces_of(entries: &[ApprovalEntry]) -> Vec<ApprovalEntry> {
    let mut traces = Vec::new();
    for entry in entries {
        if !is_waiting_phase(entry.phase) {
            traces.push(entry.clone());
        }
    }
    traces.sort_by(|first, second| resolved_at_of(first).total_cmp(&resolved_at_of(second)));
    traces
}

fn front_key_of(front: &Option<ApprovalEntry>) -> String {
    let Some(entry) = front else {
        return "empty".to_string();
    };
    entry.request.id.clone()
}

fn front_class_of(front: &Option<ApprovalEntry>) -> Option<&'static str> {
    if front.is_none() {
        return Some(EMPTY);
    }
    None
}

/// The lower-case text of a key, as `event.key.toLowerCase()` reads it.
fn key_text_of(key: &Key) -> String {
    let text = key.to_string();
    text.to_lowercase()
}

fn icon_of(is_approved: bool) -> Element {
    if is_approved {
        return rsx! {
            CheckIcon { class: "text-success-foreground size-3.5 shrink-0" }
        };
    }
    rsx! {
        CircleXIcon { class: "text-muted-foreground size-3.5 shrink-0" }
    }
}

fn preview_icon_of(preview: &ApprovalPreview) -> Element {
    if let ApprovalPreview::Email { .. } = preview {
        return rsx! {
            MailIcon { class: "size-3.5" }
        };
    }
    rsx! {
        FileTextIcon { class: "size-3.5" }
    }
}

fn preview_of(preview: ApprovalPreview) -> Element {
    match preview {
        ApprovalPreview::Email { to, subject, body } => rsx! {
            div { class: "bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3 text-xs",
                dl { class: "grid grid-cols-[auto_1fr] gap-x-3 gap-y-1",
                    dt { class: "text-muted-foreground", "To" }
                    dd { class: "min-w-0 truncate", "{to}" }
                    dt { class: "text-muted-foreground", "Subject" }
                    dd { class: "min-w-0 truncate font-medium", "{subject}" }
                }
                p { class: "text-foreground/85 leading-5 whitespace-pre-line", "{body}" }
            }
        },
        ApprovalPreview::File { path, lines } => rsx! {
            div { class: "bg-foreground/[0.03] flex flex-col gap-1.5 rounded-lg p-3",
                p { class: "text-muted-foreground font-mono text-xs", "{path}" }
                pre { class: "overflow-x-auto font-mono text-xs leading-5",
                    for (index, line) in lines.iter().enumerate() {
                        span { key: "{index}", class: "block",
                            span { class: "text-success-foreground select-none", "+ " }
                            "{line}"
                        }
                    }
                }
            }
        },
    }
}

/// How long ago a decision was made, read again each second while the
/// demonstration's clock gate is open.
#[component]
fn RelativeTime(resolved_at: f64) -> Element {
    let now = use_now(1000, true);
    let label = relative_time_of(resolved_at, now());
    rsx! {
        span { class: "tabular-nums", "{label}" }
    }
}

/// A decision in the trace, with Undo while its window is open.
#[component]
fn TraceRow(entry: ApprovalEntry, on_undo: EventHandler<String>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let rise = rise_presence_of(should_reduce_motion());
    let undo_presence = use_presence(entry.can_undo, rise);
    let is_approved = entry.phase == ApprovalPhase::Approved;
    let title = entry.request.title.clone();
    let trace_text = trace_text_of(&entry);
    let resolved_at = resolved_at_of(&entry);
    let reason = entry.reason.clone();
    let has_reason = !reason.is_empty();
    let request_id = entry.request.id.clone();
    let undo_label = format!("Undo the decision on {title}");
    rsx! {
        div { class: "flex min-h-9 items-center gap-2.5 px-1 text-xs",
            {icon_of(is_approved)}
            p { class: "text-muted-foreground min-w-0 flex-1 leading-5",
                span { class: "text-foreground",
                    "{title}"
                    "."
                }
                " "
                "{trace_text}"
                " "
                RelativeTime { resolved_at }
                if has_reason {
                    span {
                        ": “"
                        "{reason}"
                        "”"
                    }
                }
            }
            if undo_presence.is_mounted() {
                span {
                    class: "shrink-0",
                    style: undo_presence.style(),
                    "data-ndekoui-presence": undo_presence.mark(),
                    onmounted: move |event| undo_presence.on_mounted(event),
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_undo.call(request_id.clone()),
                        aria_label: undo_label,
                        class: "relative overflow-hidden",
                        RotateCcwIcon {}
                        "Undo"
                        span { "aria-hidden": "true", class: UNDO_LINE }
                    }
                }
            }
        }
    }
}

/// A row of the trace, entering as a decision folds into it.
#[component]
fn TraceItem(
    entry: ApprovalEntry,
    presence: PresenceRow,
    on_undo: EventHandler<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            TraceRow { entry, on_undo }
        }
    }
}

/// The reason field that opens on Deny, focused as it opens. Keys typed
/// in it stay in it, Escape aside.
#[component]
fn DenyForm(
    agent_name: &'static str,
    reason: Signal<String>,
    reason_id: String,
    on_send: EventHandler<()>,
    on_skip: EventHandler<()>,
    on_back: EventHandler<()>,
) -> Element {
    let mut field = reason;
    let label_for = reason_id.clone();
    let keep_typing = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        if !is_escape {
            event.stop_propagation();
        }
    };
    let focus_on_mount = move |event: MountedEvent| {
        spawn(async move {
            let _ = event.set_focus(true).await;
        });
    };
    rsx! {
        div { class: "flex flex-col gap-2 pb-1",
            label { r#for: label_for, class: "text-xs font-medium",
                "Tell "
                "{agent_name}"
                " why"
                " "
                span { class: "text-muted-foreground font-normal", "(optional)" }
            }
            Textarea {
                id: reason_id,
                value: reason(),
                on_value_change: move |text: String| field.set(text),
                onkeydown: keep_typing,
                onmounted: focus_on_mount,
                placeholder: "Wait until Dana confirms the figures",
            }
            div { class: "flex items-center gap-2",
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| on_send.call(()),
                    "Send and deny"
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| on_skip.call(()),
                    "Deny without a reason"
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| on_back.call(()),
                    class: "text-muted-foreground ms-auto",
                    "Back"
                }
            }
        }
    }
}

/// The request in front: who asks, what it would do, and Approve or Deny,
/// by click or by the A and D keys.
#[component]
fn RequestCard(
    entry: ApprovalEntry,
    is_approve_pressed: bool,
    on_approve: EventHandler<String>,
    on_deny: EventHandler<(String, String)>,
) -> Element {
    let mut is_denying = use_signal(|| false);
    let mut reason = use_signal(String::new);
    let reason_id = use_id();
    let title_id = use_id();
    let keys_id = format!("{title_id}-keys");
    let described_by = keys_id.clone();
    let agent = entry.agent;
    let chip_color = series_color_of(agent.series);
    let is_busy = entry.phase != ApprovalPhase::Waiting;
    let approve_id = entry.request.id.clone();
    let approve = use_callback(move |()| {
        if is_busy {
            return;
        }
        is_denying.set(false);
        on_approve.call(approve_id.clone());
    });
    let open_deny = use_callback(move |()| {
        if is_busy {
            return;
        }
        is_denying.set(true);
    });
    let close_deny = use_callback(move |()| {
        is_denying.set(false);
        reason.set(String::new());
    });
    let deny_id = entry.request.id.clone();
    let send_deny = use_callback(move |()| {
        let trimmed = reason.peek().trim().to_string();
        on_deny.call((deny_id.clone(), trimmed));
    });
    let skip_id = entry.request.id.clone();
    let skip_reason = use_callback(move |()| on_deny.call((skip_id.clone(), String::new())));
    let decide_from_keys = move |event: KeyboardEvent| {
        let key = event.key();
        let is_escape = key == Key::Escape;
        if is_escape && is_denying() {
            event.prevent_default();
            close_deny.call(());
            return;
        }
        let lowered = key_text_of(&key);
        let modifiers = event.modifiers();
        let has_command_key = modifiers.meta() || modifiers.ctrl();
        let has_modifier = has_command_key || modifiers.alt();
        if has_modifier {
            return;
        }
        if lowered == "a" {
            event.prevent_default();
            approve.call(());
            return;
        }
        if lowered == "d" {
            event.prevent_default();
            open_deny.call(());
        }
    };
    let approve_state = approve_state_of(entry.phase);
    let approve_class = approve_look_of(entry.phase, is_approve_pressed);
    let title = entry.request.title.clone();
    rsx! {
        div {
            role: "group",
            tabindex: "0",
            "aria-labelledby": title_id.clone(),
            "aria-describedby": described_by,
            onkeydown: decide_from_keys,
            class: "surface-raised focus-visible:ring-ring/25 @container relative flex flex-col gap-3 rounded-xl p-4 outline-none focus-visible:ring-[3px]",
            div { class: "flex items-center gap-2",
                Chip { color: chip_color, "{agent.name}" }
                span { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                    {preview_icon_of(&entry.preview)}
                    "asks you first"
                }
            }
            p { id: title_id, class: "text-sm font-medium text-balance", "{title}" }
            {preview_of(entry.preview.clone())}
            AnimatedSize {
                if is_denying() {
                    DenyForm {
                        agent_name: agent.name,
                        reason,
                        reason_id,
                        on_send: send_deny,
                        on_skip: skip_reason,
                        on_back: close_deny,
                    }
                } else {
                    div { class: "flex items-center gap-2",
                        MorphButton {
                            r#type: "button",
                            size: ButtonSize::Sm,
                            state: approve_state,
                            labels: approve_labels(),
                            onclick: move |_| approve.call(()),
                            class: approve_class,
                        }
                        Button {
                            r#type: "button",
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            onclick: move |_| open_deny.call(()),
                            disabled: is_busy,
                            "Deny"
                        }
                        span {
                            id: keys_id,
                            class: "text-muted-foreground ms-auto hidden items-center gap-1 text-xs @sm:flex",
                            Kbd { "A" }
                            " approves, "
                            Kbd { "D" }
                            " denies"
                        }
                    }
                }
            }
        }
    }
}

/// A layer peeking under the request in front, one per request behind it.
#[component]
fn PeekLayer(depth: usize, presence: PresenceRow, peek_room: usize) -> Element {
    let presence = use_row_presence(presence, PEEK_PRESENCE);
    let lead = peek_style_of(depth, peek_room);
    let look = presence.style();
    let style = joined_style_of(&lead, &look);
    rsx! {
        span {
            "aria-hidden": "true",
            class: "surface-raised absolute inset-x-0 top-0 rounded-xl transition-transform duration-300 ease-(--ease-out-strong)",
            style,
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
        }
    }
}

/// The request in front, or the empty state, rising in as the other pops
/// out.
#[component]
fn FrontRow(presence: PresenceRow, class: Option<&'static str>, content: Element) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = rise_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    rsx! {
        div {
            class,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content}
        }
    }
}

/// The requests that wait for a person, one in front and the others
/// peeking under it, and the trace of the decisions made.
#[component]
pub fn ApprovalPrompt(
    entries: Vec<ApprovalEntry>,
    on_approve: EventHandler<String>,
    on_deny: EventHandler<(String, String)>,
    on_undo: EventHandler<String>,
    /// Shown when nothing waits, for example to load more requests.
    empty_action: Element,
    /// Shows Approve held down on the request in front, for a
    /// demonstration that presses it.
    is_approve_pressed: bool,
) -> Element {
    let title_id = use_id();
    let waiting = waiting_of(&entries);
    let traces = traces_of(&entries);
    let front = waiting.first().cloned();
    let peeks = peeks_of(waiting.len());
    let peek_room = peeks.len() * PEEK_PX;
    let words = waiting_words_of(waiting.len());
    let room = px_of(peek_room);
    let trace_list = use_presence_list(
        &traces,
        |entry: &ApprovalEntry| entry.request.id.clone(),
        PresenceMode::Sync,
    );
    let trace_rows = trace_list.rows();
    let peek_list = use_presence_list(&peeks, |depth: &usize| *depth, PresenceMode::Sync);
    let peek_rows = peek_list.rows();
    let fronts = use_swap(&front, front_key_of);
    let front_rows = fronts.rows();
    let front_of = move |item: Option<ApprovalEntry>| {
        let Some(entry) = item else {
            return rsx! {
                p { class: "text-muted-foreground text-[13px]",
                    "Nothing waits for you. New requests show up here."
                }
                {empty_action.clone()}
            };
        };
        rsx! {
            RequestCard {
                entry,
                is_approve_pressed,
                on_approve,
                on_deny,
            }
        }
    };
    rsx! {
        section { "aria-labelledby": title_id.clone(), class: "flex flex-col gap-3",
            header { class: "flex items-center justify-between gap-3 px-1",
                h3 { id: title_id, class: "text-sm font-medium", "Waiting for you" }
                span { class: "text-muted-foreground text-xs",
                    WordRoll { words }
                }
            }
            ul { "aria-label": "Decisions", class: "flex flex-col",
                for row in trace_rows {
                    TraceItem {
                        key: "{row.key}",
                        entry: row.item,
                        presence: row.presence,
                        on_undo,
                    }
                }
            }
            div { class: "relative isolate", style: "padding-bottom:{room}",
                for row in peek_rows {
                    PeekLayer {
                        key: "{row.key}",
                        depth: row.item,
                        presence: row.presence,
                        peek_room,
                    }
                }
                for row in front_rows {
                    FrontRow {
                        key: "{row.key}",
                        presence: row.presence,
                        class: front_class_of(&row.item),
                        content: front_of(row.item.clone()),
                    }
                }
            }
        }
    }
}

const WRITER: ApprovalAgent = ApprovalAgent {
    name: "Writer",
    series: SeriesSlot::Three,
};

const CODER: ApprovalAgent = ApprovalAgent {
    name: "Coder",
    series: SeriesSlot::Five,
};

const APPROVING_MS: u64 = 700;

const CONFIRMED_MS: u64 = 500;

const UNDO_MS: u64 = 5000;

/// A request that waits on a person is approved by the demonstration after
/// this long.
const DECIDE_AFTER_MS: f64 = 2500.0;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

fn request_of(id: &str, title: &str, risk: RiskLevel) -> ApprovalRequest {
    ApprovalRequest {
        id: id.to_string(),
        title: title.to_string(),
        risk,
        status: ApprovalStatus::Pending,
        ..ApprovalRequest::default()
    }
}

fn initial_entries() -> Vec<ApprovalEntry> {
    vec![
        ApprovalEntry {
            request: request_of(
                "send-review",
                "Send the Q3 pricing review to Brightmoor accounts",
                RiskLevel::Medium,
            ),
            agent: WRITER,
            outcome: "Sent",
            phase: ApprovalPhase::Waiting,
            preview: ApprovalPreview::Email {
                to: "accounts@brightmoor-supply.example",
                subject: "Q3 pricing review: six lines above list price",
                body: "Hello Dana,\nOur Q3 invoices show six lines billed above your published list price, $1,840.20 in total. The comparison is attached. Could you credit it on the next invoice?",
            },
            reason: String::new(),
            can_undo: false,
        },
        ApprovalEntry {
            request: request_of(
                "write-note",
                "Write the vendor note to vendors/brightmoor.md",
                RiskLevel::Low,
            ),
            agent: CODER,
            outcome: "Written",
            phase: ApprovalPhase::Waiting,
            preview: ApprovalPreview::File {
                path: "vendors/brightmoor.md",
                lines: &[
                    "## Q3 review",
                    "- Six invoice lines above the list price",
                    "- Credit of $1,840.20 requested on Nov 11",
                ],
            },
            reason: String::new(),
            can_undo: false,
        },
    ]
}

/// Changes the entry of `request_id` with `change`.
fn update_entry(
    mut entries: Signal<Vec<ApprovalEntry>>,
    request_id: &str,
    change: impl FnOnce(&mut ApprovalEntry),
) {
    let mut current = entries.write();
    let entry = current
        .iter_mut()
        .find(|entry| entry.request.id == request_id);
    let Some(entry) = entry else {
        return;
    };
    change(entry);
}

fn approve_entry(entry: &mut ApprovalEntry, resolved_at: f64) {
    entry.phase = ApprovalPhase::Approved;
    entry.can_undo = true;
    entry.request.status = ApprovalStatus::Approved;
    entry.request.resolved_at = Some(resolved_at);
}

fn deny_entry(entry: &mut ApprovalEntry, reason: String, resolved_at: f64) {
    entry.phase = ApprovalPhase::Denied;
    entry.reason = reason;
    entry.can_undo = true;
    entry.request.status = ApprovalStatus::Denied;
    entry.request.resolved_at = Some(resolved_at);
}

fn undo_entry(entry: &mut ApprovalEntry) {
    entry.phase = ApprovalPhase::Waiting;
    entry.reason = String::new();
    entry.can_undo = false;
    entry.request.status = ApprovalStatus::Pending;
    entry.request.resolved_at = None;
}

/// A decision undone and taken again keeps its own window: only the
/// matching decision closes.
fn close_undo(mut entries: Signal<Vec<ApprovalEntry>>, request_id: &str, resolved_at: f64) {
    let mut current = entries.write();
    for entry in current.iter_mut() {
        let is_target = entry.request.id == request_id;
        let is_same_decision = entry.request.resolved_at == Some(resolved_at);
        if is_target && is_same_decision {
            entry.can_undo = false;
        }
    }
}

fn title_of(entries: &[ApprovalEntry], request_id: &str) -> String {
    let entry = entries
        .iter()
        .find(|candidate| candidate.request.id == request_id);
    let Some(entry) = entry else {
        return String::new();
    };
    entry.request.title.clone()
}

/// Requests an agent sends before it acts, approved or denied with a reason
/// by click or by key, each decision folding into a trace with a short
/// window to undo it. The demonstration approves both requests.
#[component]
pub fn Review01() -> Element {
    let entries = use_signal(initial_entries);
    let mut message = use_signal(String::new);
    let timeouts = use_timeouts();
    let (pressed, press) = use_press::<PressKey>();
    let approve = use_callback(move |request_id: String| {
        update_entry(entries, &request_id, |entry| {
            entry.phase = ApprovalPhase::Approving
        });
        let confirmed_id = request_id.clone();
        let confirm = move || {
            update_entry(entries, &confirmed_id, |entry| {
                entry.phase = ApprovalPhase::Confirmed
            });
        };
        timeouts.schedule(confirm, APPROVING_MS);
        let fold_delay = APPROVING_MS + CONFIRMED_MS;
        let fold = move || {
            let resolved_at = now_ms();
            update_entry(entries, &request_id, |entry| {
                approve_entry(entry, resolved_at)
            });
            let title = title_of(&entries.peek(), &request_id);
            message.set(format!("Approved: {title}"));
            timeouts.schedule(
                move || close_undo(entries, &request_id, resolved_at),
                UNDO_MS,
            );
        };
        timeouts.schedule(fold, fold_delay);
    });
    let deny = use_callback(move |(request_id, reason): (String, String)| {
        let resolved_at = now_ms();
        update_entry(entries, &request_id, |entry| {
            deny_entry(entry, reason, resolved_at)
        });
        let title = title_of(&entries.peek(), &request_id);
        message.set(format!("Denied: {title}"));
        timeouts.schedule(
            move || close_undo(entries, &request_id, resolved_at),
            UNDO_MS,
        );
    });
    let undo = use_callback(move |request_id: String| {
        update_entry(entries, &request_id, undo_entry);
        let title = title_of(&entries.peek(), &request_id);
        message.set(format!("Undone: {title} waits for you again"));
    });
    let reset = use_callback(move |()| {
        let mut list = entries;
        timeouts.clear_all();
        list.set(initial_entries());
        message.set("Two requests wait for you again".to_string());
    });
    let approve_ms = APPROVING_MS + CONFIRMED_MS;
    let approve_time = approve_ms as f64;
    let next_after = approve_time + DECIDE_AFTER_MS;
    let rest_after = approve_time + 2600.0;
    let steps = vec![
        AutoplayStep::new(DECIDE_AFTER_MS, move || press.call(PressKey::Approve)),
        AutoplayStep::new(PRESS_LEAD, move || approve.call("send-review".to_string())),
        AutoplayStep::new(next_after, move || press.call(PressKey::Approve)),
        AutoplayStep::new(PRESS_LEAD, move || approve.call("write-note".to_string())),
        AutoplayStep::new(rest_after, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(3000.0)
        .on_reset(move || reset.call(()));
    let demo = use_autoplay(steps, options);
    let kept = use_kept_height();
    let is_in_view = use_memo(move || demo.is_in_view());
    let gate: ReadSignal<bool> = is_in_view.into();
    let is_approve_pressed = pressed() == Some(PressKey::Approve);
    let current_message = message();
    let spoken = spoken_unless(demo.is_autoplaying(), &current_message).to_string();
    rsx! {
        div {
            class: "flex min-h-[27.5rem] w-full max-w-[28rem] flex-col gap-2",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            ClockGate { is_active: gate,
                ApprovalPrompt {
                    entries: entries(),
                    on_approve: approve,
                    on_deny: deny,
                    on_undo: undo,
                    is_approve_pressed,
                    empty_action: rsx! {
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_| reset.call(()),
                            RotateCcwIcon {}
                            "Bring the requests back"
                        }
                    },
                }
            }
            LiveRegion { message: spoken }
        }
    }
}
