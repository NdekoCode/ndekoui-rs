use gpui::{ClickEvent, Empty, Role};
use ndekoui_gpui::autoplay::{AutoplayOptions, use_autoplay};
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    CircleCheckIcon, GlobeIcon, HandIcon, Icon, LockIcon, MousePointerClickIcon, MousePointerIcon,
    PauseIcon, PlayIcon, TriangleAlertIcon, TypeIcon,
};
use ndekoui_gpui::json::JsonValue;
use ndekoui_gpui::motion::{
    CubicBezier, EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    TravelGroup, use_entering_presence_list, use_presence, use_presence_list, use_row_presence,
    use_swap, use_travel, use_travel_group,
};
use ndekoui_gpui::prelude::*;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Screen {
    Search,
    Results,
    Details,
    Checkout,
    Confirmed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page {
    pub screen: Screen,
    pub destination: &'static str,
    pub dates: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    Navigate,
    Click,
    Type,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BrowserAction {
    pub id: &'static str,
    pub kind: ActionKind,
    pub label: &'static str,
    pub target: &'static str,
    pub page_after: Page,
    pub is_risky: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Agent,
    Paused,
    You,
}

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

const LOAD_MS: u64 = 380;

const LOADED_KEY: &str = "isLoaded";

fn site_field_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .flex()
        .h_7()
        .w_full()
        .items_center()
        .rounded(theme().radius_md)
        .px_2()
        .text_size(px(11.0))
}

fn site_button_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .flex()
        .h_7()
        .items_center()
        .justify_center()
        .rounded_full()
        .px_3()
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
}

fn target_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .rounded(theme().radius_md)
        .transition(Moves::SHADOW, 200, Curve::Default)
}

fn risky_ring_look() -> Look {
    Look::new()
        .ring(px(2.0), theme().warning.opacity(0.6))
        .ring_offset(px(2.0), theme().card)
}

fn pointer_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_1_2()
        .left_1_2()
        .z(20)
        .flex()
        .items_start()
        .gap_0p5()
}

fn ripple_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.35))
        .pointer_events_none()
        .absolute()
        .top_1_2()
        .left_1_2()
        .z(10)
        .ml_neg_3()
        .mt_neg_3()
        .size_6()
        .rounded_full()
}

fn log_row_look() -> Look {
    Look::new()
        .flex()
        .min_h_9()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .py_1()
        .text_left()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

#[derive(Clone)]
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

const POINTER_FADE: Transition = Transition::tween(0.2, EASE_IN_OUT);

const RIPPLE_END: Target = Target {
    opacity: Some(0.0),
    scale: Some(2.6),
    ..Target::NONE
};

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

fn pointer_style_of(is_shown: bool, is_live: bool, should_reduce_motion: bool) -> Look {
    let opacity = pointer_opacity_of(is_shown);
    let still = Look::new().opacity(opacity as f32);
    let is_still = !is_live || should_reduce_motion;
    if is_still {
        return still;
    }
    let duration = POINTER_FADE.milliseconds() as u64;
    still.transition(Moves::OPACITY, duration, Curve::InOut)
}

fn ripple_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return RIPPLE_FADE;
    }
    RIPPLE
}

fn risky_ring_of(is_risky: bool) -> Look {
    if is_risky {
        return risky_ring_look();
    }
    Look::new()
}

fn target_look_of(is_risky: bool, look: Look) -> Look {
    let ring = risky_ring_of(is_risky);
    cn([target_look(), ring, look])
}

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

fn row_tone_of(is_viewed: bool) -> Look {
    if is_viewed {
        return Look::new().bg(theme().primary.opacity(0.07));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.03)))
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

struct NamedPointer {
    key: Key,
    pointer: TravelGroup,
    is_shown: bool,
}

component!(NamedPointer);

impl NamedPointer {
    #[track_caller]
    pub fn new(pointer: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            pointer,
            is_shown: false,
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }
}

impl RenderOnce for NamedPointer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            pointer, is_shown, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let transition = pointer_transition_of(reduce);
        let travel = use_travel(window, cx, pointer, transition);
        let is_live = use_signal(window, cx, || false);
        use_effect(window, cx, {
            let is_live = is_live.clone();
            move || is_live.set(true)
        });
        let style = pointer_style_of(is_shown, is_live(), reduce);
        let color = series_color_of(AGENT_SERIES);
        div()
            .look(cn([pointer_look(), style]))
            .data("aria-hidden", true)
            .child(
                MousePointerIcon::new()
                    .look(cn([Look::new().size_4(), Look::new().text_color(color)]))
                    .stroke_width(2.25),
            )
            .child(
                Chip::new()
                    .look(Look::new().mt_3().h_4().px_1().text_size(px(10.0)))
                    .color(color)
                    .child(AGENT_NAME),
            )
            .carried(travel)
    }
}

struct Ripple {
    key: Key,
    presence: PresenceRow,
}

component!(Ripple);

impl Ripple {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            presence,
        }
    }
}

impl RenderOnce for Ripple {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { presence, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = ripple_motion_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([ripple_look(), presence.look()]))
            .data("aria-hidden", true)
            .carried(presence)
    }
}

struct Pointable {
    key: Key,
    id: &'static str,
    frame: Frame,
    pointer: TravelGroup,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Pointable);

impl Pointable {
    #[track_caller]
    pub fn new(frame: Frame, pointer: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            id: "",
            frame,
            pointer,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn id(mut self, id: &'static str) -> Self {
        self.id = id;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Pointable {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Pointable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            frame,
            pointer,
            look,
            children,
            ..
        } = self;

        let is_pointed = frame.pointer_target == id;
        let is_risky = frame.risky_target == Some(id);
        let ripples = ripple_keys_of(&frame, id);
        let ripple_rows =
            use_entering_presence_list(window, cx, &ripples, String::clone, PresenceMode::Sync);
        let looks = target_look_of(is_risky, look);
        div()
            .look(looks)
            .children(children)
            .children(
                ripple_rows
                    .rows()
                    .into_iter()
                    .map(|row| Ripple::new(row.presence).key(row.key.to_string())),
            )
            .when(is_pointed, |parent| {
                parent.child(NamedPointer::new(pointer).is_shown(frame.is_pointer_shown))
            })
    }
}

struct FieldValue {
    key: Key,
    value: &'static str,
    placeholder: &'static str,
}

component!(FieldValue);

impl FieldValue {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: "",
            placeholder: "",
        }
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn placeholder(mut self, placeholder: &'static str) -> Self {
        self.placeholder = placeholder;
        self
    }
}

impl RenderOnce for FieldValue {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value, placeholder, ..
        } = self;

        if value.is_empty() {
            return div()
                .look(Look::new().text_color(theme().muted_foreground))
                .child(placeholder)
                .into_any_element();
        }
        div()
            .look(
                Look::new()
                    .transition(Moves::OPACITY, 300, Curve::Default)
                    .starting(|look| look.opacity(0.0)),
            )
            .child(value)
            .into_any_element()
    }
}

struct SearchScreen {
    key: Key,
    page: Page,
    frame: Frame,
    pointer: TravelGroup,
}

component!(SearchScreen);

impl SearchScreen {
    #[track_caller]
    pub fn new(page: Page, frame: Frame, pointer: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            page,
            frame,
            pointer,
        }
    }
}

impl RenderOnce for SearchScreen {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            page,
            frame,
            pointer,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_col().gap_2p5())
            .child(
                Pointable::new(frame.clone(), pointer)
                    .look(Look::new().self_start())
                    .id("search-title")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Find a stay"),
                    ),
            )
            .child(
                Pointable::new(frame.clone(), pointer)
                    .look(Look::new().w_full())
                    .id("destination")
                    .child(
                        div().look(site_field_look()).child(
                            FieldValue::new()
                                .value(page.destination)
                                .placeholder("Where to?"),
                        ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(2).gap_2())
                    .child(
                        Pointable::new(frame.clone(), pointer)
                            .look(Look::new().w_full())
                            .id("dates")
                            .child(
                                div().look(site_field_look()).child(
                                    FieldValue::new().value(page.dates).placeholder("Dates"),
                                ),
                            ),
                    )
                    .child(div().look(site_field_look()).child("2 guests")),
            )
            .child(
                Pointable::new(frame, pointer)
                    .look(Look::new().self_start())
                    .id("search")
                    .child(div().look(site_button_look()).child("Search")),
            )
    }
}

struct ResultsScreen {
    key: Key,
    frame: Frame,
    pointer: TravelGroup,
}

component!(ResultsScreen);

impl ResultsScreen {
    #[track_caller]
    pub fn new(frame: Frame, pointer: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            frame,
            pointer,
        }
    }
}

impl RenderOnce for ResultsScreen {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { frame, pointer, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                Pointable::new(frame.clone(), pointer)
                    .look(Look::new().self_start())
                    .id("results-title")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("3 stays in Lisbon"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .role(Role::List)
                    .children(STAYS.iter().map(|stay| {
                        div()
                            .id(stay.id)
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .rounded(theme().radius_md)
                                    .p_2()
                                    .text_size(px(11.0))
                                    .dark(|look| look.bg(theme().foreground.opacity(0.05))),
                            )
                            .child(
                                div().look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.1))
                                        .size_8()
                                        .flex_shrink_0()
                                        .rounded(px(5.0)),
                                ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(stay.name),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate(),
                                            )
                                            .child(stay.note),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex_shrink_0().tabular())
                                    .child(format!("{} EUR", stay.price)),
                            )
                            .child(
                                Pointable::new(frame.clone(), pointer).id(stay.id).child(
                                    div()
                                        .look(
                                            Look::new()
                                                .ring(
                                                    theme().hairline,
                                                    theme().foreground.opacity(0.15),
                                                )
                                                .bg(theme().card)
                                                .flex()
                                                .h_6()
                                                .items_center()
                                                .rounded_full()
                                                .px_2()
                                                .text_size(px(11.0)),
                                        )
                                        .child("View"),
                                ),
                            )
                    })),
            )
    }
}

struct DetailsScreen {
    key: Key,
    frame: Frame,
    pointer: TravelGroup,
}

component!(DetailsScreen);

impl DetailsScreen {
    #[track_caller]
    pub fn new(frame: Frame, pointer: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            frame,
            pointer,
        }
    }
}

impl RenderOnce for DetailsScreen {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { frame, pointer, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_2p5())
            .child(
                div().look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.1))
                        .h_16()
                        .w_full()
                        .rounded(theme().radius_md),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        Pointable::new(frame.clone(), pointer)
                            .id("details-title")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child("Casa Alfama"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(11.0)),
                            )
                            .child("Old town, 4.8"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_columns(&[Track::Fr(1.0), Track::Auto])
                            .gap_y_1()
                            .text_size(px(11.0))
                            .tabular(),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("12 to 14 Dec, 2 nights"),
                    )
                    .child(div().child("2 × 156.00 EUR"))
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child("Total"),
                    )
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child("312.00 EUR"),
                    ),
            )
            .child(
                Pointable::new(frame, pointer)
                    .look(Look::new().self_start())
                    .id("book")
                    .child(div().look(site_button_look()).child("Book 2 nights")),
            )
    }
}

struct CheckoutScreen {
    key: Key,
    frame: Frame,
    pointer: TravelGroup,
}

component!(CheckoutScreen);

impl CheckoutScreen {
    #[track_caller]
    pub fn new(frame: Frame, pointer: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            frame,
            pointer,
        }
    }
}

impl RenderOnce for CheckoutScreen {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { frame, pointer, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_2p5())
            .child(
                Pointable::new(frame.clone(), pointer)
                    .look(Look::new().self_start())
                    .id("checkout-title")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Confirm and pay"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_columns(&[Track::Fr(1.0), Track::Auto])
                            .gap_y_1()
                            .text_size(px(11.0))
                            .tabular(),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("Guest"),
                    )
                    .child(div().child("Dana Reyes"))
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("Card"),
                    )
                    .child(div().child("ending 4417"))
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child("Total"),
                    )
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child("312.00 EUR"),
                    ),
            )
            .child(
                Pointable::new(frame, pointer)
                    .look(Look::new().self_start())
                    .id(PAY_ID)
                    .child(div().look(site_button_look()).child("Pay 312.00 EUR")),
            )
    }
}

struct ConfirmedScreen {
    key: Key,
    frame: Frame,
    pointer: TravelGroup,
}

component!(ConfirmedScreen);

impl ConfirmedScreen {
    #[track_caller]
    pub fn new(frame: Frame, pointer: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            frame,
            pointer,
        }
    }
}

impl RenderOnce for ConfirmedScreen {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { frame, pointer, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .py_3()
                    .text_center(),
            )
            .child(
                CircleCheckIcon::new()
                    .look(Look::new().text_color(theme().success_foreground).size_6()),
            )
            .child(
                Pointable::new(frame.clone(), pointer)
                    .id("confirmed-title")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Booked"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(11.0)),
                    )
                    .child("Casa Alfama, 12 to 14 Dec, 312.00 EUR"),
            )
            .child(
                Pointable::new(frame, pointer).id("reference").child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.05))
                                .rounded(theme().radius_md)
                                .px_2()
                                .py_1()
                                .font_family(MONO)
                                .text_size(px(11.0)),
                        )
                        .child("LKL-48213"),
                ),
            )
    }
}

fn screen_view(screen: Screen, page: Page, frame: Frame, pointer: TravelGroup) -> AnyElement {
    match screen {
        Screen::Results => ResultsScreen::new(frame, pointer).into_any_element(),
        Screen::Details => DetailsScreen::new(frame, pointer).into_any_element(),
        Screen::Checkout => CheckoutScreen::new(frame, pointer).into_any_element(),
        Screen::Confirmed => ConfirmedScreen::new(frame, pointer).into_any_element(),
        Screen::Search => SearchScreen::new(page, frame, pointer).into_any_element(),
    }
}

struct ScreenRow {
    key: Key,
    screen: Screen,
    page: Page,
    frame: Frame,
    pointer: TravelGroup,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(ScreenRow);

impl ScreenRow {
    #[track_caller]
    pub fn new(
        screen: Screen,
        page: Page,
        frame: Frame,
        pointer: TravelGroup,
        presence: PresenceRow,
        motion: PresenceMotion,
    ) -> Self {
        Self {
            key: Key::here(),
            screen,
            page,
            frame,
            pointer,
            presence,
            motion,
        }
    }
}

impl RenderOnce for ScreenRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            screen,
            page,
            frame,
            pointer,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(presence.look())
            .child(screen_view(screen, page, frame, pointer))
            .carried(presence)
    }
}

struct BrowserFrame {
    key: Key,
    page: Page,
    frame: Frame,
    pointer: TravelGroup,
    is_paused: bool,
    banner: AnyElement,
    overlay: AnyElement,
}

component!(BrowserFrame);

impl BrowserFrame {
    #[track_caller]
    pub fn new(page: Page, frame: Frame, pointer: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            page,
            frame,
            pointer,
            is_paused: false,
            banner: Empty.into_any_element(),
            overlay: Empty.into_any_element(),
        }
    }

    pub fn is_paused(mut self, is_paused: bool) -> Self {
        self.is_paused = is_paused;
        self
    }

    pub fn banner(mut self, banner: impl IntoElement) -> Self {
        self.banner = banner.into_any_element();
        self
    }

    pub fn overlay(mut self, overlay: impl IntoElement) -> Self {
        self.overlay = overlay.into_any_element();
        self
    }
}

impl RenderOnce for BrowserFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            page,
            frame,
            pointer,
            is_paused,
            banner,
            overlay,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let screen_motion = screen_motion_of(should_reduce_motion());
        let paused = use_presence(window, cx, is_paused, POP);
        let screens = use_swap(window, cx, &page, |shown: &Page| shown.screen);
        let address = address_of(page.screen);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .relative()
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .rounded(theme().radius_lg)
                    .dark(|look| look.bg(theme().foreground.opacity(0.05))),
            )
            .child(
                div()
                    .look(Look::new().flex().h_9().items_center().gap_2().px_2p5())
                    .child(
                        Pointable::new(frame.clone(), pointer)
                            .look(Look::new().min_w_0().flex_1())
                            .id(ADDRESS_TARGET)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().card)
                                            .ring(theme().hairline, theme().foreground.opacity(0.1))
                                            .flex()
                                            .h_6()
                                            .w_full()
                                            .min_w_0()
                                            .items_center()
                                            .gap_1p5()
                                            .rounded_full()
                                            .px_2()
                                            .text_size(px(11.0)),
                                    )
                                    .child(
                                        LockIcon::new().look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .size_3()
                                                .flex_shrink_0(),
                                        ),
                                    )
                                    .child(
                                        CompanyMark::new()
                                            .look(Look::new().rounded_full())
                                            .seed("Lakeline Stays")
                                            .size(CompanyMarkSize::Sm),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .min_w_0()
                                                    .truncate(),
                                            )
                                            .child(address),
                                    ),
                            ),
                    )
                    .when(paused.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([Look::new().flex().flex_shrink_0(), paused.look()]))
                                .child(
                                    Chip::new()
                                        .color(theme().muted_foreground)
                                        .child(PauseIcon::new())
                                        .child("Paused"),
                                )
                                .carried(paused),
                        )
                    }),
            )
            .child(banner)
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .relative()
                            .m_1p5()
                            .mt_0()
                            .min_h_56()
                            .rounded(theme().radius_md)
                            .p_3(),
                    )
                    .children(screens.rows().into_iter().map(|row| {
                        ScreenRow::new(
                            row.key,
                            row.item,
                            frame.clone(),
                            pointer,
                            row.presence,
                            screen_motion,
                        )
                        .key(format!("{:?}", row.key))
                    }))
                    .child(overlay),
            )
    }
}

struct ApprovalCard {
    key: Key,
    on_allow: EventHandler<()>,
    on_deny: EventHandler<()>,
}

component!(ApprovalCard);

impl ApprovalCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_allow: Callback::new(|_| {}),
            on_deny: Callback::new(|_| {}),
        }
    }

    pub fn on_allow(mut self, on_allow: impl Fn(()) + 'static) -> Self {
        self.on_allow = Callback::new(on_allow);
        self
    }

    pub fn on_deny(mut self, on_deny: impl Fn(()) + 'static) -> Self {
        self.on_deny = Callback::new(on_deny);
        self
    }
}

impl RenderOnce for ApprovalCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            on_allow, on_deny, ..
        } = self;

        div()
            .look(
                Look::new()
                    .surface_raised()
                    .absolute()
                    .left_2()
                    .right_2()
                    .bottom_2()
                    .z(30)
                    .flex()
                    .flex_col()
                    .gap_2p5()
                    .rounded(theme().radius_xl)
                    .p_3(),
            )
            .role(Role::AlertDialog)
            .aria_label("Approve the payment")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_start()
                            .gap_2()
                            .text_xs()
                            .line_height(rems(1.25)),
                    )
                    .child(
                        TriangleAlertIcon::new()
                            .look(
                                Look::new()
                                    .text_color(theme().warning_foreground)
                                    .mt_0p5()
                                    .size_3p5()
                                    .flex_shrink_0(),
                            ),
                    )
                    .child(
                        html::inline()
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(AGENT_NAME),
                            )
                            .child(
                                " wants to pay 312.00 EUR to Lakeline Stays with the card ending 4417.",
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        Button::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_allow.call(()))
                            .child("Allow payment"),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| on_deny.call(()))
                            .child("Deny"),
                    ),
            )
    }
}

struct ApprovalOverlay {
    key: Key,
    is_shown: bool,
    on_allow: EventHandler<()>,
    on_deny: EventHandler<()>,
}

component!(ApprovalOverlay);

impl ApprovalOverlay {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_shown: false,
            on_allow: Callback::new(|_| {}),
            on_deny: Callback::new(|_| {}),
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn on_allow(mut self, on_allow: impl Fn(()) + 'static) -> Self {
        self.on_allow = Callback::new(on_allow);
        self
    }

    pub fn on_deny(mut self, on_deny: impl Fn(()) + 'static) -> Self {
        self.on_deny = Callback::new(on_deny);
        self
    }
}

impl RenderOnce for ApprovalOverlay {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_shown,
            on_allow,
            on_deny,
            ..
        } = self;

        let presence = use_presence(window, cx, is_shown, APPROVAL_FADE);
        if presence.is_mounted() {
            div()
                .look(presence.look())
                .child(
                    ApprovalCard::new()
                        .on_allow(move |event| on_allow.call(event))
                        .on_deny(move |event| on_deny.call(event)),
                )
                .carried(presence)
                .into_any_element()
        } else {
            Empty.into_any_element()
        }
    }
}

struct ActionRow {
    key: Key,
    call: ToolCall,
    offset: f64,
    index: i64,
    is_viewed: bool,
    on_view: EventHandler<i64>,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(ActionRow);

impl ActionRow {
    #[track_caller]
    pub fn new(call: ToolCall, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            call,
            offset: 0.0,
            index: 0,
            is_viewed: false,
            on_view: Callback::new(|_| {}),
            presence,
            motion,
        }
    }

    pub fn offset(mut self, offset: f64) -> Self {
        self.offset = offset;
        self
    }

    pub fn index(mut self, index: i64) -> Self {
        self.index = index;
        self
    }

    pub fn is_viewed(mut self, is_viewed: bool) -> Self {
        self.is_viewed = is_viewed;
        self
    }

    pub fn on_view(mut self, on_view: impl Fn(i64) + 'static) -> Self {
        self.on_view = Callback::new(on_view);
        self
    }
}

impl RenderOnce for ActionRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            call,
            offset,
            index,
            is_viewed,
            on_view,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let kind = kind_of_call(&call.id);
        let icon = kind_icon_of(kind);
        let glyph = icon
            .draw()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .size_3p5()
                    .flex_shrink_0(),
            )
            .into_any_element();
        let tone = row_tone_of(is_viewed);
        let looks = cn([log_row_look(), tone]);
        let aria_current = current_of(is_viewed);
        let clock = format_clock(offset);
        let spoken = spoken_clock_of(offset);
        div()
            .look(presence.look())
            .child(
                html::button()
                    .look(looks)
                    .when_some(aria_current, |parent, text| parent.aria_current(text))
                    .on_click(move |_| on_view.call(index))
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .w_8()
                                    .flex_shrink_0()
                                    .tabular(),
                            )
                            .child(
                                div()
                                    .look(Look::new())
                                    .data("aria-hidden", true)
                                    .child(clock),
                            )
                            .child(div().look(Look::new().sr_only()).child(spoken)),
                    )
                    .child(glyph)
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(call.label.clone()),
                    )
                    .child(CallStatusMark::new().status(call.status)),
            )
            .carried(presence)
    }
}

struct ActionLog {
    key: Key,
    run: RunSnapshot,
    viewed_index: i64,
    on_view: EventHandler<i64>,
}

component!(ActionLog);

impl ActionLog {
    #[track_caller]
    pub fn new(run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            run,
            viewed_index: 0,
            on_view: Callback::new(|_| {}),
        }
    }

    pub fn viewed_index(mut self, viewed_index: i64) -> Self {
        self.viewed_index = viewed_index;
        self
    }

    pub fn on_view(mut self, on_view: impl Fn(i64) + 'static) -> Self {
        self.on_view = Callback::new(on_view);
        self
    }
}

impl RenderOnce for ActionLog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            run,
            viewed_index,
            on_view,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = rise_presence_of(should_reduce_motion());
        let rows = use_presence_list(
            window,
            cx,
            &run.calls,
            |call: &ToolCall| call.id.clone(),
            PresenceMode::Sync,
        );
        div()
            .look(Look::new().flex().flex_col())
            .role(Role::List)
            .aria_label("Actions")
            .children(rows.rows().into_iter().map(|row| {
                let offset = offset_of(run.started_at, &row.item);
                ActionRow::new(row.item, row.presence, motion)
                    .key(row.key.clone())
                    .offset(offset)
                    .index(index_of(&run.calls, &row.key))
                    .is_viewed(is_viewed_of(index_of(&run.calls, &row.key), viewed_index))
                    .on_view({
                        let on_view = on_view.clone();
                        move |event| on_view.call(event)
                    })
            }))
    }
}

fn banner_view(control: Control, is_denied: bool, on_hand_back: Callback<()>) -> AnyElement {
    if is_denied {
        return div()
            .look(
                Look::new()
                    .bg(theme().destructive.opacity(0.1))
                    .text_color(theme().destructive_ink)
                    .mx_1p5()
                    .mb_1p5()
                    .rounded(theme().radius_md)
                    .px_2p5()
                    .py_1p5()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(format!(
                "Payment denied. {AGENT_NAME} stopped before paying."
            ))
            .into_any_element();
    }
    if control != Control::You {
        return Empty.into_any_element();
    }
    div()
        .look(
            Look::new()
                .bg(theme().primary.opacity(0.1))
                .text_color(theme().primary_ink)
                .mx_1p5()
                .mb_1p5()
                .flex()
                .items_center()
                .gap_2()
                .rounded(theme().radius_md)
                .py_1()
                .pl_2p5()
                .pr_1()
                .text_xs()
                .line_height(rems(1.0)),
        )
        .child(HandIcon::new().look(Look::new().size_3p5().flex_shrink_0()))
        .child(div().look(Look::new().min_w_0().flex_1()).child(format!(
            "You have control. {AGENT_NAME} waits until you hand back."
        )))
        .child(
            Button::new()
                .look(Look::new().h_6().px_2())
                .r#type("button")
                .size(ButtonSize::Sm)
                .variant(ButtonVariant::Ghost)
                .on_click(move |_| on_hand_back.call(()))
                .child("Hand back"),
        )
        .into_any_element()
}

pub struct Review10 {
    key: Key,
}

component!(Review10);
ndekoui_gpui::default_new!(Review10);

#[allow(dead_code)]
impl Review10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Review10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let control = use_signal(window, cx, || Control::Agent);
        let is_denied = use_signal(window, cx, || false);
        let is_held = use_signal(window, cx, || false);
        let view_index = use_signal(window, cx, || None::<i64>);
        let pointer = use_travel_group(window, cx);
        let follow_only = AutoplayOptions::new().enabled(false);
        let in_view = use_autoplay(window, cx, Vec::new(), follow_only);
        let kept = use_kept_height(window, cx);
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
        let run = use_run_script(window, cx, script(), options);
        let restart = run.restart.clone();
        let snapshot = run.snapshot;
        let should_hold = has_pending_approval(&snapshot);
        use_reactive_effect(window, cx, (should_hold,), move |(should_hold,)| {
            let is_holding = *is_held.peek();
            if should_hold == is_holding {
                return;
            }
            is_held.set(should_hold);
        });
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
        let allow = use_callback(window, cx, move |()| {
            let event = resolved_event(ApprovalDecision::Approved);
            allow_store.dispatch(event);
        });
        let deny_store = run.store;
        let deny = use_callback(window, cx, {
            let is_denied = is_denied.clone();
            move |()| {
                deny_store.dispatch(resolved_event(ApprovalDecision::Denied));
                deny_store.dispatch(denied_pay_event());
                deny_store.dispatch(RunEvent::RunFinished(RunOutcome::Cancelled));
                is_denied.set(true);
            }
        });
        let toggle_take_over = use_callback(window, cx, {
            let control = control.clone();
            move |()| {
                let next = take_over_toggle_of(control());
                control.set(next);
            }
        });
        let view_step = use_callback(window, cx, {
            let live_index = live_index.clone();
            let view_index = view_index.clone();
            move |index: i64| {
                let next = viewed_index_of(index, live_index);
                view_index.set(next);
            }
        });
        let aria_text = use_callback(window, cx, |(_, value, _): (String, f64, usize)| {
            aria_step_text_of(value)
        });
        let live_presence = use_presence(window, cx, is_viewing_past, POP);
        let pause_label = pause_label_of(current_control);
        let take_over_label = take_over_label_of(current_control);
        let banner = banner_view(current_control, denied, toggle_take_over.clone());
        let replay = {
            let control = control.clone();
            let view_index = view_index.clone();
            move |_: ClickEvent| {
                control.set(Control::Agent);
                is_denied.set(false);
                view_index.set(None);
                restart.call(());
            }
        };
        div()
            .look(cn([
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .container()
                    .w_full()
                    .max_w(rems(56.0))
                    .rounded(theme().radius_xl)
                    .p_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_cols(1)
                            .gap_3()
                            .at_container(px(672.0), |look| {
                                look.grid_columns(&[Track::Fr(1.0), Track::Rem(17.0)])
                            }),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_2p5())
                            .child(
                                BrowserFrame::new(page, frame, pointer)
                                    .is_paused(is_paused)
                                    .banner(banner)
                                    .overlay(
                                        ApprovalOverlay::new()
                                            .is_shown(shows_approval)
                                            .on_allow(move |event| allow.call(event))
                                            .on_deny(move |event| deny.call(event))
                                            .into_any_element(),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_3().px_1())
                                    .child(
                                        Slider::new()
                                            .look(Look::new().min_w_0().flex_1())
                                            .value(vec![slider_position_of(shown_index)])
                                            .min(0.0)
                                            .max(slider_max_of(live_index))
                                            .step(1.0)
                                            .disabled(!has_actions)
                                            .on_value_change({
                                                let view_step = view_step.clone();
                                                move |values: Vec<f64>| {
                                                    let next = slider_value_of(&values);
                                                    view_step.call(next);
                                                }
                                            })
                                            .thumb_labels(vec!["Frame".to_string()])
                                            .get_aria_value_text(Callback::new(move |event| {
                                                aria_text.call(event)
                                            })),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .w_24()
                                                    .flex_shrink_0()
                                                    .text_right()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(step_text),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_2()
                                            .px_1(),
                                    )
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::Sm)
                                            .disabled(is_locked)
                                            .on_click(move |_| {
                                                let next = pause_toggle_of(control());
                                                control.set(next);
                                            })
                                            .child(Swap::new().swap_key(pause_label).content(
                                                move || {
                                                    Roots::new()
                                                        .when(is_paused, |parent| {
                                                            parent.child(PlayIcon::new())
                                                        })
                                                        .when(!is_paused, |parent| {
                                                            parent.child(PauseIcon::new())
                                                        })
                                                },
                                            ))
                                            .child(pause_label),
                                    )
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::Sm)
                                            .disabled(is_locked)
                                            .on_click(move |_| toggle_take_over.call(()))
                                            .child(HandIcon::new())
                                            .child(take_over_label),
                                    )
                                    .when(live_presence.is_mounted(), |parent| {
                                        parent.child(
                                            div()
                                                .look(cn([
                                                    Look::new().flex(),
                                                    live_presence.look(),
                                                ]))
                                                .child(
                                                    Button::new()
                                                        .r#type("button")
                                                        .variant(ButtonVariant::Ghost)
                                                        .size(ButtonSize::Sm)
                                                        .on_click(move |_| view_index.set(None))
                                                        .child("Back to live"),
                                                )
                                                .carried(live_presence),
                                        )
                                    })
                                    .when(is_finished, |parent| {
                                        parent.child(
                                            Button::new()
                                                .look(Look::new().ml_auto())
                                                .r#type("button")
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Sm)
                                                .on_click(replay.clone())
                                                .child("Watch again"),
                                        )
                                    })
                                    .when(denied, |parent| {
                                        parent.child(
                                            Button::new()
                                                .look(Look::new().ml_auto())
                                                .r#type("button")
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Sm)
                                                .on_click(replay)
                                                .child("Start over"),
                                        )
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.02))
                                    .flex()
                                    .min_w_0()
                                    .flex_col()
                                    .gap_1()
                                    .rounded(theme().radius_lg)
                                    .p_1p5()
                                    .dark(|look| look.bg(theme().foreground.opacity(0.035))),
                            )
                            .role(Role::Region)
                            .aria_label("Action log")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .px_2()
                                            .pt_1()
                                            .pb_1p5(),
                                    )
                                    .child(
                                        MeshTile::new()
                                            .seed(AGENT_NAME)
                                            .color(series_color_of(AGENT_SERIES)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .min_w_0()
                                                    .flex_1()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(AGENT_NAME),
                                    )
                                    .child(
                                        BrandTile::new()
                                            .brand(BrandSlug::Claude)
                                            .size(BrandTileSize::Sm),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Claude Sonnet"),
                                    ),
                            )
                            .child(
                                ActionLog::new(snapshot.clone())
                                    .viewed_index(shown_index)
                                    .on_view(move |event| view_step.call(event)),
                            )
                            .when(!has_actions, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .px_2()
                                                .py_3()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child("Actions show here as the agent works"),
                                )
                            }),
                    ),
            )
            .child(LiveRegion::new().message(announcement))
            .child(in_view.probe())
            .child(kept.probe())
    }
}
