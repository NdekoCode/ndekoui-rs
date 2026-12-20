use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CheckIcon, CircleAlertIcon, CircleXIcon, RotateCcwIcon, ShieldCheckIcon, TriangleAlertIcon,
};
use ndekoui_dioxus::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::use_id;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{
    ApprovalRequest, ApprovalScope, ApprovalStatus, RiskLevel, SeriesSlot, series_color_of,
};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::fade_presence;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::chip::Chip;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

/// The agent behind a request: its name and its series colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PermissionAgent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

/// A request an agent makes to run one exact command.
#[derive(Clone, Debug, PartialEq)]
pub struct PermissionEntry {
    pub request: ApprovalRequest,
    pub agent: PermissionAgent,
    pub tool: &'static str,
    /// One line on what could go wrong, shown under the risk.
    pub why: &'static str,
}

/// What was decided about a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionDecision {
    Allowed,
    Denied,
}

/// The decision a demonstration holds down before it takes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionPress {
    Allow,
    Deny,
}

/// A decision taken, with how long it lasts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PermissionResult {
    pub decision: PermissionDecision,
    pub scope: ApprovalScope,
}

#[derive(Clone, Copy)]
struct CardActions {
    pick_scope: Callback<ApprovalScope>,
    allow: Callback<()>,
    deny: Callback<()>,
}

/// Picks a scope or decides from outside, for a demonstration or a shortcut
/// of the page.
#[derive(Clone, Copy, PartialEq)]
pub struct PermissionRequestHandle {
    actions: CopyValue<Option<CardActions>>,
}

impl PermissionRequestHandle {
    /// Picks how long the permission lasts, as the segmented switch does.
    pub fn pick_scope(&self, scope: ApprovalScope) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.pick_scope.call(scope);
    }

    pub fn allow(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.allow.call(());
    }

    pub fn deny(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.deny.call(());
    }
}

/// A handle for a permission card, kept for the life of the component.
pub fn use_permission_request_handle() -> PermissionRequestHandle {
    let actions = use_hook(|| CopyValue::new(None));
    PermissionRequestHandle { actions }
}

const SCOPES: [(ApprovalScope, &str); 3] = [
    (ApprovalScope::Once, "Once"),
    (ApprovalScope::Session, "This session"),
    (ApprovalScope::Always, "Always"),
];

fn segments_of() -> Vec<Segment> {
    SCOPES
        .iter()
        .map(|(scope, label)| Segment::new(scope.name(), *label))
        .collect()
}

fn scope_named(name: &str) -> ApprovalScope {
    match name {
        "session" => ApprovalScope::Session,
        "always" => ApprovalScope::Always,
        _ => ApprovalScope::Once,
    }
}

fn scope_words_of(scope: ApprovalScope) -> &'static str {
    match scope {
        ApprovalScope::Once => "once",
        ApprovalScope::Session => "for this session",
        ApprovalScope::Always => "always, in every session",
    }
}

fn risk_label_of(risk: RiskLevel) -> &'static str {
    match risk {
        RiskLevel::Low => "Low risk",
        RiskLevel::Medium => "Medium risk",
        RiskLevel::High => "High risk",
    }
}

fn risk_variant_of(risk: RiskLevel) -> BadgeVariant {
    match risk {
        RiskLevel::Low => BadgeVariant::Success,
        RiskLevel::Medium => BadgeVariant::Warning,
        RiskLevel::High => BadgeVariant::Destructive,
    }
}

fn risk_icon_of(risk: RiskLevel) -> Element {
    match risk {
        RiskLevel::Low => rsx! {
            ShieldCheckIcon {}
        },
        RiskLevel::Medium => rsx! {
            TriangleAlertIcon {}
        },
        RiskLevel::High => rsx! {
            CircleAlertIcon {}
        },
    }
}

fn command_of(entry: &PermissionEntry) -> String {
    entry.request.command.clone().unwrap_or_default()
}

fn result_line_of(decision: PermissionDecision, scope: ApprovalScope, agent_name: &str) -> String {
    if decision == PermissionDecision::Denied {
        return format!("denied, {agent_name} will not run it");
    }
    let words = scope_words_of(scope);
    format!("allowed {words}")
}

/// What a decided request turns into: the command and what became of it.
#[component]
fn ResultLine(entry: PermissionEntry, result: PermissionResult) -> Element {
    let is_allowed = result.decision == PermissionDecision::Allowed;
    let line = result_line_of(result.decision, result.scope, entry.agent.name);
    let command = command_of(&entry);
    rsx! {
        div { class: "flex items-start gap-2.5 p-3.5 text-[13px]",
            if is_allowed {
                CheckIcon { class: "text-success-foreground mt-0.5 size-4 shrink-0" }
            }
            if !is_allowed {
                CircleXIcon { class: "text-muted-foreground mt-0.5 size-4 shrink-0" }
            }
            p { class: "min-w-0 leading-5",
                code { class: "bg-foreground/[0.05] rounded-sm px-1 py-0.5 font-mono text-xs break-all",
                    "{command}"
                }
                " "
                span { class: "text-muted-foreground", "{line}" }
            }
        }
    }
}

/// The request itself: who asks, the exact command, its risk, how long the
/// permission lasts, and Allow or Deny. Enter on the card allows, Escape
/// anywhere in it denies.
#[component]
fn RequestBody(
    entry: PermissionEntry,
    scope: ApprovalScope,
    pressed: Option<PermissionPress>,
    on_scope_change: EventHandler<ApprovalScope>,
    on_allow: EventHandler<()>,
    on_deny: EventHandler<()>,
) -> Element {
    let title_id = use_id();
    let keys_id = use_id();
    let warning_id = use_id();
    // Focus events do not bubble: this is true only while the card itself
    // holds the focus, as `event.target === event.currentTarget` in React.
    let mut is_card_focused = use_signal(|| false);
    let risk = entry.request.risk;
    let command = command_of(&entry);
    let chip_color = series_color_of(entry.agent.series);
    let agent_name = entry.agent.name;
    let is_always = scope == ApprovalScope::Always;
    let is_allow_pressed = pressed == Some(PermissionPress::Allow);
    let is_deny_pressed = pressed == Some(PermissionPress::Deny);
    let allow_class = pressed_solid_of(is_allow_pressed);
    let deny_class = pressed_quiet_of(is_deny_pressed);
    let decide_from_keys = move |event: KeyboardEvent| {
        let key = event.key();
        if key == Key::Escape {
            event.prevent_default();
            on_deny.call(());
            return;
        }
        let is_on_card = is_card_focused();
        let is_enter = key == Key::Enter;
        if is_enter && is_on_card {
            event.prevent_default();
            on_allow.call(());
        }
    };
    let change_scope = move |name: String| {
        let next = scope_named(&name);
        on_scope_change.call(next);
    };
    rsx! {
        div {
            role: "group",
            tabindex: "0",
            "aria-labelledby": title_id.clone(),
            "aria-describedby": keys_id.clone(),
            onkeydown: decide_from_keys,
            onfocus: move |_| is_card_focused.set(true),
            onblur: move |_| is_card_focused.set(false),
            class: "focus-visible:ring-ring/25 @container flex flex-col gap-3 rounded-xl p-4 outline-none focus-visible:ring-[3px]",
            div { class: "flex flex-wrap items-center gap-2",
                Chip { color: chip_color, "{agent_name}" }
                span { class: "text-muted-foreground text-xs",
                    "wants to use "
                    span { class: "text-foreground font-mono", "{entry.tool}" }
                }
            }
            p { id: title_id, class: "text-sm font-medium text-balance", "{entry.request.title}" }
            div { class: "bg-foreground/[0.04] flex items-start gap-2 rounded-lg py-2 ps-3 pe-1.5",
                code { class: "min-w-0 flex-1 py-0.5 font-mono text-xs leading-5 break-all",
                    span {
                        "aria-hidden": "true",
                        class: "text-muted-foreground select-none",
                        "$ "
                    }
                    "{command}"
                }
                CopyButton { text: command.clone(), label: "Copy the command" }
            }
            div { class: "flex flex-col gap-1.5",
                Badge { variant: risk_variant_of(risk),
                    {risk_icon_of(risk)}
                    {risk_label_of(risk)}
                }
                p { class: "text-muted-foreground text-xs leading-5", "{entry.why}" }
            }
            div { class: "flex flex-col gap-1.5",
                span { class: "text-xs font-medium", "Allow it" }
                Segments {
                    value: scope.name(),
                    segments: segments_of(),
                    on_value_change: change_scope,
                    label: "How long the permission lasts",
                    class: "w-full @sm:w-fit",
                }
                Fold { open: is_always, id: warning_id,
                    p { class: "text-warning-foreground flex items-start gap-1.5 pt-1 text-xs leading-5",
                        TriangleAlertIcon { class: "mt-0.5 size-3.5 shrink-0" }
                        "{agent_name} will run this command without asking, in this session and every next one, until you take it back in settings."
                    }
                }
            }
            div { class: "flex flex-wrap items-center gap-2",
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    onclick: move |_| on_allow.call(()),
                    class: allow_class,
                    "Allow"
                    Kbd { class: "ms-0.5", "Enter" }
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| on_deny.call(()),
                    class: deny_class,
                    "Deny"
                    Kbd { class: "ms-0.5", "Esc" }
                }
                span { id: keys_id, class: "sr-only", "Enter allows, Escape denies" }
            }
        }
    }
}

/// The scope picked for one request.
#[derive(Clone, Debug, PartialEq)]
struct PickedScope {
    entry_id: String,
    scope: ApprovalScope,
}

/// A new request starts from its own suggested scope, never from the last
/// one picked.
fn picked_of(entry: &PermissionEntry) -> PickedScope {
    let scope = entry.request.scope.unwrap_or(ApprovalScope::Once);
    let entry_id = entry.request.id.clone();
    PickedScope { entry_id, scope }
}

/// The scope `picked` holds while it belongs to `entry`, else the entry's
/// own suggested one.
fn scope_of(picked: &PickedScope, entry: &PermissionEntry) -> ApprovalScope {
    let is_for_entry = picked.entry_id == entry.request.id;
    if is_for_entry {
        return picked.scope;
    }
    picked_of(entry).scope
}

/// What the card shows: the request, or what became of it.
#[derive(Clone, Debug, PartialEq)]
struct CardFace {
    entry: PermissionEntry,
    result: Option<PermissionResult>,
}

fn swap_key_of(face: &CardFace) -> String {
    let id = &face.entry.request.id;
    if face.result.is_some() {
        return format!("{id}-result");
    }
    format!("{id}-ask")
}

fn face_content_of(
    face: CardFace,
    scope: ApprovalScope,
    pressed: Option<PermissionPress>,
    on_scope_change: Callback<ApprovalScope>,
    on_allow: Callback<()>,
    on_deny: Callback<()>,
) -> Element {
    if let Some(result) = face.result {
        return rsx! {
            ResultLine { entry: face.entry, result }
        };
    }
    rsx! {
        RequestBody {
            entry: face.entry,
            scope,
            pressed,
            on_scope_change,
            on_allow,
            on_deny,
        }
    }
}

/// One face of the card, fading in or out as the other takes its place.
#[component]
fn FaceRow(content: Element, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content}
        }
    }
}

/// A request to run an exact command, its risk and how long the permission
/// lasts. Once a decision is taken, the card resizes into one result line.
#[component]
pub fn PermissionRequestCard(
    entry: PermissionEntry,
    result: Option<PermissionResult>,
    on_decide: EventHandler<PermissionResult>,
    handle: PermissionRequestHandle,
    pressed: Option<PermissionPress>,
) -> Element {
    let mut picked = use_signal(|| picked_of(&entry));
    let scope = scope_of(&picked.read(), &entry);
    let entry_id = entry.request.id.clone();
    let change_scope = use_callback(move |next: ApprovalScope| {
        let entry_id = entry_id.clone();
        picked.set(PickedScope {
            entry_id,
            scope: next,
        });
    });
    let allow = use_callback(move |_: ()| {
        on_decide.call(PermissionResult {
            decision: PermissionDecision::Allowed,
            scope,
        });
    });
    let deny = use_callback(move |_: ()| {
        on_decide.call(PermissionResult {
            decision: PermissionDecision::Denied,
            scope,
        });
    });
    let mut kept = handle.actions;
    kept.set(Some(CardActions {
        pick_scope: change_scope,
        allow,
        deny,
    }));
    let face = CardFace { entry, result };
    let faces = use_swap(&face, swap_key_of);
    let rows = faces.rows();
    rsx! {
        div { class: "surface-raised overflow-hidden rounded-xl",
            AnimatedSize {
                for row in rows {
                    FaceRow {
                        key: "{row.key}",
                        content: face_content_of(row.item, scope, pressed, change_scope, allow, deny),
                        presence: row.presence,
                    }
                }
            }
        }
    }
}

const CODER: PermissionAgent = PermissionAgent {
    name: "Coder",
    series: SeriesSlot::Five,
};

fn request_of(id: &str, title: &str, risk: RiskLevel, command: &str) -> ApprovalRequest {
    ApprovalRequest {
        id: id.to_string(),
        title: title.to_string(),
        risk,
        status: ApprovalStatus::Pending,
        command: Some(command.to_string()),
        ..ApprovalRequest::default()
    }
}

fn requests() -> Vec<PermissionEntry> {
    vec![
        PermissionEntry {
            request: request_of(
                "diff",
                "See which files changed since the last commit",
                RiskLevel::Low,
                "git diff --stat",
            ),
            agent: CODER,
            tool: "shell",
            why: "It only reads the repository. Nothing is written or sent.",
        },
        PermissionEntry {
            request: request_of(
                "install",
                "Add a CSV parser to the project",
                RiskLevel::Medium,
                "npm install csv-parse@5.6.0",
            ),
            agent: CODER,
            tool: "shell",
            why: "It downloads code from the npm registry and changes package.json and the lockfile.",
        },
        PermissionEntry {
            request: request_of(
                "cache",
                "Clear the cache of old price pages",
                RiskLevel::High,
                "rm -rf ./tmp/cache",
            ),
            agent: CODER,
            tool: "shell",
            why: "It deletes 214 files that are not in git. They cannot be brought back.",
        },
    ]
}

const NEXT_REQUEST_MS: u64 = 1800;

/// A request that waits on a person is answered by the demonstration after
/// this long.
const DECIDE_AFTER_MS: u64 = 2200;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

fn announcement_of(entry: &PermissionEntry, result: Option<PermissionResult>) -> String {
    let command = command_of(entry);
    let Some(result) = result else {
        return format!("{} asks to run {command}", entry.agent.name);
    };
    let line = result_line_of(result.decision, result.scope, entry.agent.name);
    format!("{command}: {line}")
}

/// An agent asks to run an exact command with its risk, and the choice of
/// how long it lasts unfolds a warning before the card resizes into what
/// was allowed. The demonstration allows two requests and denies the third.
#[component]
pub fn Review02() -> Element {
    let entries = use_hook(requests);
    let count = entries.len();
    let last = count - 1;
    let mut index = use_signal(|| 0_usize);
    let mut result = use_signal(|| None::<PermissionResult>);
    let timeouts = use_timeouts();
    let (pressed, press) = use_press::<PermissionPress>();
    let card = use_permission_request_handle();
    let entry = entries[index()].clone();
    let decide = move |decided: PermissionResult| {
        let is_decided = result.peek().is_some();
        if is_decided {
            return;
        }
        result.set(Some(decided));
        let is_last = *index.peek() == last;
        if is_last {
            return;
        }
        let next = move || {
            result.set(None);
            index += 1;
        };
        timeouts.schedule(next, NEXT_REQUEST_MS);
    };
    let mut start_over = move || {
        timeouts.clear_all();
        result.set(None);
        index.set(0);
    };
    let next_after = (NEXT_REQUEST_MS + DECIDE_AFTER_MS) as f64;
    let steps = vec![
        AutoplayStep::new(1400.0, move || card.pick_scope(ApprovalScope::Session)),
        AutoplayStep::new(900.0, move || card.pick_scope(ApprovalScope::Always)),
        AutoplayStep::new(1800.0, move || card.pick_scope(ApprovalScope::Session)),
        AutoplayStep::new(800.0, move || press.call(PermissionPress::Allow)),
        AutoplayStep::new(PRESS_LEAD, move || card.allow()),
        AutoplayStep::new(next_after, move || press.call(PermissionPress::Allow)),
        AutoplayStep::new(PRESS_LEAD, move || card.allow()),
        AutoplayStep::new(next_after, move || press.call(PermissionPress::Deny)),
        AutoplayStep::new(PRESS_LEAD, move || card.deny()),
        AutoplayStep::new(1600.0, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(2600.0)
        .on_reset(start_over);
    let demo = use_autoplay(steps, options);
    let kept = use_kept_height();
    let is_last = index() == last;
    let is_decided = result().is_some();
    let is_finished = is_last && is_decided;
    let is_autoplaying = demo.is_autoplaying();
    let can_start_over = is_finished && !is_autoplaying;
    let position = index() + 1;
    let step_label = format!("Request {position} of {count}");
    let message = announcement_of(&entry, result());
    let announcement = spoken_unless(is_autoplaying, &message).to_string();
    rsx! {
        div {
            class: "flex min-h-[27rem] w-full max-w-[26rem] flex-col gap-2",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            ClockGate { is_active: demo.is_in_view(),
                PermissionRequestCard {
                    entry,
                    result: result(),
                    on_decide: decide,
                    handle: card,
                    pressed: pressed(),
                }
            }
            div { class: "flex h-7 items-center justify-between gap-2 px-1",
                span { class: "text-muted-foreground text-xs tabular-nums", "{step_label}" }
                if can_start_over {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| start_over(),
                        class: "text-muted-foreground",
                        RotateCcwIcon {}
                        "Start over"
                    }
                }
            }
            LiveRegion { message: announcement }
        }
    }
}
