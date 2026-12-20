use leptos::ev;
use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::{CheckIcon, CircleXIcon, FileTextIcon, MailIcon, RotateCcwIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceItem, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::visibility::use_in_view;
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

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

const TYPING_FIELDS: &str = "input, textarea, [contenteditable=\"true\"]";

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

fn is_typing_target(event: &ev::KeyboardEvent) -> bool {
    let Some(target) = event.target() else {
        return false;
    };
    let Some(element) = target.dyn_ref::<HtmlElement>() else {
        return false;
    };
    element.matches(TYPING_FIELDS).unwrap_or_default()
}

fn waiting_words_of(count: usize) -> Vec<WordRollWord> {
    if count == 0 {
        return vec!["Nothing".into(), "waiting".into()];
    }
    let value = count as f64;
    let count_word = WordRollWord::node("count", count.to_string(), move || {
        view! { <MotionNumber value=value /> }
    });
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

fn reason_of(reason: &str) -> Option<String> {
    if reason.is_empty() {
        return None;
    }
    Some(reason.to_string())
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

/// The latest item of the row keyed `key`, the last one while it leaves.
fn latest_of<K: PartialEq, T>(rows: Vec<PresenceItem<K, T>>, key: &K, fallback: T) -> T {
    let row = rows.into_iter().find(|row| row.key == *key);
    let Some(row) = row else {
        return fallback;
    };
    row.item
}

fn focus_by_id(id: &str) {
    let Some(element) = document().get_element_by_id(id) else {
        return;
    };
    let Ok(field) = element.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = field.focus();
}

fn icon_of(is_approved: bool) -> AnyView {
    if is_approved {
        return view! { <CheckIcon class="text-success-foreground size-3.5 shrink-0" /> }
            .into_any();
    }
    view! { <CircleXIcon class="text-muted-foreground size-3.5 shrink-0" /> }.into_any()
}

fn preview_icon_of(preview: &ApprovalPreview) -> AnyView {
    if let ApprovalPreview::Email { .. } = preview {
        return view! { <MailIcon class="size-3.5" /> }.into_any();
    }
    view! { <FileTextIcon class="size-3.5" /> }.into_any()
}

fn preview_of(preview: ApprovalPreview) -> AnyView {
    match preview {
        ApprovalPreview::Email { to, subject, body } => view! {
            <div class="bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3 text-xs">
                <dl class="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1">
                    <dt class="text-muted-foreground">"To"</dt>
                    <dd class="min-w-0 truncate">{to}</dd>
                    <dt class="text-muted-foreground">"Subject"</dt>
                    <dd class="min-w-0 truncate font-medium">{subject}</dd>
                </dl>
                <p class="text-foreground/85 leading-5 whitespace-pre-line">{body}</p>
            </div>
        }
        .into_any(),
        ApprovalPreview::File { path, lines } => {
            let rows = lines
                .iter()
                .map(|line| {
                    view! {
                        <span class="block">
                            <span class="text-success-foreground select-none">"+ "</span>
                            {*line}
                        </span>
                    }
                })
                .collect_view();
            view! {
                <div class="bg-foreground/[0.03] flex flex-col gap-1.5 rounded-lg p-3">
                    <p class="text-muted-foreground font-mono text-xs">{path}</p>
                    <pre class="overflow-x-auto font-mono text-xs leading-5">{rows}</pre>
                </div>
            }
            .into_any()
        }
    }
}

/// How long ago a decision was made, read again each second while it is on
/// screen.
#[component]
fn RelativeTime(resolved_at: f64) -> impl IntoView {
    let node = NodeRef::<Span>::new();
    let is_in_view = use_in_view(node, 0.0);
    let now = use_now(1000, is_in_view);
    let label = move || relative_time_of(resolved_at, now.get());
    view! {
        <span node_ref=node class="tabular-nums">
            {label}
        </span>
    }
}

/// A decision in the trace, with Undo while its window is open.
#[component]
fn TraceRow(entry: Signal<ApprovalEntry>, on_undo: Callback<String>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let rise = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let first = entry.get_untracked();
    let is_approved = first.phase == ApprovalPhase::Approved;
    let title = first.request.title.clone();
    let trace_text = trace_text_of(&first);
    let resolved_at = resolved_at_of(&first);
    let reason = reason_of(&first.reason);
    let request_id = StoredValue::new(first.request.id.clone());
    let undo_label = StoredValue::new(format!("Undo the decision on {title}"));
    let can_undo = Signal::derive(move || entry.with(|current| current.can_undo));
    let undo_presence = use_presence(can_undo, rise);
    let undo = Callback::new(move |_: ev::MouseEvent| on_undo.run(request_id.get_value()));
    let reason_line = reason.map(|text| {
        view! { <span>": \u{201c}" {text} "\u{201d}"</span> }
    });
    view! {
        <div class="flex min-h-9 items-center gap-2.5 px-1 text-xs">
            {icon_of(is_approved)}
            <p class="text-muted-foreground min-w-0 flex-1 leading-5">
                <span class="text-foreground">{title} "."</span>
                " "
                {trace_text}
                " "
                <RelativeTime resolved_at=resolved_at />
                {reason_line}
            </p>
            <Show when=move || undo_presence.is_mounted()>
                <span
                    class="shrink-0"
                    style=move || undo_presence.style()
                    node_ref=undo_presence.node()
                >
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=undo
                        attr:aria-label=undo_label.get_value()
                        class="relative overflow-hidden"
                    >
                        <RotateCcwIcon />
                        "Undo"
                        <span aria-hidden="true" class=UNDO_LINE></span>
                    </Button>
                </span>
            </Show>
        </div>
    }
}

/// A row of the trace, entering as a decision folds into it.
#[component]
fn TraceItem(
    entry: Signal<ApprovalEntry>,
    presence: PresenceRow,
    on_undo: Callback<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <TraceRow entry=entry on_undo=on_undo />
        </li>
    }
}

/// The reason field that opens on Deny, focused as it opens.
#[component]
fn DenyForm(
    agent_name: &'static str,
    reason: RwSignal<String>,
    reason_id: String,
    on_send: Callback<()>,
    on_skip: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    let focus_id = reason_id.clone();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| focus_by_id(&focus_id));
    let value = Signal::derive(move || reason.get());
    let change_reason = Callback::new(move |text: String| reason.set(text));
    let send = Callback::new(move |_: ev::MouseEvent| on_send.run(()));
    let skip = Callback::new(move |_: ev::MouseEvent| on_skip.run(()));
    let back = Callback::new(move |_: ev::MouseEvent| on_back.run(()));
    let label_for = reason_id.clone();
    view! {
        <div class="flex flex-col gap-2 pb-1">
            <label for=label_for class="text-xs font-medium">
                "Tell "
                {agent_name}
                " why"
                " "
                <span class="text-muted-foreground font-normal">"(optional)"</span>
            </label>
            <Textarea
                attr:id=reason_id
                value=value
                on_value_change=change_reason
                attr:placeholder="Wait until Dana confirms the figures"
            />
            <div class="flex items-center gap-2">
                <Button r#type="button" size=ButtonSize::Sm variant=ButtonVariant::Outline on_click=send>
                    "Send and deny"
                </Button>
                <Button r#type="button" size=ButtonSize::Sm variant=ButtonVariant::Ghost on_click=skip>
                    "Deny without a reason"
                </Button>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Ghost
                    on_click=back
                    class="text-muted-foreground ms-auto"
                >
                    "Back"
                </Button>
            </div>
        </div>
    }
}

/// The request in front: who asks, what it would do, and Approve or Deny,
/// by click or by the A and D keys.
#[component]
fn RequestCard(
    entry: Signal<ApprovalEntry>,
    is_approve_pressed: Signal<bool>,
    on_approve: Callback<String>,
    on_deny: Callback<(String, String)>,
) -> impl IntoView {
    let is_denying = RwSignal::new(false);
    let reason = RwSignal::new(String::new());
    let reason_id = StoredValue::new(use_id());
    let title_id = use_id();
    let keys_id = StoredValue::new(format!("{title_id}-keys"));
    let first = entry.get_untracked();
    let request_id = StoredValue::new(first.request.id.clone());
    let agent = first.agent;
    let title = first.request.title.clone();
    let chip_color = series_color_of(agent.series);
    let phase = Memo::new(move |_| entry.with(|current| current.phase));
    let is_busy = Signal::derive(move || phase.get() != ApprovalPhase::Waiting);
    let approve = Callback::new(move |()| {
        if is_busy.get_untracked() {
            return;
        }
        is_denying.set(false);
        on_approve.run(request_id.get_value());
    });
    let open_deny = Callback::new(move |()| {
        if is_busy.get_untracked() {
            return;
        }
        is_denying.set(true);
    });
    let close_deny = Callback::new(move |()| {
        is_denying.set(false);
        reason.set(String::new());
    });
    let send_deny = Callback::new(move |()| {
        let trimmed = reason.with_untracked(|text| text.trim().to_string());
        on_deny.run((request_id.get_value(), trimmed));
    });
    let skip_reason = Callback::new(move |()| on_deny.run((request_id.get_value(), String::new())));
    let decide_from_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_escape = key == "Escape";
        if is_escape && is_denying.get_untracked() {
            event.prevent_default();
            close_deny.run(());
            return;
        }
        if is_typing_target(&event) {
            return;
        }
        let lowered = key.to_lowercase();
        let has_command_key = event.meta_key() || event.ctrl_key();
        let has_modifier = has_command_key || event.alt_key();
        if has_modifier {
            return;
        }
        if lowered == "a" {
            event.prevent_default();
            approve.run(());
            return;
        }
        if lowered == "d" {
            event.prevent_default();
            open_deny.run(());
        }
    };
    let approve_state = Signal::derive(move || approve_state_of(phase.get()));
    let approve_class = Signal::derive(move || {
        let look = approve_look_of(phase.get(), is_approve_pressed.get());
        look.to_string()
    });
    let press_approve = Callback::new(move |_: ev::MouseEvent| approve.run(()));
    let press_deny = Callback::new(move |_: ev::MouseEvent| open_deny.run(()));
    let actions = move || {
        view! {
            <div class="flex items-center gap-2">
                <MorphButton
                    r#type="button"
                    size=ButtonSize::Sm
                    state=approve_state
                    labels=approve_labels()
                    on_click=press_approve
                    class=approve_class
                />
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    on_click=press_deny
                    disabled=is_busy
                >
                    "Deny"
                </Button>
                <span
                    id=keys_id.get_value()
                    class="text-muted-foreground ms-auto hidden items-center gap-1 text-xs @sm:flex"
                >
                    <Kbd>"A"</Kbd>
                    " approves, "
                    <Kbd>"D"</Kbd>
                    " denies"
                </span>
            </div>
        }
    };
    let deny_form = move || {
        view! {
            <DenyForm
                agent_name=agent.name
                reason=reason
                reason_id=reason_id.get_value()
                on_send=send_deny
                on_skip=skip_reason
                on_back=close_deny
            />
        }
    };
    let labelled_by = title_id.clone();
    view! {
        <div
            role="group"
            tabindex="0"
            aria-labelledby=labelled_by
            aria-describedby=keys_id.get_value()
            on:keydown=decide_from_keys
            class="surface-raised focus-visible:ring-ring/25 @container relative flex flex-col gap-3 rounded-xl p-4 outline-none focus-visible:ring-[3px]"
        >
            <div class="flex items-center gap-2">
                <Chip color=chip_color>{agent.name}</Chip>
                <span class="text-muted-foreground flex items-center gap-1.5 text-xs">
                    {preview_icon_of(&first.preview)}
                    "asks you first"
                </span>
            </div>
            <p id=title_id class="text-sm font-medium text-balance">
                {title}
            </p>
            {preview_of(first.preview.clone())}
            <AnimatedSize>
                <Show when=move || is_denying.get() fallback=actions>
                    {deny_form}
                </Show>
            </AnimatedSize>
        </div>
    }
    .into_any()
}

/// A layer peeking under the request in front, one per request behind it.
#[component]
fn PeekLayer(depth: usize, presence: PresenceRow, peek_room: Memo<usize>) -> impl IntoView {
    let presence = use_row_presence(presence, PEEK_PRESENCE);
    let style = move || {
        let lead = peek_style_of(depth, peek_room.get());
        let look = presence.style();
        joined_style_of(&lead, &look)
    };
    view! {
        <span
            aria-hidden="true"
            class="surface-raised absolute inset-x-0 top-0 rounded-xl transition-transform duration-300 ease-(--ease-out-strong)"
            style=style
            node_ref=presence.node()
        ></span>
    }
}

/// The request in front, or the empty state, rising in as the other pops
/// out.
#[component]
fn FrontRow(
    presence: PresenceRow,
    class: Option<&'static str>,
    children: Children,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    // React writes no class at all on the card's row.
    let Some(classes) = class else {
        return view! {
            <div style=move || presence.style() node_ref=presence.node()>
                {children()}
            </div>
        }
        .into_any();
    };
    view! {
        <div class=classes style=move || presence.style() node_ref=presence.node()>
            {children()}
        </div>
    }
    .into_any()
}

/// The requests that wait for a person, one in front and the others
/// peeking under it, and the trace of the decisions made.
#[component]
pub fn ApprovalPrompt(
    entries: Signal<Vec<ApprovalEntry>>,
    on_approve: Callback<String>,
    on_deny: Callback<(String, String)>,
    on_undo: Callback<String>,
    /// Shown when nothing waits, for example to load more requests.
    #[prop(into)]
    empty_action: ViewFn,
    /// Shows Approve held down on the request in front, for a
    /// demonstration that presses it.
    is_approve_pressed: Signal<bool>,
) -> impl IntoView {
    let title_id = use_id();
    let waiting = Memo::new(move |_| entries.with(|all| waiting_of(all)));
    let traces = Memo::new(move |_| entries.with(|all| traces_of(all)));
    let waiting_count = Memo::new(move |_| waiting.with(Vec::len));
    let front = Memo::new(move |_| waiting.with(|all| all.first().cloned()));
    let peeks = Memo::new(move |_| peeks_of(waiting_count.get()));
    let peek_room = Memo::new(move |_| peeks.with(Vec::len) * PEEK_PX);
    let words = Signal::derive(move || waiting_words_of(waiting_count.get()));
    let room_style = move || format!("padding-bottom:{}", px_of(peek_room.get()));
    let trace_rows = use_presence_list(
        traces,
        |entry: &ApprovalEntry| entry.request.id.clone(),
        PresenceMode::Sync,
    );
    let peek_rows = use_presence_list(peeks, |depth: &usize| *depth, PresenceMode::Sync);
    let fronts = use_swap(front, front_key_of);
    let trace_row = move |row: PresenceItem<String, ApprovalEntry>| {
        let key = row.key;
        let first = row.item;
        let entry = Signal::derive(move || latest_of(trace_rows.rows(), &key, first.clone()));
        view! { <TraceItem entry=entry presence=row.presence on_undo=on_undo /> }
    };
    let peek_row = move |row: PresenceItem<usize, usize>| {
        view! { <PeekLayer depth=row.item presence=row.presence peek_room=peek_room /> }
    };
    let front_row = move |row: PresenceItem<String, Option<ApprovalEntry>>| {
        let presence = row.presence;
        let Some(first) = row.item else {
            let action = empty_action.run();
            return view! {
                <FrontRow presence=presence class=Some(EMPTY)>
                    <p class="text-muted-foreground text-[13px]">
                        "Nothing waits for you. New requests show up here."
                    </p>
                    {action}
                </FrontRow>
            }
            .into_any();
        };
        let key = row.key;
        let entry = Signal::derive(move || {
            let latest = latest_of(fronts.rows(), &key, None);
            latest.unwrap_or_else(|| first.clone())
        });
        view! {
            <FrontRow presence=presence class=None>
                <RequestCard
                    entry=entry
                    is_approve_pressed=is_approve_pressed
                    on_approve=on_approve
                    on_deny=on_deny
                />
            </FrontRow>
        }
        .into_any()
    };
    let labelled_by = title_id.clone();
    view! {
        <section aria-labelledby=labelled_by class="flex flex-col gap-3">
            <header class="flex items-center justify-between gap-3 px-1">
                <h3 id=title_id class="text-sm font-medium">
                    "Waiting for you"
                </h3>
                <span class="text-muted-foreground text-xs">
                    <WordRoll words=words />
                </span>
            </header>
            <ul aria-label="Decisions" class="flex flex-col">
                <For each=move || trace_rows.rows() key=|row| row.key.clone() children=trace_row />
            </ul>
            <div class="relative isolate" style=room_style>
                <For each=move || peek_rows.rows() key=|row| row.key children=peek_row />
                <For each=move || fronts.rows() key=|row| row.key.clone() children=front_row />
            </div>
        </section>
    }
    .into_any()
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
    entries: RwSignal<Vec<ApprovalEntry>>,
    request_id: &str,
    change: impl FnOnce(&mut ApprovalEntry),
) {
    entries.update(|current| {
        let entry = current
            .iter_mut()
            .find(|entry| entry.request.id == request_id);
        let Some(entry) = entry else {
            return;
        };
        change(entry);
    });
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
fn close_undo(entries: RwSignal<Vec<ApprovalEntry>>, request_id: &str, resolved_at: f64) {
    entries.update(|current| {
        for entry in current.iter_mut() {
            let is_target = entry.request.id == request_id;
            let is_same_decision = entry.request.resolved_at == Some(resolved_at);
            if is_target && is_same_decision {
                entry.can_undo = false;
            }
        }
    });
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
pub fn Review01() -> impl IntoView {
    let entries = RwSignal::new(initial_entries());
    let message = RwSignal::new(String::new());
    let timeouts = use_timeouts();
    let (pressed, press) = use_press::<PressKey>();
    let approve = Callback::new(move |request_id: String| {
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
            let title = entries.with_untracked(|all| title_of(all, &request_id));
            message.set(format!("Approved: {title}"));
            timeouts.schedule(
                move || close_undo(entries, &request_id, resolved_at),
                UNDO_MS,
            );
        };
        timeouts.schedule(fold, fold_delay);
    });
    let deny = Callback::new(move |(request_id, reason): (String, String)| {
        let resolved_at = now_ms();
        update_entry(entries, &request_id, |entry| {
            deny_entry(entry, reason, resolved_at)
        });
        let title = entries.with_untracked(|all| title_of(all, &request_id));
        message.set(format!("Denied: {title}"));
        timeouts.schedule(
            move || close_undo(entries, &request_id, resolved_at),
            UNDO_MS,
        );
    });
    let undo = Callback::new(move |request_id: String| {
        update_entry(entries, &request_id, undo_entry);
        let title = entries.with_untracked(|all| title_of(all, &request_id));
        message.set(format!("Undone: {title} waits for you again"));
    });
    let reset = Callback::new(move |()| {
        timeouts.clear_all();
        entries.set(initial_entries());
        message.set("Two requests wait for you again".to_string());
    });
    let approve_ms = APPROVING_MS + CONFIRMED_MS;
    let approve_time = approve_ms as f64;
    let next_after = approve_time + DECIDE_AFTER_MS;
    let rest_after = approve_time + 2600.0;
    let steps = vec![
        AutoplayStep::new(DECIDE_AFTER_MS, move || press.run(PressKey::Approve)),
        AutoplayStep::new(PRESS_LEAD, move || approve.run("send-review".to_string())),
        AutoplayStep::new(next_after, move || press.run(PressKey::Approve)),
        AutoplayStep::new(PRESS_LEAD, move || approve.run("write-note".to_string())),
        AutoplayStep::new(rest_after, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(3000.0)
        .on_reset(move || reset.run(()));
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    let is_approve_pressed = Signal::derive(move || pressed.get() == Some(PressKey::Approve));
    let bring_back = Callback::new(move |_: ev::MouseEvent| reset.run(()));
    let empty_action = ViewFn::from(move || {
        view! {
            <Button r#type="button" variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=bring_back>
                <RotateCcwIcon />
                "Bring the requests back"
            </Button>
        }
    });
    let spoken = Signal::derive(move || {
        let current = message.get();
        spoken_unless(demo.is_autoplaying.get(), &current).to_string()
    });
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[27.5rem] w-full max-w-[28rem] flex-col gap-2">
            <ClockGate is_active=demo.is_in_view>
                <ApprovalPrompt
                    entries=entries.into()
                    on_approve=approve
                    on_deny=deny
                    on_undo=undo
                    empty_action=empty_action
                    is_approve_pressed=is_approve_pressed
                />
            </ClockGate>
            <LiveRegion message=spoken />
        </div>
    }
}
