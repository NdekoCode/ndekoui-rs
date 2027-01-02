use gpui::{Empty, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{CheckIcon, CircleXIcon, FileTextIcon, MailIcon, RotateCcwIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;
use ndekoui_gpui::{control, html};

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
use crate::components::ui::timer_ring::{TimerRing, TimerRingSize};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApprovalPhase {
    Waiting,
    Approving,
    Confirmed,
    Approved,
    Denied,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApprovalAgent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ApprovalEntry {
    pub request: ApprovalRequest,
    pub agent: ApprovalAgent,
    pub preview: ApprovalPreview,
    pub outcome: &'static str,
    pub phase: ApprovalPhase,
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

fn approved_look() -> Look {
    Look::new()
        .bg(theme().success.opacity(0.15))
        .text_color(theme().success_foreground)
        .shadow_none()
        .ring_width(px(0.0))
}

fn empty_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .rounded(theme().radius_xl)
        .border_dashed()
        .px_4()
        .py_8()
        .text_center()
}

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

fn approve_look_of(phase: ApprovalPhase, is_pressed: bool) -> Look {
    if phase == ApprovalPhase::Confirmed {
        return approved_look();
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
        MotionNumber::new().value(value).into_any_element(),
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

fn peek_style_of(depth: usize, peek_room: usize) -> Look {
    let step = depth as f64;
    let scale = 1.0 - step * 0.04;
    let offset = depth * PEEK_PX;
    let layer = -(depth as i32);
    Look::new()
        .translate_y(px(offset as f32))
        .scale(scale as f32)
        .bottom(px(peek_room as f32))
        .z(layer)
}

fn joined_style_of(lead: Look, look: Look) -> Look {
    if look.is_empty() {
        return lead;
    }
    cn([lead, look])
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

fn front_look_of(front: &Option<ApprovalEntry>) -> Option<Look> {
    if front.is_none() {
        return Some(empty_look());
    }
    None
}

fn key_text_of(key: &WebKey) -> String {
    let text = key.to_string();
    text.to_lowercase()
}

fn icon_of(is_approved: bool) -> AnyElement {
    if is_approved {
        return CheckIcon::new()
            .look(
                Look::new()
                    .text_color(theme().success_foreground)
                    .size_3p5()
                    .flex_shrink_0(),
            )
            .into_any_element();
    }
    CircleXIcon::new()
        .look(
            Look::new()
                .text_color(theme().muted_foreground)
                .size_3p5()
                .flex_shrink_0(),
        )
        .into_any_element()
}

fn preview_icon_of(preview: &ApprovalPreview) -> AnyElement {
    if let ApprovalPreview::Email { .. } = preview {
        return MailIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element();
    }
    FileTextIcon::new()
        .look(Look::new().size_3p5())
        .into_any_element()
}

fn preview_of(preview: ApprovalPreview) -> AnyElement {
    match preview {
        ApprovalPreview::Email { to, subject, body } => div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .rounded(theme().radius_lg)
                    .p_3()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_columns(&[Track::Auto, Track::Fr(1.0)])
                            .gap_x_3()
                            .gap_y_1(),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("To"),
                    )
                    .child(div().look(Look::new().min_w_0().truncate()).child(to))
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("Subject"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(subject),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().foreground.opacity(0.85))
                            .line_height(rems(1.25))
                            .whitespace_normal(),
                    )
                    .child(body),
            )
            .into_any_element(),
        ApprovalPreview::File { path, lines } => div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .font_family(MONO)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(path),
            )
            .child(
                div()
                    .look(cn([
                        Look::new().font_family(MONO),
                        Look::new()
                            .overflow_x_scroll()
                            .font_family(MONO)
                            .text_xs()
                            .line_height(rems(1.25)),
                    ]))
                    .children(lines.iter().enumerate().map(|(index, line)| {
                        div()
                            .id(index)
                            .look(Look::new().block())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().success_foreground)
                                            .select_none(),
                                    )
                                    .child("+ "),
                            )
                            .child(*line)
                    })),
            )
            .into_any_element(),
    }
}

struct RelativeTime {
    key: Key,
    resolved_at: f64,
}

component!(RelativeTime);

impl RelativeTime {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            resolved_at: 0.0,
        }
    }

    pub fn resolved_at(mut self, resolved_at: f64) -> Self {
        self.resolved_at = resolved_at;
        self
    }
}

impl RenderOnce for RelativeTime {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { resolved_at, .. } = self;

        let now = use_now(window, cx, 1000, true);
        let label = relative_time_of(resolved_at, now());
        div().look(Look::new().tabular()).child(label)
    }
}

struct TraceRow {
    key: Key,
    entry: ApprovalEntry,
    on_undo: EventHandler<String>,
}

component!(TraceRow);

impl TraceRow {
    #[track_caller]
    pub fn new(entry: ApprovalEntry) -> Self {
        Self {
            key: Key::here(),
            entry,
            on_undo: Callback::new(|_| {}),
        }
    }

    pub fn on_undo(mut self, on_undo: impl Fn(String) + 'static) -> Self {
        self.on_undo = Callback::new(on_undo);
        self
    }
}

impl RenderOnce for TraceRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { entry, on_undo, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let rise = rise_presence_of(should_reduce_motion());
        let undo_presence = use_presence(window, cx, entry.can_undo, rise);
        let is_approved = entry.phase == ApprovalPhase::Approved;
        let title = entry.request.title.clone();
        let trace_text = trace_text_of(&entry);
        let resolved_at = resolved_at_of(&entry);
        let reason = entry.reason.clone();
        let has_reason = !reason.is_empty();
        let request_id = entry.request.id.clone();
        let undo_label = format!("Undo the decision on {title}");
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_9()
                    .items_center()
                    .gap_2p5()
                    .px_1()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(icon_of(is_approved))
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .min_w_0()
                            .flex_1()
                            .line_height(rems(1.25)),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().foreground))
                            .child(format!("{title}.")),
                    )
                    .child(format!(" {trace_text} "))
                    .child(RelativeTime::new().resolved_at(resolved_at))
                    .when(has_reason, |parent| {
                        parent.child(div().child(format!(": “{reason}”")))
                    }),
            )
            .when(undo_presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().flex_shrink_0(), undo_presence.look()]))
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| on_undo.call(request_id.clone()))
                                .aria_label(undo_label)
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .relative()
                                                .size_5()
                                                .flex()
                                                .flex_col()
                                                .items_center()
                                                .justify_center(),
                                        )
                                        .child(
                                            TimerRing::new()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground),
                                                )
                                                .size(TimerRingSize::Around)
                                                .share(0.0)
                                                .from(1.0)
                                                .seconds(UNDO_SECONDS),
                                        )
                                        .child(RotateCcwIcon::new().look(Look::new().size_2p5())),
                                )
                                .child("Undo"),
                        )
                        .carried(undo_presence),
                )
            })
    }
}

struct TraceItem {
    key: Key,
    entry: ApprovalEntry,
    presence: PresenceRow,
    on_undo: EventHandler<String>,
}

component!(TraceItem);

impl TraceItem {
    #[track_caller]
    pub fn new(entry: ApprovalEntry, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
            on_undo: Callback::new(|_| {}),
        }
    }

    pub fn on_undo(mut self, on_undo: impl Fn(String) + 'static) -> Self {
        self.on_undo = Callback::new(on_undo);
        self
    }
}

impl RenderOnce for TraceItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            on_undo,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(TraceRow::new(entry).on_undo(move |event| on_undo.call(event)))
            .carried(presence)
    }
}

struct DenyForm {
    key: Key,
    agent_name: &'static str,
    reason: Signal<String>,
    reason_id: String,
    on_send: EventHandler<()>,
    on_skip: EventHandler<()>,
    on_back: EventHandler<()>,
}

component!(DenyForm);

impl DenyForm {
    #[track_caller]
    pub fn new(reason: Signal<String>) -> Self {
        Self {
            key: Key::here(),
            agent_name: "",
            reason,
            reason_id: String::new(),
            on_send: Callback::new(|_| {}),
            on_skip: Callback::new(|_| {}),
            on_back: Callback::new(|_| {}),
        }
    }

    pub fn agent_name(mut self, agent_name: &'static str) -> Self {
        self.agent_name = agent_name;
        self
    }

    pub fn reason_id(mut self, reason_id: impl Into<String>) -> Self {
        self.reason_id = reason_id.into();
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(()) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }

    pub fn on_skip(mut self, on_skip: impl Fn(()) + 'static) -> Self {
        self.on_skip = Callback::new(on_skip);
        self
    }

    pub fn on_back(mut self, on_back: impl Fn(()) + 'static) -> Self {
        self.on_back = Callback::new(on_back);
        self
    }
}

impl RenderOnce for DenyForm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            agent_name,
            reason,
            reason_id,
            on_send,
            on_skip,
            on_back,
            ..
        } = self;

        let field = reason;
        let label_for = reason_id.clone();
        let keep_typing = move |event: KeyDownEvent| {
            let is_escape = html::key_of(&event) == WebKey::Escape;
            if !is_escape {
                stop_propagation();
            }
        };
        let focus_on_mount = move |event: FocusHandle| {
            spawn(async move {
                control::focus(&event);
            });
        };
        div()
            .look(Look::new().flex().flex_col().gap_2().pb_1())
            .child(
                html::label()
                    .look(
                        Look::new()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .r#for(label_for)
                    .child(format!("Tell {agent_name} why "))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .font_weight(FontWeight::NORMAL),
                            )
                            .child("(optional)"),
                    ),
            )
            .child(
                Textarea::new()
                    .id(reason_id)
                    .value(reason())
                    .on_value_change(move |text: String| field.set(text))
                    .on_key_down(keep_typing)
                    .on_mounted(focus_on_mount)
                    .placeholder("Wait until Dana confirms the figures"),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        Button::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| on_send.call(()))
                            .child("Send and deny"),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .on_click(move |_| on_skip.call(()))
                            .child("Deny without a reason"),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground).ml_auto())
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .on_click(move |_| on_back.call(()))
                            .child("Back"),
                    ),
            )
    }
}

struct RequestCard {
    key: Key,
    entry: ApprovalEntry,
    is_approve_pressed: bool,
    on_approve: EventHandler<String>,
    on_deny: EventHandler<(String, String)>,
}

component!(RequestCard);

impl RequestCard {
    #[track_caller]
    pub fn new(entry: ApprovalEntry) -> Self {
        Self {
            key: Key::here(),
            entry,
            is_approve_pressed: false,
            on_approve: Callback::new(|_| {}),
            on_deny: Callback::new(|_| {}),
        }
    }

    pub fn is_approve_pressed(mut self, is_approve_pressed: bool) -> Self {
        self.is_approve_pressed = is_approve_pressed;
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(String) + 'static) -> Self {
        self.on_approve = Callback::new(on_approve);
        self
    }

    pub fn on_deny(mut self, on_deny: impl Fn((String, String)) + 'static) -> Self {
        self.on_deny = Callback::new(on_deny);
        self
    }
}

impl RenderOnce for RequestCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            is_approve_pressed,
            on_approve,
            on_deny,
            ..
        } = self;

        let is_denying = use_signal(window, cx, || false);
        let reason = use_signal(window, cx, String::new);
        let reason_id = use_id(window, cx);
        let agent = entry.agent;
        let chip_color = series_color_of(agent.series);
        let is_busy = entry.phase != ApprovalPhase::Waiting;
        let approve_id = entry.request.id.clone();
        let approve = use_callback(window, cx, {
            let is_busy = is_busy.clone();
            let is_denying = is_denying.clone();
            move |()| {
                if is_busy {
                    return;
                }
                is_denying.set(false);
                on_approve.call(approve_id.clone());
            }
        });
        let open_deny = use_callback(window, cx, {
            let is_busy = is_busy.clone();
            let is_denying = is_denying.clone();
            move |()| {
                if is_busy {
                    return;
                }
                is_denying.set(true);
            }
        });
        let close_deny = use_callback(window, cx, {
            let is_denying = is_denying.clone();
            let reason = reason.clone();
            move |()| {
                is_denying.set(false);
                reason.set(String::new());
            }
        });
        let deny_id = entry.request.id.clone();
        let send_deny = use_callback(window, cx, {
            let on_deny = on_deny.clone();
            let reason = reason.clone();
            move |()| {
                let trimmed = reason.peek().trim().to_string();
                on_deny.call((deny_id.clone(), trimmed));
            }
        });
        let skip_id = entry.request.id.clone();
        let skip_reason = use_callback(window, cx, move |()| {
            on_deny.call((skip_id.clone(), String::new()))
        });
        let decide_from_keys = {
            let approve = approve.clone();
            let close_deny = close_deny.clone();
            let is_denying = is_denying.clone();
            let open_deny = open_deny.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                let is_escape = key == WebKey::Escape;
                if is_escape && is_denying() {
                    prevent_default();
                    close_deny.call(());
                    return;
                }
                let lowered = key_text_of(&key);
                let modifiers = event.keystroke.modifiers;
                let has_command_key = modifiers.platform || modifiers.control;
                let has_modifier = has_command_key || modifiers.alt;
                if has_modifier {
                    return;
                }
                if lowered == "a" {
                    prevent_default();
                    approve.call(());
                    return;
                }
                if lowered == "d" {
                    prevent_default();
                    open_deny.call(());
                }
            }
        };
        let approve_state = approve_state_of(entry.phase);
        let approve_look = approve_look_of(entry.phase, is_approve_pressed);
        let title = entry.request.title.clone();
        html::tag()
            .look(
                Look::new()
                    .surface_raised()
                    .container()
                    .relative()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
            )
            .role(Role::Group)
            .tabindex(0)
            .on_key_down(decide_from_keys)
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(Chip::new().color(chip_color).child(agent.name))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(preview_icon_of(&entry.preview))
                            .child("asks you first"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM)
                            .balance(),
                    )
                    .child(title),
            )
            .child(preview_of(entry.preview.clone()))
            .child(AnimatedSize::new().map(|parent| {
                if is_denying() {
                    return parent.child(
                        DenyForm::new(reason)
                            .agent_name(agent.name)
                            .reason_id(reason_id)
                            .on_send(move |event| send_deny.call(event))
                            .on_skip(move |event| skip_reason.call(event))
                            .on_back(move |event| close_deny.call(event)),
                    );
                }
                parent.child(
                    div()
                        .look(Look::new().flex().items_center().gap_2())
                        .child(
                            MorphButton::new()
                                .look(approve_look)
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .state(approve_state)
                                .labels(approve_labels())
                                .on_click(move |_| approve.call(())),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .on_click(move |_| open_deny.call(()))
                                .disabled(is_busy)
                                .child("Deny"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .ml_auto()
                                        .hidden()
                                        .items_center()
                                        .gap_1()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .at_container(px(384.0), |look| look.flex()),
                                )
                                .child(Kbd::new().child("A"))
                                .child(" approves, ")
                                .child(Kbd::new().child("D"))
                                .child(" denies"),
                        ),
                )
            }))
    }
}

struct PeekLayer {
    key: Key,
    depth: usize,
    presence: PresenceRow,
    peek_room: usize,
}

component!(PeekLayer);

impl PeekLayer {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            depth: 0,
            presence,
            peek_room: 0,
        }
    }

    pub fn depth(mut self, depth: usize) -> Self {
        self.depth = depth;
        self
    }

    pub fn peek_room(mut self, peek_room: usize) -> Self {
        self.peek_room = peek_room;
        self
    }
}

impl RenderOnce for PeekLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            depth,
            presence,
            peek_room,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, PEEK_PRESENCE);
        let lead = peek_style_of(depth, peek_room);
        let look = presence.look();
        let style = joined_style_of(lead, look);
        div()
            .look(cn([
                Look::new()
                    .surface_raised()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top_0()
                    .rounded(theme().radius_xl)
                    .transition(Moves::MOVE, 300, Curve::OutStrong),
                style,
            ]))
            .data("aria-hidden", true)
            .carried(presence)
    }
}

struct FrontRow {
    key: Key,
    presence: PresenceRow,
    look: Option<Look>,
    content: AnyElement,
}

component!(FrontRow);

impl FrontRow {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            presence,
            look: None,
            content: Empty.into_any_element(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = content.into_any_element();
        self
    }
}

impl RenderOnce for FrontRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            look,
            content,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = rise_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([look.unwrap_or_default(), presence.look()]))
            .child(content)
            .carried(presence)
    }
}

pub struct ApprovalPrompt {
    key: Key,
    entries: Vec<ApprovalEntry>,
    on_approve: EventHandler<String>,
    on_deny: EventHandler<(String, String)>,
    on_undo: EventHandler<String>,
    empty_action: Drawing,
    is_approve_pressed: bool,
}

component!(ApprovalPrompt);

#[allow(dead_code)]
impl ApprovalPrompt {
    #[track_caller]
    pub fn new(entries: Vec<ApprovalEntry>) -> Self {
        Self {
            key: Key::here(),
            entries,
            on_approve: Callback::new(|_| {}),
            on_deny: Callback::new(|_| {}),
            on_undo: Callback::new(|_| {}),
            empty_action: Drawing::default(),
            is_approve_pressed: false,
        }
    }

    pub fn on_approve(mut self, on_approve: impl Fn(String) + 'static) -> Self {
        self.on_approve = Callback::new(on_approve);
        self
    }

    pub fn on_deny(mut self, on_deny: impl Fn((String, String)) + 'static) -> Self {
        self.on_deny = Callback::new(on_deny);
        self
    }

    pub fn on_undo(mut self, on_undo: impl Fn(String) + 'static) -> Self {
        self.on_undo = Callback::new(on_undo);
        self
    }

    pub fn empty_action(mut self, empty_action: impl Into<Drawing>) -> Self {
        self.empty_action = empty_action.into();
        self
    }

    pub fn is_approve_pressed(mut self, is_approve_pressed: bool) -> Self {
        self.is_approve_pressed = is_approve_pressed;
        self
    }
}

impl RenderOnce for ApprovalPrompt {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entries,
            on_approve,
            on_deny,
            on_undo,
            empty_action,
            is_approve_pressed,
            ..
        } = self;

        let waiting = waiting_of(&entries);
        let traces = traces_of(&entries);
        let front = waiting.first().cloned();
        let peeks = peeks_of(waiting.len());
        let peek_room = peeks.len() * PEEK_PX;
        let words = waiting_words_of(waiting.len());
        let trace_list = use_presence_list(
            window,
            cx,
            &traces,
            |entry: &ApprovalEntry| entry.request.id.clone(),
            PresenceMode::Sync,
        );
        let trace_rows = trace_list.rows();
        let peek_list = use_presence_list(
            window,
            cx,
            &peeks,
            |depth: &usize| *depth,
            PresenceMode::Sync,
        );
        let peek_rows = peek_list.rows();
        let fronts = use_swap(window, cx, &front, front_key_of);
        let front_rows = fronts.rows();
        let front_of = move |item: Option<ApprovalEntry>| {
            let Some(entry) = item else {
                return Roots::new()
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("Nothing waits for you. New requests show up here."),
                    )
                    .child(empty_action.clone())
                    .into_any_element();
            };
            RequestCard::new(entry)
                .is_approve_pressed(is_approve_pressed)
                .on_approve({
                    let on_approve = on_approve.clone();
                    move |event| on_approve.call(event)
                })
                .on_deny({
                    let on_deny = on_deny.clone();
                    move |event| on_deny.call(event)
                })
                .into_any_element()
        };
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Waiting for you"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(WordRoll::new().words(words)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Decisions")
                    .children(trace_rows.into_iter().map(|row| {
                        TraceItem::new(row.item, row.presence)
                            .key(row.key.clone())
                            .on_undo({
                                let on_undo = on_undo.clone();
                                move |event| on_undo.call(event)
                            })
                    })),
            )
            .child(
                div()
                    .look(Look::new().relative().pb(px(peek_room as f32)))
                    .children(peek_rows.into_iter().map(|row| {
                        PeekLayer::new(row.presence)
                            .key(row.key)
                            .depth(row.item)
                            .peek_room(peek_room)
                    }))
                    .children(front_rows.into_iter().map(|row| {
                        FrontRow::new(row.presence)
                            .key(row.key.clone())
                            .look(front_look_of(&row.item).unwrap_or_default())
                            .content(front_of(row.item.clone()))
                    })),
            )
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

const UNDO_SECONDS: f64 = UNDO_MS as f64 / 1000.0;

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

fn update_entry(
    entries: Signal<Vec<ApprovalEntry>>,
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

fn close_undo(entries: Signal<Vec<ApprovalEntry>>, request_id: &str, resolved_at: f64) {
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

pub struct Review01 {
    key: Key,
}

component!(Review01);
ndekoui_gpui::default_new!(Review01);

#[allow(dead_code)]
impl Review01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Review01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let entries = use_signal(window, cx, initial_entries);
        let message = use_signal(window, cx, String::new);
        let timeouts = use_timeouts(window, cx);
        let (pressed, press) = use_press::<PressKey>(window, cx);
        let approve = use_callback(window, cx, {
            let entries = entries.clone();
            let message = message.clone();
            let timeouts = timeouts.clone();
            move |request_id: String| {
                update_entry(entries, &request_id, |entry| {
                    entry.phase = ApprovalPhase::Approving
                });
                let confirmed_id = request_id.clone();
                let confirm = {
                    let entries = entries.clone();
                    move || {
                        update_entry(entries, &confirmed_id, |entry| {
                            entry.phase = ApprovalPhase::Confirmed
                        });
                    }
                };
                timeouts.schedule(confirm, APPROVING_MS);
                let fold_delay = APPROVING_MS + CONFIRMED_MS;
                let fold = {
                    let entries = entries.clone();
                    let message = message.clone();
                    let timeouts = timeouts.clone();
                    move || {
                        let resolved_at = now_ms();
                        update_entry(entries, &request_id, |entry| {
                            approve_entry(entry, resolved_at)
                        });
                        let title = title_of(&entries.peek(), &request_id);
                        message.set(format!("Approved: {title}"));
                        timeouts.schedule(
                            {
                                let entries = entries.clone();
                                let request_id = request_id.clone();
                                move || close_undo(entries, &request_id, resolved_at)
                            },
                            UNDO_MS,
                        );
                    }
                };
                timeouts.schedule(fold, fold_delay);
            }
        });
        let deny = use_callback(window, cx, {
            let entries = entries.clone();
            let message = message.clone();
            let timeouts = timeouts.clone();
            move |(request_id, reason): (String, String)| {
                let resolved_at = now_ms();
                update_entry(entries, &request_id, |entry| {
                    deny_entry(entry, reason, resolved_at)
                });
                let title = title_of(&entries.peek(), &request_id);
                message.set(format!("Denied: {title}"));
                timeouts.schedule(
                    {
                        let entries = entries.clone();
                        move || close_undo(entries, &request_id, resolved_at)
                    },
                    UNDO_MS,
                );
            }
        });
        let undo = use_callback(window, cx, {
            let entries = entries.clone();
            let message = message.clone();
            move |request_id: String| {
                update_entry(entries, &request_id, undo_entry);
                let title = title_of(&entries.peek(), &request_id);
                message.set(format!("Undone: {title} waits for you again"));
            }
        });
        let reset = use_callback(window, cx, {
            let entries = entries.clone();
            let message = message.clone();
            move |()| {
                let list = entries;
                timeouts.clear_all();
                list.set(initial_entries());
                message.set("Two requests wait for you again".to_string());
            }
        });
        let approve_ms = APPROVING_MS + CONFIRMED_MS;
        let approve_time = approve_ms as f64;
        let next_after = approve_time + DECIDE_AFTER_MS;
        let rest_after = approve_time + 2600.0;
        let steps = vec![
            AutoplayStep::new(DECIDE_AFTER_MS, {
                let press = press.clone();
                move || press.call(PressKey::Approve)
            }),
            AutoplayStep::new(PRESS_LEAD, {
                let approve = approve.clone();
                move || approve.call("send-review".to_string())
            }),
            AutoplayStep::new(next_after, move || press.call(PressKey::Approve)),
            AutoplayStep::new(PRESS_LEAD, {
                let approve = approve.clone();
                move || approve.call("write-note".to_string())
            }),
            AutoplayStep::new(rest_after, hold),
        ];
        let options = AutoplayOptions::new().loop_after(3000.0).on_reset({
            let reset = reset.clone();
            move || reset.call(())
        });
        let demo = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let is_in_view = use_memo(window, cx, {
            let demo = demo.clone();
            move || demo.is_in_view()
        });
        let is_approve_pressed = pressed() == Some(PressKey::Approve);
        let current_message = message();
        let spoken = spoken_unless(demo.is_autoplaying(), &current_message).to_string();
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(27.5))
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .gap_2(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                ClockGate::new().is_active(is_in_view()).child(
                    ApprovalPrompt::new(entries())
                        .on_approve(move |event| approve.call(event))
                        .on_deny(move |event| deny.call(event))
                        .on_undo(move |event| undo.call(event))
                        .is_approve_pressed(is_approve_pressed)
                        .empty_action(move || {
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click({
                                    let reset = reset.clone();
                                    move |_| reset.call(())
                                })
                                .child(RotateCcwIcon::new())
                                .child("Bring the requests back")
                                .into_any_element()
                        }),
                ),
            )
            .child(LiveRegion::new().message(spoken))
            .child(demo.probe())
            .child(kept.probe())
    }
}
