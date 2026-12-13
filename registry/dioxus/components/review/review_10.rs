use dioxus::prelude::*;
use ndekoui_dioxus::autoplay::{AutoplayOptions, use_autoplay};
use ndekoui_dioxus::icons::{
    CircleCheckIcon, GlobeIcon, HandIcon, Icon, IconProps, LockIcon, MousePointerClickIcon,
    MousePointerIcon, PauseIcon, PlayIcon, TriangleAlertIcon, TypeIcon,
};
use ndekoui_dioxus::json::JsonValue;
use ndekoui_dioxus::motion::{
    CubicBezier, EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    TravelGroup, use_entering_presence_list, use_presence, use_presence_list, use_row_presence,
    use_swap, use_travel, use_travel_group,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::hooks::use_agent_run::{RunScriptOptions, RunScriptStep, use_run_script};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::agent_run::{
    ApprovalDecision, ApprovalRequest, ApprovalStatus, CallStatus, RiskLevel, RunEvent, RunOutcome,
    RunSnapshot, RunStatus, SeriesSlot, ToolCall, ToolCallPatch, pending_approvals_of,
    series_color_of,
};
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::media_clock::{format_clock, spoken_clock_of};
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, rise_presence_of};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chip::Chip;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::slider::Slider;
/// A page of the booking site the agent drives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Screen {
    Search,
    Results,
    Details,
    Checkout,
    Confirmed,
}

/// What the browser shows: its screen and what the search form holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page {
    pub screen: Screen,
    pub destination: &'static str,
    pub dates: &'static str,
}

/// What the agent does to the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    Navigate,
    Click,
    Type,
}

/// One step the agent takes in the browser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BrowserAction {
    pub id: &'static str,
    pub kind: ActionKind,
    pub label: &'static str,
    /// The element the pointer goes to; the address bar when it only loads a page.
    pub target: &'static str,
    pub page_after: Page,
    pub is_risky: bool,
}

/// Who drives the browser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Agent,
    Paused,
    You,
}

/// Where the agent points, clicks and waits on the page.
#[derive(Clone, Debug, PartialEq)]
struct Frame {
    pointer_target: &'static str,
    ripple_target: Option<&'static str>,
    ripple_key: String,
    is_pointer_shown: bool,
    risky_target: Option<&'static str>,
}

const AGENT_NAME: &str = "Researcher";

const AGENT_SERIES: SeriesSlot = SeriesSlot::Two;

const ADDRESS_TARGET: &str = "address";

const BLANK_PAGE: Page = Page {
    screen: Screen::Search,
    destination: "",
    dates: "",
};

const LISBON_PAGE: Page = Page {
    screen: Screen::Search,
    destination: "Lisbon",
    dates: "",
};

const DATED_PAGE: Page = Page {
    screen: Screen::Search,
    destination: "Lisbon",
    dates: "12 to 14 Dec",
};

/// The search, once sent, on another screen.
const fn sent_page(screen: Screen) -> Page {
    Page {
        screen,
        destination: "Lisbon",
        dates: "12 to 14 Dec",
    }
}

const ACTIONS: &[BrowserAction] = &[
    BrowserAction {
        id: "open",
        kind: ActionKind::Navigate,
        label: "Open lakeline-stays.example",
        target: ADDRESS_TARGET,
        page_after: BLANK_PAGE,
        is_risky: false,
    },
    BrowserAction {
        id: "destination",
        kind: ActionKind::Type,
        label: "Type “Lisbon” as the destination",
        target: "destination",
        page_after: LISBON_PAGE,
        is_risky: false,
    },
    BrowserAction {
        id: "dates",
        kind: ActionKind::Click,
        label: "Pick 12 to 14 December",
        target: "dates",
        page_after: DATED_PAGE,
        is_risky: false,
    },
    BrowserAction {
        id: "search",
        kind: ActionKind::Click,
        label: "Click Search",
        target: "search",
        page_after: sent_page(Screen::Results),
        is_risky: false,
    },
    BrowserAction {
        id: "alfama",
        kind: ActionKind::Click,
        label: "Open Casa Alfama",
        target: "alfama",
        page_after: sent_page(Screen::Details),
        is_risky: false,
    },
    BrowserAction {
        id: "book",
        kind: ActionKind::Click,
        label: "Click Book 2 nights",
        target: "book",
        page_after: sent_page(Screen::Checkout),
        is_risky: false,
    },
    BrowserAction {
        id: PAY_ID,
        kind: ActionKind::Click,
        label: "Pay 312.00 EUR",
        target: PAY_ID,
        page_after: sent_page(Screen::Confirmed),
        is_risky: true,
    },
    BrowserAction {
        id: "reference",
        kind: ActionKind::Navigate,
        label: "Read the booking reference",
        target: "reference",
        page_after: sent_page(Screen::Confirmed),
        is_risky: false,
    },
];

const PAY_ID: &str = "pay";

const APPROVAL_ID: &str = "pay-approval";

const MOVE_MS: u64 = 650;

const SETTLE_MS: u64 = 550;

/// A click lands first; the page it opens follows, so the ripple shows on the page where it happened.
const LOAD_MS: u64 = 380;

const LOADED_KEY: &str = "isLoaded";

const SITE_FIELD: &str = "bg-card hairline-ring ring-foreground/12 flex h-7 w-full items-center rounded-md px-2 text-[11px]";

const SITE_BUTTON: &str = "bg-primary text-primary-foreground flex h-7 items-center justify-center rounded-full px-3 text-[11px] font-medium";

const TARGET: &str = "relative inline-flex rounded-md transition-shadow duration-200";

const RISKY_RING: &str = "ring-warning/60 ring-offset-card ring-2 ring-offset-2";

const POINTER: &str = "pointer-events-none absolute top-1/2 left-1/2 z-20 flex items-start gap-0.5";

const RIPPLE_CLASS: &str = "bg-primary/35 pointer-events-none absolute top-1/2 left-1/2 z-10 -ms-3 -mt-3 size-6 rounded-full";

const LOG_ROW: &str = "focus-visible:ring-ring/25 flex min-h-9 w-full cursor-pointer items-center gap-2 rounded-md px-2 py-1 text-start text-xs transition-colors duration-150 outline-none focus-visible:ring-[3px]";

/// A stay on the results screen.
struct Stay {
    id: &'static str,
    name: &'static str,
    note: &'static str,
    price: &'static str,
}

const STAYS: &[Stay] = &[
    Stay {
        id: "alfama",
        name: "Casa Alfama",
        note: "Old town, 4.8",
        price: "156",
    },
    Stay {
        id: "tejo",
        name: "Rio Tejo Rooms",
        note: "Riverside, 4.5",
        price: "132",
    },
    Stay {
        id: "miradouro",
        name: "Miradouro House",
        note: "Viewpoint, 4.7",
        price: "171",
    },
];

/// The pointer's fade, as `{ opacity: { duration: 0.2 } }`.
const POINTER_FADE: Transition = Transition::tween(0.2, EASE_IN_OUT);

const RIPPLE_END: Target = Target {
    opacity: Some(0.0),
    scale: Some(2.6),
    ..Target::NONE
};

/// A click's ring spreads and fades; React drops it without an exit.
const RIPPLE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.6),
        scale: Some(0.4),
        ..Target::NONE
    },
    animate: RIPPLE_END,
    exit: RIPPLE_END,
    transition: Transition::tween(0.6, EASE_OUT_STRONG),
    delay: 0.0,
    exit_transition: Transition::Instant,
    exit_delay: 0.0,
};

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const RIPPLE_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.5),
        ..Target::NONE
    },
    animate: FADED,
    exit: FADED,
    transition: Transition::tween(0.5, EASE_IN_OUT),
    delay: 0.0,
    exit_transition: Transition::Instant,
    exit_delay: 0.0,
};

const BLURRED: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const SCREEN_SWAP: PresenceMotion = PresenceMotion {
    initial: BLURRED,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: BLURRED,
    transition: Transition::tween(0.2, EASE_OUT_STRONG),
    delay: 0.0,
    exit_transition: Transition::tween(0.2, EASE_OUT_STRONG),
    exit_delay: 0.0,
};

const SCREEN_FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: SHOWN,
    exit: FADED,
    transition: Transition::tween(0.15, EASE_IN_OUT),
    delay: 0.0,
    exit_transition: Transition::tween(0.15, EASE_IN_OUT),
    exit_delay: 0.0,
};

const SHRUNK: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.95),
    ..Target::NONE
};

/// The paused chip and Back to live pop in and out.
const POP: PresenceMotion = PresenceMotion {
    initial: SHRUNK,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: SHRUNK,
    transition: Transition::tween(0.15, EASE_IN_OUT),
    delay: 0.0,
    exit_transition: Transition::tween(0.15, EASE_IN_OUT),
    exit_delay: 0.0,
};

/// Motion's default opacity tween, which the approval card's fade takes.
const OPACITY_DEFAULT: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const APPROVAL_FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: SHOWN,
    exit: FADED,
    transition: OPACITY_DEFAULT,
    delay: 0.0,
    exit_transition: OPACITY_DEFAULT,
    exit_delay: 0.0,
};

fn tool_of(kind: ActionKind) -> &'static str {
    match kind {
        ActionKind::Navigate => "navigate",
        ActionKind::Click => "click",
        ActionKind::Type => "type",
    }
}

fn kind_icon_of(kind: ActionKind) -> Icon {
    match kind {
        ActionKind::Navigate => GlobeIcon,
        ActionKind::Click => MousePointerClickIcon,
        ActionKind::Type => TypeIcon,
    }
}

fn address_of(screen: Screen) -> &'static str {
    match screen {
        Screen::Search => "lakeline-stays.example/search",
        Screen::Results => "lakeline-stays.example/lisbon",
        Screen::Details => "lakeline-stays.example/stay/casa-alfama",
        Screen::Checkout => "lakeline-stays.example/checkout",
        Screen::Confirmed => "lakeline-stays.example/booked",
    }
}

fn screen_targets_of(screen: Screen) -> &'static [&'static str] {
    match screen {
        Screen::Search => &["search-title", "destination", "dates", "search"],
        Screen::Results => &["results-title", "alfama", "tejo", "miradouro"],
        Screen::Details => &["details-title", "book"],
        Screen::Checkout => &["checkout-title", PAY_ID],
        Screen::Confirmed => &["confirmed-title", "reference"],
    }
}

fn target_of(action: Option<&BrowserAction>) -> &'static str {
    let Some(action) = action else {
        return ADDRESS_TARGET;
    };
    action.target
}

/// Once a click has opened the next page, its element is gone: the pointer rests on the new page's title.
fn pointer_target_of(action: Option<&BrowserAction>, page: Page) -> &'static str {
    let targets = screen_targets_of(page.screen);
    let target = target_of(action);
    let is_address = target == ADDRESS_TARGET;
    let is_on_page = targets.contains(&target);
    let is_present = is_address || is_on_page;
    if is_present {
        return target;
    }
    targets[0]
}

fn pointer_opacity_of(is_shown: bool) -> u8 {
    if is_shown {
        return 1;
    }
    0
}

fn pointer_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    Transition::spring(0.6, 0.15)
}

/// The pointer's opacity, with its fade once the page is live, as motion
/// draws the first `animate` still and animates a changed one.
fn pointer_style_of(is_shown: bool, is_live: bool, should_reduce_motion: bool) -> String {
    let opacity = pointer_opacity_of(is_shown);
    let still = format!("opacity:{opacity}");
    let is_still = !is_live || should_reduce_motion;
    if is_still {
        return still;
    }
    let timing = POINTER_FADE.css_timing();
    let fade = timing.transition("opacity");
    format!("{still};transition:{fade}")
}

fn ripple_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return RIPPLE_FADE;
    }
    RIPPLE
}

fn risky_ring_of(is_risky: bool) -> &'static str {
    if is_risky {
        return RISKY_RING;
    }
    ""
}

fn target_class_of(is_risky: bool, class: &str) -> String {
    let ring = risky_ring_of(is_risky);
    cn(&[TARGET, ring, class])
}

/// The ripple of the target `id`, keyed by the click that made it.
fn ripple_keys_of(frame: &Frame, id: &str) -> Vec<String> {
    let is_rippling = frame.ripple_target == Some(id);
    if !is_rippling {
        return Vec::new();
    }
    vec![frame.ripple_key.clone()]
}

fn screen_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return SCREEN_FADE;
    }
    SCREEN_SWAP
}

fn action_of(id: &str) -> Option<&'static BrowserAction> {
    ACTIONS.iter().find(|action| action.id == id)
}

fn loaded_output(has_loaded: bool) -> JsonValue {
    JsonValue::object([(LOADED_KEY, has_loaded.into())])
}

fn start_event(action: &BrowserAction, status: CallStatus) -> RunEvent {
    let target = JsonValue::from(action.target);
    let call = ToolCall {
        id: action.id.to_string(),
        tool: tool_of(action.kind).to_string(),
        label: action.label.to_string(),
        status,
        input: Some(vec![("target".to_string(), target)]),
        output: Some(loaded_output(false)),
        ..ToolCall::default()
    };
    RunEvent::CallStarted(call)
}

fn status_event(id: &str, status: CallStatus) -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(status),
        ..ToolCallPatch::default()
    };
    RunEvent::CallUpdated {
        id: id.to_string(),
        patch,
    }
}

fn loaded_event(action: &BrowserAction) -> RunEvent {
    let patch = ToolCallPatch {
        output: Some(loaded_output(true)),
        ..ToolCallPatch::default()
    };
    RunEvent::CallUpdated {
        id: action.id.to_string(),
        patch,
    }
}

fn approval_event() -> RunEvent {
    let approval = ApprovalRequest {
        id: APPROVAL_ID.to_string(),
        title: "Pay 312.00 EUR to Lakeline Stays".to_string(),
        risk: RiskLevel::High,
        status: ApprovalStatus::Pending,
        ..ApprovalRequest::default()
    };
    RunEvent::ApprovalRequested(approval)
}

fn resolved_event(decision: ApprovalDecision) -> RunEvent {
    RunEvent::ApprovalResolved {
        id: APPROVAL_ID.to_string(),
        decision,
        scope: None,
    }
}

fn denied_pay_event() -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(CallStatus::Failed),
        error: Some("Denied by you".to_string()),
        ..ToolCallPatch::default()
    };
    RunEvent::CallUpdated {
        id: PAY_ID.to_string(),
        patch,
    }
}

fn step(after: u64, event: RunEvent) -> RunScriptStep {
    RunScriptStep { after, event }
}

/// The risky step waits: the script holds on the pending approval until a person answers it.
fn script() -> Vec<RunScriptStep> {
    let mut steps = vec![step(500, RunEvent::RunStarted { title: None })];
    for action in ACTIONS {
        if action.is_risky {
            steps.push(step(SETTLE_MS, start_event(action, CallStatus::Waiting)));
            steps.push(step(MOVE_MS, approval_event()));
            steps.push(step(200, status_event(action.id, CallStatus::Running)));
        }
        if !action.is_risky {
            steps.push(step(SETTLE_MS, start_event(action, CallStatus::Running)));
        }
        steps.push(step(MOVE_MS, status_event(action.id, CallStatus::Done)));
        steps.push(step(LOAD_MS, loaded_event(action)));
    }
    steps.push(step(0, RunEvent::RunFinished(RunOutcome::Done)));
    steps
}

fn initial_run() -> RunSnapshot {
    RunSnapshot {
        id: "browser".to_string(),
        title: "Book a stay in Lisbon".to_string(),
        ..RunSnapshot::default()
    }
}

fn is_loaded(call: &ToolCall) -> bool {
    let Some(JsonValue::Object(members)) = &call.output else {
        return false;
    };
    let found = members.iter().find(|(key, _)| key == LOADED_KEY);
    matches!(found, Some((_, JsonValue::Bool(true))))
}

fn page_before(index: i64) -> Page {
    let previous = usize::try_from(index - 1);
    let Ok(previous) = previous else {
        return BLANK_PAGE;
    };
    let Some(action) = ACTIONS.get(previous) else {
        return BLANK_PAGE;
    };
    action.page_after
}

fn live_page_of(calls: &[ToolCall]) -> Page {
    let mut loaded = calls.iter().filter(|call| is_loaded(call));
    let Some(last) = loaded.next_back() else {
        return BLANK_PAGE;
    };
    let Some(action) = action_of(&last.id) else {
        return BLANK_PAGE;
    };
    action.page_after
}

fn is_done_click(call: &ToolCall) -> bool {
    let is_done = call.status == CallStatus::Done;
    let is_click = call.tool == tool_of(ActionKind::Click);
    is_done && is_click
}

fn last_click_of(calls: &[ToolCall]) -> Option<&ToolCall> {
    let mut clicks = calls.iter().filter(|call| is_done_click(call));
    clicks.next_back()
}

fn offset_of(run_start: Option<f64>, call: &ToolCall) -> f64 {
    let run_start = run_start.unwrap_or_default();
    let call_start = call.started_at.unwrap_or(run_start);
    call_start - run_start
}

fn row_tone_of(is_viewed: bool) -> &'static str {
    if is_viewed {
        return "bg-primary/[0.07]";
    }
    "hover:bg-foreground/[0.03]"
}

fn current_of(is_viewed: bool) -> Option<&'static str> {
    if is_viewed {
        return Some("step");
    }
    None
}

fn kind_of_call(id: &str) -> ActionKind {
    let Some(action) = action_of(id) else {
        return ActionKind::Click;
    };
    action.kind
}

fn step_text_of(index: i64, total: usize) -> String {
    let position = index + 1;
    format!("Step {position} of {total}")
}

fn has_pending_approval(run: &RunSnapshot) -> bool {
    let pending = pending_approvals_of(run);
    !pending.is_empty()
}

fn announcement_of(run: &RunSnapshot, control: Control, is_denied: bool) -> String {
    if is_denied {
        return "Payment denied. The agent stopped".to_string();
    }
    if control == Control::You {
        return "You have control of the browser".to_string();
    }
    if control == Control::Paused {
        return "The agent is paused".to_string();
    }
    let is_pending = has_pending_approval(run);
    if is_pending {
        return "The agent waits for your approval to pay 312.00 EUR".to_string();
    }
    let Some(last) = run.calls.last() else {
        return String::new();
    };
    if run.status == RunStatus::Done {
        return "Booking done".to_string();
    }
    format!("{AGENT_NAME}: {}", last.label)
}

fn is_free_of(is_held: bool, is_denied: bool) -> bool {
    let is_unheld = !is_held;
    let is_open = !is_denied;
    is_unheld && is_open
}

/// The index of the last call, -1 before the first.
fn last_index_of(calls: &[ToolCall]) -> i64 {
    let count = i64::try_from(calls.len()).unwrap_or_default();
    count - 1
}

fn call_at(calls: &[ToolCall], index: i64) -> Option<&ToolCall> {
    let position = usize::try_from(index).ok()?;
    calls.get(position)
}

fn index_of(calls: &[ToolCall], id: &str) -> i64 {
    let position = calls.iter().position(|call| call.id == id);
    let Some(position) = position else {
        return -1;
    };
    i64::try_from(position).unwrap_or_default()
}

/// Whether a row of the log is the viewed one; a leaving row has no index.
fn is_viewed_of(index: i64, viewed_index: i64) -> bool {
    let is_listed = index >= 0;
    let is_same = index == viewed_index;
    is_listed && is_same
}

fn shown_page_of(is_viewing_past: bool, shown_index: i64, calls: &[ToolCall]) -> Page {
    if is_viewing_past {
        return page_before(shown_index);
    }
    live_page_of(calls)
}

fn ripple_target_of(is_viewing_past: bool, last_click: Option<&ToolCall>) -> Option<&'static str> {
    if is_viewing_past {
        return None;
    }
    let click = last_click?;
    let action = action_of(&click.id)?;
    Some(action.target)
}

fn ripple_key_of(last_click: Option<&ToolCall>) -> String {
    let Some(click) = last_click else {
        return String::new();
    };
    click.id.clone()
}

fn risky_target_of(is_waiting: bool) -> Option<&'static str> {
    if is_waiting {
        return Some(PAY_ID);
    }
    None
}

fn frame_of(
    calls: &[ToolCall],
    shown_index: i64,
    page: Page,
    is_viewing_past: bool,
    is_waiting: bool,
    is_yours: bool,
) -> Frame {
    let shown_call = call_at(calls, shown_index);
    let shown_action = shown_call.and_then(|call| action_of(&call.id));
    let last_click = last_click_of(calls);
    Frame {
        pointer_target: pointer_target_of(shown_action, page),
        ripple_target: ripple_target_of(is_viewing_past, last_click),
        ripple_key: ripple_key_of(last_click),
        is_pointer_shown: !is_yours,
        risky_target: risky_target_of(is_waiting),
    }
}

/// The step a slider value names.
fn slider_value_of(values: &[f64]) -> i64 {
    let first = values.first();
    let value = first.copied().unwrap_or_default();
    value as i64
}

fn slider_position_of(shown_index: i64) -> f64 {
    let position = shown_index.max(0);
    position as f64
}

fn slider_max_of(live_index: i64) -> f64 {
    let max = live_index.max(1);
    max as f64
}

/// The index to view: none when it is the live one.
fn viewed_index_of(index: i64, live_index: i64) -> Option<i64> {
    if index == live_index {
        return None;
    }
    Some(index)
}

fn pause_toggle_of(control: Control) -> Control {
    if control == Control::Paused {
        return Control::Agent;
    }
    Control::Paused
}

fn take_over_toggle_of(control: Control) -> Control {
    if control == Control::You {
        return Control::Agent;
    }
    Control::You
}

fn pause_label_of(control: Control) -> &'static str {
    if control == Control::Paused {
        return "Resume";
    }
    "Pause"
}

fn take_over_label_of(control: Control) -> &'static str {
    if control == Control::You {
        return "Hand back";
    }
    "Take over"
}

fn aria_step_text_of(value: f64) -> String {
    let index = value as i64;
    step_text_of(index, ACTIONS.len())
}

/// The agent's pointer and its name, travelling from target to target as a
/// `layoutId` does.
#[component]
fn NamedPointer(pointer: TravelGroup, is_shown: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let transition = pointer_transition_of(reduce);
    let travel = use_travel(pointer, transition);
    let mut is_live = use_signal(|| false);
    // Effects run after mount, and never on the server.
    use_effect(move || is_live.set(true));
    let style = pointer_style_of(is_shown, is_live(), reduce);
    let color = series_color_of(AGENT_SERIES);
    rsx! {
        span {
            "aria-hidden": "true",
            class: POINTER,
            style: "{style}",
            "data-ndekoui-travel": travel.mark(),
            onmounted: move |event| travel.on_mounted(event),
            MousePointerIcon {
                class: "size-4 drop-shadow-[0_1px_1px_rgb(0_0_0/0.25)]",
                stroke_width: 2.25,
                style: "color:{color}",
            }
            Chip { color, class: "mt-3 h-4 px-1 text-[10px]", "{AGENT_NAME}" }
        }
    }
}

/// The ring a click leaves where it landed.
#[component]
fn Ripple(presence: PresenceRow) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = ripple_motion_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            "aria-hidden": "true",
            class: RIPPLE_CLASS,
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
        }
    }
}

/// An element the agent can point at: the pointer lives inside its current
/// target and glides to the next.
#[component]
fn Pointable(
    id: &'static str,
    frame: Frame,
    pointer: TravelGroup,
    #[props(default)] class: &'static str,
    children: Element,
) -> Element {
    let is_pointed = frame.pointer_target == id;
    let is_risky = frame.risky_target == Some(id);
    let ripples = ripple_keys_of(&frame, id);
    let ripple_rows = use_entering_presence_list(&ripples, String::clone, PresenceMode::Sync);
    let classes = target_class_of(is_risky, class);
    rsx! {
        span { class: classes,
            {children}
            for row in ripple_rows.rows() {
                Ripple { key: "{row.key}", presence: row.presence }
            }
            if is_pointed {
                NamedPointer { pointer, is_shown: frame.is_pointer_shown }
            }
        }
    }
}

/// A form field's value, or its placeholder while it is empty.
#[component]
fn FieldValue(value: &'static str, placeholder: &'static str) -> Element {
    if value.is_empty() {
        return rsx! {
            span { class: "text-muted-foreground", "{placeholder}" }
        };
    }
    rsx! {
        span { class: "transition-opacity duration-300 starting:opacity-0", "{value}" }
    }
}

#[component]
fn SearchScreen(page: Page, frame: Frame, pointer: TravelGroup) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2.5",
            Pointable {
                id: "search-title",
                frame: frame.clone(),
                pointer,
                class: "self-start",
                p { class: "text-[13px] font-semibold", "Find a stay" }
            }
            Pointable {
                id: "destination",
                frame: frame.clone(),
                pointer,
                class: "w-full",
                span { class: SITE_FIELD,
                    FieldValue { value: page.destination, placeholder: "Where to?" }
                }
            }
            div { class: "grid grid-cols-2 gap-2",
                Pointable {
                    id: "dates",
                    frame: frame.clone(),
                    pointer,
                    class: "w-full",
                    span { class: SITE_FIELD,
                        FieldValue { value: page.dates, placeholder: "Dates" }
                    }
                }
                span { class: SITE_FIELD, "2 guests" }
            }
            Pointable {
                id: "search",
                frame,
                pointer,
                class: "self-start",
                span { class: SITE_BUTTON, "Search" }
            }
        }
    }
}

#[component]
fn ResultsScreen(frame: Frame, pointer: TravelGroup) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            Pointable {
                id: "results-title",
                frame: frame.clone(),
                pointer,
                class: "self-start",
                p { class: "text-[13px] font-semibold", "3 stays in Lisbon" }
            }
            ul { class: "flex flex-col gap-1.5",
                for stay in STAYS.iter() {
                    li {
                        key: "{stay.id}",
                        class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex items-center gap-2 rounded-md p-2 text-[11px]",
                        span { class: "bg-foreground/10 size-8 shrink-0 rounded-[5px]" }
                        span { class: "flex min-w-0 flex-1 flex-col",
                            span { class: "truncate font-medium", "{stay.name}" }
                            span { class: "text-muted-foreground truncate", "{stay.note}" }
                        }
                        span { class: "shrink-0 tabular-nums", "{stay.price} EUR" }
                        Pointable { id: stay.id, frame: frame.clone(), pointer,
                            span { class: "hairline-ring ring-foreground/15 bg-card flex h-6 items-center rounded-full px-2 text-[11px]",
                                "View"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DetailsScreen(frame: Frame, pointer: TravelGroup) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2.5",
            span { class: "bg-foreground/10 h-16 w-full rounded-md" }
            div { class: "flex items-baseline justify-between gap-2",
                Pointable { id: "details-title", frame: frame.clone(), pointer,
                    p { class: "text-[13px] font-semibold", "Casa Alfama" }
                }
                span { class: "text-muted-foreground text-[11px]", "Old town, 4.8" }
            }
            dl { class: "grid grid-cols-[1fr_auto] gap-y-1 text-[11px] tabular-nums",
                dt { class: "text-muted-foreground", "12 to 14 Dec, 2 nights" }
                dd { "2 × 156.00 EUR" }
                dt { class: "font-medium", "Total" }
                dd { class: "font-medium", "312.00 EUR" }
            }
            Pointable {
                id: "book",
                frame,
                pointer,
                class: "self-start",
                span { class: SITE_BUTTON, "Book 2 nights" }
            }
        }
    }
}

#[component]
fn CheckoutScreen(frame: Frame, pointer: TravelGroup) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2.5",
            Pointable {
                id: "checkout-title",
                frame: frame.clone(),
                pointer,
                class: "self-start",
                p { class: "text-[13px] font-semibold", "Confirm and pay" }
            }
            dl { class: "grid grid-cols-[1fr_auto] gap-y-1 text-[11px] tabular-nums",
                dt { class: "text-muted-foreground", "Guest" }
                dd { "Dana Reyes" }
                dt { class: "text-muted-foreground", "Card" }
                dd { "ending 4417" }
                dt { class: "font-medium", "Total" }
                dd { class: "font-medium", "312.00 EUR" }
            }
            Pointable {
                id: PAY_ID,
                frame,
                pointer,
                class: "self-start",
                span { class: SITE_BUTTON, "Pay 312.00 EUR" }
            }
        }
    }
}

#[component]
fn ConfirmedScreen(frame: Frame, pointer: TravelGroup) -> Element {
    rsx! {
        div { class: "flex flex-col items-center gap-2 py-3 text-center",
            CircleCheckIcon { class: "text-success-foreground size-6" }
            Pointable { id: "confirmed-title", frame: frame.clone(), pointer,
                p { class: "text-[13px] font-semibold", "Booked" }
            }
            p { class: "text-muted-foreground text-[11px]", "Casa Alfama, 12 to 14 Dec, 312.00 EUR" }
            Pointable { id: "reference", frame, pointer,
                span { class: "bg-foreground/[0.05] rounded-md px-2 py-1 font-mono text-[11px]",
                    "LKL-48213"
                }
            }
        }
    }
}

/// The screen a row of the swap draws.
fn screen_view(screen: Screen, page: Page, frame: Frame, pointer: TravelGroup) -> Element {
    match screen {
        Screen::Results => rsx! {
            ResultsScreen { frame, pointer }
        },
        Screen::Details => rsx! {
            DetailsScreen { frame, pointer }
        },
        Screen::Checkout => rsx! {
            CheckoutScreen { frame, pointer }
        },
        Screen::Confirmed => rsx! {
            ConfirmedScreen { frame, pointer }
        },
        Screen::Search => rsx! {
            SearchScreen { page, frame, pointer }
        },
    }
}

/// One screen of the swap, entering, at rest or leaving.
#[component]
fn ScreenRow(
    screen: Screen,
    page: Page,
    frame: Frame,
    pointer: TravelGroup,
    presence: PresenceRow,
    motion: PresenceMotion,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {screen_view(screen, page, frame, pointer)}
        }
    }
}

/// The browser: its address bar, an optional banner, and the page, which
/// swaps screens as the agent moves through the site.
#[component]
fn BrowserFrame(
    page: Page,
    frame: Frame,
    pointer: TravelGroup,
    is_paused: bool,
    banner: Element,
    overlay: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let screen_motion = screen_motion_of(should_reduce_motion());
    let paused = use_presence(is_paused, POP);
    let screens = use_swap(&page, |shown: &Page| shown.screen);
    let address = address_of(page.screen);
    rsx! {
        div { class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] relative flex flex-col overflow-hidden rounded-lg",
            div { class: "flex h-9 items-center gap-2 px-2.5",
                Pointable {
                    id: ADDRESS_TARGET,
                    frame: frame.clone(),
                    pointer,
                    class: "min-w-0 flex-1",
                    span { class: "bg-card hairline-ring ring-foreground/10 flex h-6 w-full min-w-0 items-center gap-1.5 rounded-full px-2 text-[11px]",
                        LockIcon { class: "text-muted-foreground size-3 shrink-0" }
                        CompanyMark {
                            seed: "Lakeline Stays",
                            size: CompanyMarkSize::Sm,
                            class: "rounded-full",
                        }
                        span { class: "text-muted-foreground min-w-0 truncate", "{address}" }
                    }
                }
                if paused.is_mounted() {
                    span {
                        class: "flex shrink-0",
                        style: paused.style(),
                        "data-ndekoui-presence": paused.mark(),
                        onmounted: move |event| paused.on_mounted(event),
                        Chip { color: "var(--muted-foreground)",
                            PauseIcon {}
                            "Paused"
                        }
                    }
                }
            }
            {banner}
            div { class: "bg-card relative m-1.5 mt-0 min-h-56 rounded-md p-3",
                for row in screens.rows() {
                    ScreenRow {
                        key: "{row.key:?}",
                        screen: row.key,
                        page: row.item,
                        frame: frame.clone(),
                        pointer,
                        presence: row.presence,
                        motion: screen_motion,
                    }
                }
                {overlay}
            }
        }
    }
}

/// The card that asks a person to allow the payment.
#[component]
fn ApprovalCard(on_allow: EventHandler<()>, on_deny: EventHandler<()>) -> Element {
    rsx! {
        div {
            role: "alertdialog",
            "aria-label": "Approve the payment",
            class: "surface-raised absolute inset-x-2 bottom-2 z-30 flex flex-col gap-2.5 rounded-xl p-3",
            p { class: "flex items-start gap-2 text-xs leading-5",
                TriangleAlertIcon { class: "text-warning-foreground mt-0.5 size-3.5 shrink-0" }
                span {
                    span { class: "font-medium", "{AGENT_NAME}" }
                    " wants to pay 312.00 EUR to Lakeline Stays with the card ending 4417."
                }
            }
            span { class: "flex items-center gap-2",
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    onclick: move |_| on_allow.call(()),
                    "Allow payment"
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| on_deny.call(()),
                    "Deny"
                }
            }
        }
    }
}

/// The approval card, fading over the page while the payment waits.
#[component]
fn ApprovalOverlay(
    is_shown: bool,
    on_allow: EventHandler<()>,
    on_deny: EventHandler<()>,
) -> Element {
    let presence = use_presence(is_shown, APPROVAL_FADE);
    rsx! {
        if presence.is_mounted() {
            div {
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                ApprovalCard { on_allow, on_deny }
            }
        }
    }
}

/// One action of the log: when it started, what it did and how it went.
#[component]
fn ActionRow(
    call: ToolCall,
    offset: f64,
    index: i64,
    is_viewed: bool,
    on_view: EventHandler<i64>,
    presence: PresenceRow,
    motion: PresenceMotion,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let kind = kind_of_call(&call.id);
    let icon = kind_icon_of(kind);
    let glyph = icon(IconProps {
        class: Some("text-muted-foreground size-3.5 shrink-0".to_string()),
        ..IconProps::default()
    });
    let tone = row_tone_of(is_viewed);
    let classes = cn(&[LOG_ROW, tone]);
    let aria_current = current_of(is_viewed);
    let clock = format_clock(offset);
    let spoken = spoken_clock_of(offset);
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            button {
                r#type: "button",
                "aria-current": aria_current,
                onclick: move |_| on_view.call(index),
                class: classes,
                span { class: "text-muted-foreground w-8 shrink-0 tabular-nums",
                    span { "aria-hidden": "true", "{clock}" }
                    span { class: "sr-only", "{spoken}" }
                }
                {glyph}
                span { class: "min-w-0 flex-1 truncate", "{call.label}" }
                CallStatusMark { status: call.status }
            }
        }
    }
}

/// The agent's actions, newest last; picking one shows the page as it was.
#[component]
fn ActionLog(run: RunSnapshot, viewed_index: i64, on_view: EventHandler<i64>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = rise_presence_of(should_reduce_motion());
    let rows = use_presence_list(
        &run.calls,
        |call: &ToolCall| call.id.clone(),
        PresenceMode::Sync,
    );
    rsx! {
        ol { "aria-label": "Actions", class: "flex flex-col",
            for row in rows.rows() {
                ActionRow {
                    key: "{row.key}",
                    offset: offset_of(run.started_at, &row.item),
                    index: index_of(&run.calls, &row.key),
                    is_viewed: is_viewed_of(index_of(&run.calls, &row.key), viewed_index),
                    on_view,
                    call: row.item,
                    presence: row.presence,
                    motion,
                }
            }
        }
    }
}

/// The banner over the page: the denied payment, or the person's control.
fn banner_view(control: Control, is_denied: bool, on_hand_back: Callback<()>) -> Element {
    if is_denied {
        return rsx! {
            p { class: "bg-destructive/10 text-destructive-ink mx-1.5 mb-1.5 rounded-md px-2.5 py-1.5 text-xs",
                "Payment denied. {AGENT_NAME} stopped before paying."
            }
        };
    }
    if control != Control::You {
        return rsx! {};
    }
    rsx! {
        div { class: "bg-primary/10 text-primary-ink mx-1.5 mb-1.5 flex items-center gap-2 rounded-md py-1 ps-2.5 pe-1 text-xs",
            HandIcon { class: "size-3.5 shrink-0" }
            span { class: "min-w-0 flex-1", "You have control. {AGENT_NAME} waits until you hand back." }
            Button {
                r#type: "button",
                size: ButtonSize::Sm,
                variant: ButtonVariant::Ghost,
                onclick: move |_| on_hand_back.call(()),
                class: "h-6 px-2",
                "Hand back"
            }
        }
    }
}

/// An agent books a stay in a browser while a person watches: its pointer
/// glides to each element it acts on and a ripple marks each click. The
/// payment waits for the person's approval, the person can pause the agent
/// or take the browser over, and the slider or the action log shows the
/// page as it was at any step.
#[component]
pub fn Review10() -> Element {
    let mut control = use_signal(|| Control::Agent);
    let mut is_denied = use_signal(|| false);
    let mut is_held = use_signal(|| false);
    let mut view_index = use_signal(|| None::<i64>);
    let pointer = use_travel_group();
    let follow_only = AutoplayOptions::new().enabled(false);
    let in_view = use_autoplay(Vec::new(), follow_only);
    let kept = use_kept_height();
    let current_control = control();
    let denied = is_denied();
    let is_shown = in_view.is_in_view();
    let is_agent_in_control = current_control == Control::Agent;
    let is_free = is_free_of(is_held(), denied);
    let is_active = is_shown && is_agent_in_control && is_free;
    let options = RunScriptOptions {
        is_active,
        ..RunScriptOptions::new(initial_run())
    };
    let run = use_run_script(script(), options);
    let restart = run.restart;
    let snapshot = run.snapshot;
    let should_hold = has_pending_approval(&snapshot);
    // Effects run after mount, and never on the server. The script holds
    // while an approval waits, as React keeps `isHeld` in step.
    use_effect(use_reactive!(|should_hold| {
        let is_holding = *is_held.peek();
        if should_hold == is_holding {
            return;
        }
        is_held.set(should_hold);
    }));
    let calls = &snapshot.calls;
    let live_index = last_index_of(calls);
    let viewed = view_index();
    let is_viewing_past = viewed.is_some();
    let shown_index = viewed.unwrap_or(live_index);
    let page = shown_page_of(is_viewing_past, shown_index, calls);
    let is_waiting = should_hold && !is_viewing_past;
    let is_yours = current_control == Control::You;
    let is_paused = current_control == Control::Paused;
    let frame = frame_of(
        calls,
        shown_index,
        page,
        is_viewing_past,
        is_waiting,
        is_yours,
    );
    let is_finished = snapshot.status == RunStatus::Done;
    let has_actions = !calls.is_empty();
    let announcement = announcement_of(&snapshot, current_control, denied);
    let step_text = step_text_of(shown_index, ACTIONS.len());
    let is_locked = is_finished || denied;
    let shows_approval = is_waiting && !is_yours;
    let allow_store = run.store.clone();
    let allow = use_callback(move |()| {
        let event = resolved_event(ApprovalDecision::Approved);
        allow_store.dispatch(event);
    });
    let deny_store = run.store;
    let deny = use_callback(move |()| {
        deny_store.dispatch(resolved_event(ApprovalDecision::Denied));
        deny_store.dispatch(denied_pay_event());
        deny_store.dispatch(RunEvent::RunFinished(RunOutcome::Cancelled));
        is_denied.set(true);
    });
    let toggle_take_over = use_callback(move |()| {
        let next = take_over_toggle_of(control());
        control.set(next);
    });
    let view_step = use_callback(move |index: i64| {
        let next = viewed_index_of(index, live_index);
        view_index.set(next);
    });
    let aria_text = use_callback(|(_, value, _): (String, f64, usize)| aria_step_text_of(value));
    let live_presence = use_presence(is_viewing_past, POP);
    let pause_label = pause_label_of(current_control);
    let take_over_label = take_over_label_of(current_control);
    let banner = banner_view(current_control, denied, toggle_take_over);
    let in_view_mark = in_view.mark();
    let kept_mark = kept.mark();
    let replay = move |_: MouseEvent| {
        control.set(Control::Agent);
        is_denied.set(false);
        view_index.set(None);
        restart.call(());
    };
    rsx! {
        div {
            class: "bg-card hairline-ring ring-border @container w-full max-w-[56rem] rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            "data-ndekoui-autoplay": in_view_mark,
            "data-ndekoui-kept-height": kept_mark,
            onmounted: move |event| {
                in_view.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            div { class: "grid grid-cols-1 gap-3 @2xl:grid-cols-[minmax(0,1fr)_17rem]",
                div { class: "flex min-w-0 flex-col gap-2.5",
                    BrowserFrame {
                        page,
                        frame,
                        pointer,
                        is_paused,
                        banner,
                        overlay: rsx! {
                            ApprovalOverlay { is_shown: shows_approval, on_allow: allow, on_deny: deny }
                        },
                    }
                    div { class: "flex items-center gap-3 px-1",
                        Slider {
                            value: vec![slider_position_of(shown_index)],
                            min: 0.0,
                            max: slider_max_of(live_index),
                            step: 1.0,
                            disabled: !has_actions,
                            on_value_change: move |values: Vec<f64>| {
                                let next = slider_value_of(&values);
                                view_step.call(next);
                            },
                            thumb_labels: vec!["Frame".to_string()],
                            get_aria_value_text: aria_text,
                            class: "min-w-0 flex-1",
                        }
                        span { class: "text-muted-foreground w-24 shrink-0 text-end text-xs tabular-nums",
                            "{step_text}"
                        }
                    }
                    div { class: "flex flex-wrap items-center gap-2 px-1",
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            disabled: is_locked,
                            onclick: move |_| {
                                let next = pause_toggle_of(control());
                                control.set(next);
                            },
                            Swap { swap_key: pause_label,
                                if is_paused {
                                    PlayIcon {}
                                }
                                if !is_paused {
                                    PauseIcon {}
                                }
                            }
                            "{pause_label}"
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            disabled: is_locked,
                            onclick: move |_| toggle_take_over.call(()),
                            HandIcon {}
                            "{take_over_label}"
                        }
                        if live_presence.is_mounted() {
                            span {
                                class: "flex",
                                style: live_presence.style(),
                                "data-ndekoui-presence": live_presence.mark(),
                                onmounted: move |event| live_presence.on_mounted(event),
                                Button {
                                    r#type: "button",
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| view_index.set(None),
                                    "Back to live"
                                }
                            }
                        }
                        if is_finished {
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                onclick: replay,
                                class: "ms-auto",
                                "Watch again"
                            }
                        }
                        if denied {
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                onclick: replay,
                                class: "ms-auto",
                                "Start over"
                            }
                        }
                    }
                }
                section {
                    "aria-label": "Action log",
                    class: "bg-foreground/[0.02] dark:bg-foreground/[0.035] flex min-w-0 flex-col gap-1 rounded-lg p-1.5",
                    header { class: "flex items-center gap-2 px-2 pt-1 pb-1.5",
                        MeshTile {
                            seed: AGENT_NAME,
                            color: series_color_of(AGENT_SERIES),
                        }
                        span { class: "min-w-0 flex-1 truncate text-[13px] font-medium",
                            "{AGENT_NAME}"
                        }
                        BrandTile { brand: BrandSlug::Claude, size: BrandTileSize::Sm }
                        span { class: "text-muted-foreground text-xs", "Claude Sonnet" }
                    }
                    ActionLog {
                        run: snapshot.clone(),
                        viewed_index: shown_index,
                        on_view: view_step,
                    }
                    if !has_actions {
                        p { class: "text-muted-foreground px-2 py-3 text-xs",
                            "Actions show here as the agent works"
                        }
                    }
                }
            }
            LiveRegion { message: announcement }
        }
    }
}
