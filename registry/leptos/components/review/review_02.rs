use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    CheckIcon, CircleAlertIcon, CircleXIcon, RotateCcwIcon, ShieldCheckIcon, TriangleAlertIcon,
};
use ndekoui_leptos::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::use_id;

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
#[derive(Clone, Copy)]
pub struct PermissionRequestHandle {
    actions: StoredValue<Option<CardActions>>,
}

impl Default for PermissionRequestHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
        }
    }
}

impl PermissionRequestHandle {
    /// Picks how long the permission lasts, as the segmented switch does.
    pub fn pick_scope(&self, scope: ApprovalScope) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.pick_scope.run(scope);
    }

    pub fn allow(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.allow.run(());
    }

    pub fn deny(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.deny.run(());
    }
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

fn risk_icon_of(risk: RiskLevel) -> AnyView {
    match risk {
        RiskLevel::Low => view! { <ShieldCheckIcon /> }.into_any(),
        RiskLevel::Medium => view! { <TriangleAlertIcon /> }.into_any(),
        RiskLevel::High => view! { <CircleAlertIcon /> }.into_any(),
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
fn ResultLine(entry: PermissionEntry, result: PermissionResult) -> impl IntoView {
    let is_allowed = result.decision == PermissionDecision::Allowed;
    let line = result_line_of(result.decision, result.scope, entry.agent.name);
    let command = command_of(&entry);
    view! {
        <div class="flex items-start gap-2.5 p-3.5 text-[13px]">
            <Show when=move || is_allowed>
                <CheckIcon class="text-success-foreground mt-0.5 size-4 shrink-0" />
            </Show>
            <Show when=move || !is_allowed>
                <CircleXIcon class="text-muted-foreground mt-0.5 size-4 shrink-0" />
            </Show>
            <p class="min-w-0 leading-5">
                <code class="bg-foreground/[0.05] rounded-sm px-1 py-0.5 font-mono text-xs break-all">
                    {command}
                </code>
                " "
                <span class="text-muted-foreground">{line}</span>
            </p>
        </div>
    }
}

/// The request itself: who asks, the exact command, its risk, how long the
/// permission lasts, and Allow or Deny. Enter on the card allows, Escape
/// anywhere in it denies.
#[component]
fn RequestBody(
    entry: PermissionEntry,
    scope: Signal<ApprovalScope>,
    pressed: Signal<Option<PermissionPress>>,
    on_scope_change: Callback<ApprovalScope>,
    on_allow: Callback<()>,
    on_deny: Callback<()>,
) -> impl IntoView {
    let title_id = use_id();
    let keys_id = use_id();
    let warning_id = use_id();
    let risk = entry.request.risk;
    let command = command_of(&entry);
    let chip_color = series_color_of(entry.agent.series);
    let agent_name = entry.agent.name;
    let is_always = Signal::derive(move || scope.get() == ApprovalScope::Always);
    let scope_name = Signal::derive(move || scope.get().name().to_string());
    let change_scope = Callback::new(move |name: String| {
        let next = scope_named(&name);
        on_scope_change.run(next);
    });
    let decide_from_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Escape" {
            event.prevent_default();
            on_deny.run(());
            return;
        }
        let is_on_card = event.target() == event.current_target();
        let is_enter = key == "Enter";
        if is_enter && is_on_card {
            event.prevent_default();
            on_allow.run(());
        }
    };
    let allow_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(PermissionPress::Allow);
        pressed_solid_of(is_pressed).to_string()
    });
    let deny_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(PermissionPress::Deny);
        pressed_quiet_of(is_pressed).to_string()
    });
    let allow = Callback::new(move |_: ev::MouseEvent| on_allow.run(()));
    let deny = Callback::new(move |_: ev::MouseEvent| on_deny.run(()));
    let labelled_by = title_id.clone();
    let described_by = keys_id.clone();
    view! {
        <div
            role="group"
            tabindex="0"
            aria-labelledby=labelled_by
            aria-describedby=described_by
            on:keydown=decide_from_keys
            class="focus-visible:ring-ring/25 @container flex flex-col gap-3 rounded-xl p-4 outline-none focus-visible:ring-[3px]"
        >
            <div class="flex flex-wrap items-center gap-2">
                <Chip color=chip_color.to_string()>{agent_name}</Chip>
                <span class="text-muted-foreground text-xs">
                    "wants to use " <span class="text-foreground font-mono">{entry.tool}</span>
                </span>
            </div>
            <p id=title_id class="text-sm font-medium text-balance">
                {entry.request.title.clone()}
            </p>
            <div class="bg-foreground/[0.04] flex items-start gap-2 rounded-lg py-2 ps-3 pe-1.5">
                <code class="min-w-0 flex-1 py-0.5 font-mono text-xs leading-5 break-all">
                    <span aria-hidden="true" class="text-muted-foreground select-none">
                        "$ "
                    </span>
                    {command.clone()}
                </code>
                <CopyButton text=command label="Copy the command" />
            </div>
            <div class="flex flex-col gap-1.5">
                <Badge variant=risk_variant_of(risk)>
                    {risk_icon_of(risk)}
                    {risk_label_of(risk)}
                </Badge>
                <p class="text-muted-foreground text-xs leading-5">{entry.why}</p>
            </div>
            <div class="flex flex-col gap-1.5">
                <span class="text-xs font-medium">"Allow it"</span>
                <Segments
                    value=scope_name
                    segments=segments_of()
                    on_value_change=change_scope
                    label="How long the permission lasts"
                    class="w-full @sm:w-fit"
                />
                <Fold open=is_always id=warning_id>
                    <p class="text-warning-foreground flex items-start gap-1.5 pt-1 text-xs leading-5">
                        <TriangleAlertIcon class="mt-0.5 size-3.5 shrink-0" />
                        {agent_name}
                        " will run this command without asking, in this session and every next one, until you take it back in settings."
                    </p>
                </Fold>
            </div>
            <div class="flex flex-wrap items-center gap-2">
                <Button r#type="button" size=ButtonSize::Sm on_click=allow class=allow_class>
                    "Allow"
                    <Kbd class="ms-0.5">"Enter"</Kbd>
                </Button>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    on_click=deny
                    class=deny_class
                >
                    "Deny"
                    <Kbd class="ms-0.5">"Esc"</Kbd>
                </Button>
                <span id=keys_id class="sr-only">
                    "Enter allows, Escape denies"
                </span>
            </div>
        </div>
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
    scope: Signal<ApprovalScope>,
    pressed: Signal<Option<PermissionPress>>,
    on_scope_change: Callback<ApprovalScope>,
    on_allow: Callback<()>,
    on_deny: Callback<()>,
) -> AnyView {
    if let Some(result) = face.result {
        return view! { <ResultLine entry=face.entry result=result /> }.into_any();
    }
    view! {
        <RequestBody
            entry=face.entry
            scope=scope
            pressed=pressed
            on_scope_change=on_scope_change
            on_allow=on_allow
            on_deny=on_deny
        />
    }
    .into_any()
}

/// One face of the card, fading in or out as the other takes its place.
#[component]
fn FaceRow(
    face: CardFace,
    presence: PresenceRow,
    scope: Signal<ApprovalScope>,
    pressed: Signal<Option<PermissionPress>>,
    on_scope_change: Callback<ApprovalScope>,
    on_allow: Callback<()>,
    on_deny: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    let content = face_content_of(face, scope, pressed, on_scope_change, on_allow, on_deny);
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            {content}
        </div>
    }
}

/// A request to run an exact command, its risk and how long the permission
/// lasts. Once a decision is taken, the card resizes into one result line.
#[component]
pub fn PermissionRequestCard(
    #[prop(into)] entry: Signal<PermissionEntry>,
    #[prop(into)] result: Signal<Option<PermissionResult>>,
    on_decide: Callback<PermissionResult>,
    handle: PermissionRequestHandle,
    #[prop(into)] pressed: Signal<Option<PermissionPress>>,
) -> impl IntoView {
    let picked = RwSignal::new(picked_of(&entry.get_untracked()));
    let scope = Signal::derive(move || {
        let current = entry.get();
        picked.with(|picked| scope_of(picked, &current))
    });
    let change_scope = Callback::new(move |next: ApprovalScope| {
        let entry_id = entry.with_untracked(|current| current.request.id.clone());
        picked.set(PickedScope {
            entry_id,
            scope: next,
        });
    });
    let allow = Callback::new(move |_: ()| {
        let scope = scope.get_untracked();
        on_decide.run(PermissionResult {
            decision: PermissionDecision::Allowed,
            scope,
        });
    });
    let deny = Callback::new(move |_: ()| {
        let scope = scope.get_untracked();
        on_decide.run(PermissionResult {
            decision: PermissionDecision::Denied,
            scope,
        });
    });
    handle.actions.set_value(Some(CardActions {
        pick_scope: change_scope,
        allow,
        deny,
    }));
    let face = Signal::derive(move || CardFace {
        entry: entry.get(),
        result: result.get(),
    });
    let faces = use_swap(face, swap_key_of);
    view! {
        <div class="surface-raised overflow-hidden rounded-xl">
            <AnimatedSize>
                <For each=move || faces.rows() key=|row| row.key.clone() let:row>
                    <FaceRow
                        face=row.item
                        presence=row.presence
                        scope=scope
                        pressed=pressed
                        on_scope_change=change_scope
                        on_allow=allow
                        on_deny=deny
                    />
                </For>
            </AnimatedSize>
        </div>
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
pub fn Review02() -> impl IntoView {
    let entries = StoredValue::new(requests());
    let count = entries.with_value(Vec::len);
    let last = count - 1;
    let index = RwSignal::new(0_usize);
    let result = RwSignal::new(None::<PermissionResult>);
    let timeouts = use_timeouts();
    let (pressed, press) = use_press::<PermissionPress>();
    let card = PermissionRequestHandle::default();
    let entry = Signal::derive(move || {
        let current = index.get();
        entries.with_value(|all| all[current].clone())
    });
    let decide = Callback::new(move |decided: PermissionResult| {
        let is_decided = result.get_untracked().is_some();
        if is_decided {
            return;
        }
        result.set(Some(decided));
        let is_last = index.get_untracked() == last;
        if is_last {
            return;
        }
        let next = move || {
            result.set(None);
            index.update(|current| *current += 1);
        };
        timeouts.schedule(next, NEXT_REQUEST_MS);
    });
    let start_over = move || {
        timeouts.clear_all();
        result.set(None);
        index.set(0);
    };
    let next_after = (NEXT_REQUEST_MS + DECIDE_AFTER_MS) as f64;
    let steps = vec![
        AutoplayStep::new(1400.0, move || card.pick_scope(ApprovalScope::Session)),
        AutoplayStep::new(900.0, move || card.pick_scope(ApprovalScope::Always)),
        AutoplayStep::new(1800.0, move || card.pick_scope(ApprovalScope::Session)),
        AutoplayStep::new(800.0, move || press.run(PermissionPress::Allow)),
        AutoplayStep::new(PRESS_LEAD, move || card.allow()),
        AutoplayStep::new(next_after, move || press.run(PermissionPress::Allow)),
        AutoplayStep::new(PRESS_LEAD, move || card.allow()),
        AutoplayStep::new(next_after, move || press.run(PermissionPress::Deny)),
        AutoplayStep::new(PRESS_LEAD, move || card.deny()),
        AutoplayStep::new(1600.0, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(2600.0)
        .on_reset(start_over);
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    let is_finished = move || {
        let is_last = index.get() == last;
        let is_decided = result.get().is_some();
        is_last && is_decided
    };
    let can_start_over = move || {
        let is_autoplaying = demo.is_autoplaying.get();
        is_finished() && !is_autoplaying
    };
    let step_label = move || {
        let position = index.get() + 1;
        format!("Request {position} of {count}")
    };
    let announcement = Signal::derive(move || {
        let message = entry.with(|current| announcement_of(current, result.get()));
        let is_autoplaying = demo.is_autoplaying.get();
        spoken_unless(is_autoplaying, &message).to_string()
    });
    let restart = Callback::new(move |_: ev::MouseEvent| start_over());
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[27rem] w-full max-w-[26rem] flex-col gap-2">
            <ClockGate is_active=demo.is_in_view>
                <PermissionRequestCard
                    entry=entry
                    result=result
                    on_decide=decide
                    handle=card
                    pressed=pressed
                />
            </ClockGate>
            <div class="flex h-7 items-center justify-between gap-2 px-1">
                <span class="text-muted-foreground text-xs tabular-nums">{step_label}</span>
                <Show when=can_start_over>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=restart
                        class="text-muted-foreground"
                    >
                        <RotateCcwIcon />
                        "Start over"
                    </Button>
                </Show>
            </div>
            <LiveRegion message=announcement />
        </div>
    }
}
