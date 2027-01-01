use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{BrainIcon, ChevronDownIcon, CircleDashedIcon};
use ndekoui_gpui::json::JsonValue;
use ndekoui_gpui::motion::{
    EASE_IN_OUT, InViewOptions, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_in_view_within, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_agent_run::{RunScriptOptions, RunScriptStep, use_run_script};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::agent_run::{
    AddedUsage, CallStatus, PlanStep, PlanStepPatch, RunEvent, RunOutcome, RunSnapshot, RunStatus,
    StepStatus, ToolCall, ToolCallPatch, elapsed_of, format_duration,
};
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::lib::words::{noun_of, words_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::{ClockGate, LiveDuration};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::streamed_text::StreamedWords;

use super::parts::lab_tile::LabTile;
use super::parts::labs::LabId;

const SEARCH_TOOL: &str = "web_search";

const IN_VIEW_AMOUNT: f64 = 0.3;

fn block_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .rounded(theme().radius_xl)
        .p_1p5()
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn header_button_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .min_w_0()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn headline_look() -> Look {
    Look::new()
        .min_w_0()
        .truncate()
        .font_weight(FontWeight::MEDIUM)
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .ml_auto()
        .size_3p5()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn reasoning_frame_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .flex_col()
        .justify_end()
        .text_size(px(13.0))
        .line_height(relative(1.625))
}

fn streaming_frame_look() -> Look {
    Look::new()
        .using(|look, vars| look.max_h(vars.lh(4.6)))
        .overflow_hidden()
        .mask_fade(Edge::Top, px(0.0), relative(0.45))
}

fn root_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .max_w(rems(34.0))
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn question_bubble_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .max_w(relative(0.85))
        .rounded(theme().radius_xl)
        .px_3p5()
        .py_2()
        .text_sm()
        .line_height(relative(1.625))
        .balance()
        .dark(|look| look.bg(theme().foreground.opacity(0.07)))
}

const QUESTION: &str = "Which supplier is cheapest for 50 pallets a month?";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ThinkingSite {
    id: &'static str,
    site: &'static str,
}

const SITES: [ThinkingSite; 5] = [
    ThinkingSite {
        id: "brightmoor",
        site: "brightmoor-supply.example",
    },
    ThinkingSite {
        id: "harbourline",
        site: "harbourline-freight.example",
    },
    ThinkingSite {
        id: "northgate",
        site: "northgate-freight.example",
    },
    ThinkingSite {
        id: "palletwatch",
        site: "palletwatch.example",
    },
    ThinkingSite {
        id: "freightdesk",
        site: "freightdesk.example",
    },
];

const REASONING: &str = "Fifty pallets a month sits above the 40 pallet line, so Brightmoor bills its flat 18.40 EUR. Harbourline still uses tiers, and 50 pallets land in tier two at 15.60 EUR. Northgate quotes 17.10 EUR flat but adds a 60 EUR monthly fee, which comes to 1.20 EUR on each of the 50 pallets. Harbourline stays the cheapest, Northgate and Brightmoor end up close.";

const ANSWER: &str = "Harbourline is the cheapest for 50 pallets a month, at 780 EUR. Northgate comes to 915 EUR once its monthly fee is added, and Brightmoor to 920 EUR with its flat fee of 18.40 EUR per pallet.";

const SITE_MS: u64 = 340;

const REASON_WORD_MS: u64 = 60;

const ANSWER_WORD_MS: u64 = 45;

const TILE_TRANSITION: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const FADE_TRANSITION: Transition = Transition::tween(0.15, EASE_IN_OUT);

const BUTTON_TRANSITION: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const TILE_ENTER: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        ..Target::NONE
    },
    transition: TILE_TRANSITION,
    delay: 0.0,
    exit_transition: TILE_TRANSITION,
    exit_delay: 0.0,
};

const FADE: PresenceMotion = PresenceMotion {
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
    transition: FADE_TRANSITION,
    delay: 0.0,
    exit_transition: FADE_TRANSITION,
    exit_delay: 0.0,
};

const BUTTON_ENTER: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.95),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.95),
        ..Target::NONE
    },
    transition: BUTTON_TRANSITION,
    delay: 0.0,
    exit_transition: BUTTON_TRANSITION,
    exit_delay: 0.0,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OpenChoice {
    phase: u64,
    is_open: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ThinkingPhase {
    is_thinking: bool,
    number: u64,
}

fn tile_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    TILE_ENTER
}

fn button_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    BUTTON_ENTER
}

fn call_status_of(status: StepStatus) -> CallStatus {
    match status {
        StepStatus::Running => CallStatus::Running,
        StepStatus::Done => CallStatus::Done,
        StepStatus::Failed => CallStatus::Failed,
        StepStatus::Upcoming | StepStatus::Skipped => CallStatus::Queued,
    }
}

fn is_thinking_status(run: &RunSnapshot) -> bool {
    let is_idle = run.status == RunStatus::Idle;
    let is_running = run.status == RunStatus::Running;
    is_idle || is_running
}

fn site_calls_of(run: &RunSnapshot) -> Vec<ToolCall> {
    let found = run.calls.iter().filter(|call| call.tool == SEARCH_TOOL);
    found.cloned().collect()
}

fn tool_call_of(run: &RunSnapshot) -> Option<ToolCall> {
    let found = run.calls.iter().find(|call| call.tool != SEARCH_TOOL);
    found.cloned()
}

fn site_of(call: &ToolCall) -> Option<ThinkingSite> {
    SITES.into_iter().find(|site| site.id == call.id)
}

fn thought_words_of(run: &RunSnapshot) -> String {
    if is_thinking_status(run) {
        return "Thinking".to_string();
    }
    let started = run.started_at.unwrap_or(0.0);
    let end = run.ended_at.unwrap_or(started);
    let elapsed = elapsed_of(run.timespan(), end);
    let duration = format_duration(elapsed);
    if run.status == RunStatus::Cancelled {
        return format!("Thought for {duration}, answered early");
    }
    format!("Thought for {duration}")
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

fn headline_look_of(is_thinking: bool) -> Look {
    if is_thinking {
        return cn([headline_look(), Look::new().animate(Animation::Pulse)]);
    }
    headline_look()
}

fn step_title_of(step: &PlanStep) -> String {
    if step.id != "search" {
        return step.title.clone();
    }
    if step.status == StepStatus::Running {
        return "Searching".to_string();
    }
    "Searched".to_string()
}

fn compare_call_of(step: &PlanStep, call: Option<ToolCall>) -> Option<ToolCall> {
    if step.id != "compare" {
        return None;
    }
    call
}

fn reasoning_frame_of(is_streaming: bool) -> Look {
    if is_streaming {
        return cn([reasoning_frame_look(), streaming_frame_look()]);
    }
    reasoning_frame_look()
}

fn step_of(run: &RunSnapshot, id: &str) -> PlanStep {
    let found = run.plan.iter().find(|step| step.id == id);
    found.cloned().unwrap_or_default()
}

fn plan_ids_of(run: &RunSnapshot) -> Vec<String> {
    run.plan.iter().map(|step| step.id.clone()).collect()
}

fn output_tokens_of(run: &RunSnapshot) -> usize {
    let tokens = run.usage.output_tokens;
    tokens as usize
}

fn open_of(choice: Option<OpenChoice>, phase: u64, is_thinking: bool) -> bool {
    let Some(choice) = choice else {
        return is_thinking;
    };
    if choice.phase != phase {
        return is_thinking;
    }
    choice.is_open
}

fn next_phase_of(phase: ThinkingPhase, is_thinking: bool) -> ThinkingPhase {
    if phase.is_thinking == is_thinking {
        return phase;
    }
    let number = phase.number + 1;
    ThinkingPhase {
        is_thinking,
        number,
    }
}

fn step_event(id: &str, status: StepStatus) -> RunEvent {
    let patch = PlanStepPatch {
        status: Some(status),
        ..PlanStepPatch::default()
    };
    RunEvent::StepUpdated {
        id: id.to_string(),
        patch,
    }
}

fn call_done_event(id: &str) -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(CallStatus::Done),
        ..ToolCallPatch::default()
    };
    RunEvent::CallUpdated {
        id: id.to_string(),
        patch,
    }
}

fn token_event() -> RunEvent {
    let added = AddedUsage {
        output_tokens: Some(1.0),
        ..AddedUsage::default()
    };
    RunEvent::UsageAdded(added)
}

fn script_step(after: u64, event: RunEvent) -> RunScriptStep {
    RunScriptStep { after, event }
}

fn plan_step_of(id: &str, title: &str) -> PlanStep {
    PlanStep {
        id: id.to_string(),
        title: title.to_string(),
        ..PlanStep::default()
    }
}

fn thinking_run() -> RunSnapshot {
    let plan = vec![
        plan_step_of("question", "Read the question"),
        plan_step_of("search", "Search"),
        plan_step_of("compare", "Compare the price lists"),
        plan_step_of("reason", "Work out the cheapest"),
    ];
    RunSnapshot {
        id: "thinking".to_string(),
        title: "Thinking".to_string(),
        plan,
        ..RunSnapshot::default()
    }
}

fn answer_run() -> RunSnapshot {
    RunSnapshot {
        id: "answer".to_string(),
        title: "Answer".to_string(),
        ..RunSnapshot::default()
    }
}

fn site_call_of(site: ThinkingSite) -> ToolCall {
    ToolCall {
        id: site.id.to_string(),
        tool: SEARCH_TOOL.to_string(),
        label: site.site.to_string(),
        status: CallStatus::Done,
        ..ToolCall::default()
    }
}

fn compare_call() -> ToolCall {
    let input = vec![
        ("pallets".to_string(), JsonValue::Number(50.0)),
        ("suppliers".to_string(), JsonValue::Number(3.0)),
    ];
    ToolCall {
        id: "compare".to_string(),
        tool: "compare_prices".to_string(),
        label: "Compared 3 price lists for 50 pallets".to_string(),
        status: CallStatus::Running,
        input: Some(input),
        ..ToolCall::default()
    }
}

fn thinking_script() -> Vec<RunScriptStep> {
    let started = RunEvent::RunStarted { title: None };
    let mut steps = vec![
        script_step(400, started),
        script_step(0, step_event("question", StepStatus::Running)),
        script_step(500, step_event("question", StepStatus::Done)),
        script_step(0, step_event("search", StepStatus::Running)),
    ];
    for site in SITES {
        let call = site_call_of(site);
        steps.push(script_step(SITE_MS, RunEvent::CallStarted(call)));
    }
    steps.push(script_step(200, step_event("search", StepStatus::Done)));
    steps.push(script_step(0, step_event("compare", StepStatus::Running)));
    steps.push(script_step(0, RunEvent::CallStarted(compare_call())));
    steps.push(script_step(1300, call_done_event("compare")));
    steps.push(script_step(0, step_event("compare", StepStatus::Done)));
    steps.push(script_step(0, step_event("reason", StepStatus::Running)));
    let reasoning_words = words_of(REASONING);
    for _ in &reasoning_words {
        steps.push(script_step(REASON_WORD_MS, token_event()));
    }
    steps.push(script_step(0, step_event("reason", StepStatus::Done)));
    let finished = RunEvent::RunFinished(RunOutcome::Done);
    steps.push(script_step(0, finished));
    steps
}

fn answer_script() -> Vec<RunScriptStep> {
    let started = RunEvent::RunStarted { title: None };
    let mut steps = vec![script_step(250, started)];
    let answer_words = words_of(ANSWER);
    for _ in &answer_words {
        steps.push(script_step(ANSWER_WORD_MS, token_event()));
    }
    let finished = RunEvent::RunFinished(RunOutcome::Done);
    steps.push(script_step(0, finished));
    steps
}

fn has_thinking_ended(run: &RunSnapshot) -> bool {
    let is_done = run.status == RunStatus::Done;
    let is_cancelled = run.status == RunStatus::Cancelled;
    is_done || is_cancelled
}

fn running_step_id_of(run: &RunSnapshot) -> Option<String> {
    let running = run
        .plan
        .iter()
        .find(|step| step.status == StepStatus::Running);
    running.map(|step| step.id.clone())
}

fn announcement_of(thinking: &RunSnapshot, answer: &RunSnapshot) -> String {
    if answer.status == RunStatus::Done {
        return "Answer ready".to_string();
    }
    if answer.status == RunStatus::Running {
        let thought = thought_words_of(thinking);
        return format!("{thought}. Answering");
    }
    let running = running_step_id_of(thinking);
    if running.as_deref() == Some("search") {
        return "Searching sources".to_string();
    }
    if running.as_deref() == Some("reason") {
        return "Reasoning".to_string();
    }
    if thinking.status == RunStatus::Running {
        return "Thinking".to_string();
    }
    String::new()
}

fn is_unfinished(step: &PlanStep) -> bool {
    let is_upcoming = step.status == StepStatus::Upcoming;
    let is_running = step.status == StepStatus::Running;
    is_upcoming || is_running
}

struct StepGlyph {
    key: Key,
    status: StepStatus,
}

component!(StepGlyph);

impl StepGlyph {
    #[track_caller]
    pub fn new(status: StepStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StepGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        if status == StepStatus::Skipped {
            return div()
                .look(Look::new().flex().size_4().flex_shrink_0())
                .child(
                    CircleDashedIcon::new()
                        .look(Look::new().text_color(theme().muted_foreground).size_4()),
                )
                .child(div().look(Look::new().sr_only()).child("Skipped"))
                .into_any_element();
        }
        let call_status = call_status_of(status);
        CallStatusMark::new().status(call_status).into_any_element()
    }
}

struct SiteTile {
    key: Key,
    call: ToolCall,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SiteTile);

impl SiteTile {
    #[track_caller]
    pub fn new(call: ToolCall, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            call,
            presence,
            motion,
        }
    }
}

impl RenderOnce for SiteTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            call,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let site = site_of(&call);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .when_some(site, |parent, site| {
                parent
                    .child(CompanyMark::new().seed(site.site).size(CompanyMarkSize::Sm))
                    .child(div().look(Look::new().sr_only()).child(site.site))
            })
            .carried(presence)
    }
}

struct SearchRow {
    key: Key,
    calls: Vec<ToolCall>,
}

component!(SearchRow);

impl SearchRow {
    #[track_caller]
    pub fn new(calls: Vec<ToolCall>) -> Self {
        Self {
            key: Key::here(),
            calls,
        }
    }
}

impl RenderOnce for SearchRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { calls, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let tile_motion = tile_motion_of(should_reduce_motion());
        let rows = use_presence_list(
            window,
            cx,
            &calls,
            |call: &ToolCall| call.id.clone(),
            PresenceMode::Sync,
        );
        let list_rows = rows.rows();
        let count = calls.len();
        let count_value = count as f64;
        let noun = noun_of(count, "source", None);
        div()
            .look(
                Look::new()
                    .flex()
                    .min_w_0()
                    .flex_wrap()
                    .items_center()
                    .gap_1p5()
                    .pl_6(),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1())
                    .role(Role::List)
                    .aria_label("Sources found")
                    .children(list_rows.into_iter().map(|row| {
                        SiteTile::new(row.item, row.presence, tile_motion).key(row.key.clone())
                    })),
            )
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(MotionNumber::new().value(count_value))
                    .child(format!(" {noun}")),
            )
    }
}

struct ToolRow {
    key: Key,
    call: ToolCall,
}

component!(ToolRow);

impl ToolRow {
    #[track_caller]
    pub fn new(call: ToolCall) -> Self {
        Self {
            key: Key::here(),
            call,
        }
    }
}

impl RenderOnce for ToolRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { call, .. } = self;

        let is_running = call.status == CallStatus::Running;
        div()
            .look(
                Look::new()
                    .flex()
                    .min_w_0()
                    .items_baseline()
                    .gap_2()
                    .pl_6()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .font_family(MONO),
                    )
                    .child(call.tool.clone()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().foreground.opacity(0.8))
                            .min_w_0()
                            .truncate(),
                    )
                    .child(call.label.clone()),
            )
            .child(
                LiveDuration::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .ml_auto()
                            .flex_shrink_0(),
                    )
                    .item(call.timespan())
                    .is_running(is_running),
            )
    }
}

struct ReasoningRow {
    key: Key,
    shown: usize,
    is_streaming: bool,
}

component!(ReasoningRow);

impl ReasoningRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            shown: 0,
            is_streaming: false,
        }
    }

    pub fn shown(mut self, shown: usize) -> Self {
        self.shown = shown;
        self
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }
}

impl RenderOnce for ReasoningRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            shown,
            is_streaming,
            ..
        } = self;

        let frame_look = reasoning_frame_of(is_streaming);
        div().look(Look::new().pl_6()).child(
            div().look(frame_look).child(
                div().child(
                    StreamedWords::new()
                        .words(words_of(REASONING))
                        .shown(shown)
                        .is_streaming(is_streaming)
                        .keeps_place(false),
                ),
            ),
        )
    }
}

struct ThinkingStepRow {
    key: Key,
    step_id: String,
    run: RunSnapshot,
}

component!(ThinkingStepRow);

impl ThinkingStepRow {
    #[track_caller]
    pub fn new(run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            step_id: String::new(),
            run,
        }
    }

    pub fn step_id(mut self, step_id: impl Into<String>) -> Self {
        self.step_id = step_id.into();
        self
    }
}

impl RenderOnce for ThinkingStepRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { step_id, run, .. } = self;

        let step = step_of(&run, &step_id);
        let site_calls = site_calls_of(&run);
        let tool_call = tool_call_of(&run);
        let compare_call = compare_call_of(&step, tool_call);
        let is_search = step.id == "search";
        let is_reason = step.id == "reason";
        let has_sites = !site_calls.is_empty();
        let shows_search = is_search && has_sites;
        let shown_reasoning = output_tokens_of(&run);
        let has_reasoning = shown_reasoning > 0;
        let shows_reasoning = is_reason && has_reasoning;
        let is_streaming = step.status == StepStatus::Running;
        let title = step_title_of(&step);
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(px(13.0)),
                    )
                    .child(
                        Swap::new()
                            .look(Look::new().size_4().flex_shrink_0())
                            .swap_key(step.status.name())
                            .content(move || StepGlyph::new(step.status)),
                    )
                    .child(div().look(Look::new().min_w_0().truncate()).child(title)),
            )
            .child(
                AnimatedSize::new()
                    .when(shows_search, |parent| {
                        parent.child(SearchRow::new(site_calls))
                    })
                    .when_some(compare_call, |parent, call| {
                        parent.child(ToolRow::new(call))
                    })
                    .when(shows_reasoning, |parent| {
                        parent.child(
                            ReasoningRow::new()
                                .shown(shown_reasoning)
                                .is_streaming(is_streaming),
                        )
                    }),
            )
    }
}

struct ThinkingBlock {
    key: Key,
    run: RunSnapshot,
    on_answer_now: EventHandler<()>,
}

component!(ThinkingBlock);

impl ThinkingBlock {
    #[track_caller]
    pub fn new(run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            run,
            on_answer_now: Callback::new(|_| {}),
        }
    }

    pub fn on_answer_now(mut self, on_answer_now: impl Fn(()) + 'static) -> Self {
        self.on_answer_now = Callback::new(on_answer_now);
        self
    }
}

impl RenderOnce for ThinkingBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            run, on_answer_now, ..
        } = self;

        let is_thinking = is_thinking_status(&run);
        let open_choice = use_signal(window, cx, || None::<OpenChoice>);
        let first_phase = ThinkingPhase {
            is_thinking,
            number: 0,
        };
        let phase = use_hook(window, cx, || CopyValue::new(first_phase));
        let next_phase = next_phase_of(*phase.peek(), is_thinking);
        phase.set(next_phase);
        let is_open = open_of(open_choice(), next_phase.number, is_thinking);
        let panel_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let button_motion = button_motion_of(should_reduce_motion());
        let answer_presence = use_presence(window, cx, is_thinking, button_motion);
        let headline = thought_words_of(&run);
        let own_headline_look = headline_look_of(is_thinking);
        let has_started = run.started_at.is_some();
        let shows_clock = is_thinking && has_started;
        let chevron_turn = chevron_turn_of(is_open);
        let own_chevron_look = cn([chevron_look(), chevron_turn]);
        let expanded = is_open.to_string();
        let step_ids = plan_ids_of(&run);
        let choice = OpenChoice {
            phase: next_phase.number,
            is_open: !is_open,
        };
        div()
            .look(block_look())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        html::button()
                            .look(header_button_look())
                            .aria_expanded(expanded == "true")
                            .on_click(move |_| open_choice.set(Some(choice)))
                            .child(
                                BrainIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .size_4()
                                        .flex_shrink_0(),
                                ),
                            )
                            .child(
                                div()
                                    .look(own_headline_look)
                                    .child(WordRoll::new().text(headline)),
                            )
                            .when(shows_clock, |parent| {
                                parent.child(
                                    LiveDuration::new()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .item(run.timespan())
                                        .is_running(is_thinking),
                                )
                            })
                            .child(ChevronDownIcon::new().look(own_chevron_look)),
                    )
                    .when(answer_presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([Look::new().flex(), answer_presence.look()]))
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .on_click(move |_| on_answer_now.call(()))
                                        .child("Answer now"),
                                )
                                .carried(answer_presence),
                        )
                    }),
            )
            .child(
                Fold::new().open(is_open).id(panel_id).child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col()
                                .gap_2p5()
                                .px_2()
                                .pt_1p5()
                                .pb_2(),
                        )
                        .role(Role::List)
                        .children(step_ids.into_iter().map(|id| {
                            ThinkingStepRow::new(run.clone())
                                .key(id.clone())
                                .step_id(id.clone())
                        })),
                ),
            )
    }
}

pub struct Answer04 {
    key: Key,
}

component!(Answer04);
ndekoui_gpui::default_new!(Answer04);

#[allow(dead_code)]
impl Answer04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Answer04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_cut = use_signal(window, cx, || false);
        let view_options = InViewOptions {
            amount: IN_VIEW_AMOUNT,
            ..InViewOptions::default()
        };
        let view = use_in_view_within(window, cx, view_options);
        let kept = use_kept_height(window, cx);
        let in_view = view.is_in_view();
        let cut = is_cut();
        let is_thinking_active = in_view && !cut;
        let thinking_options = RunScriptOptions {
            is_active: is_thinking_active,
            ..RunScriptOptions::new(thinking_run())
        };
        let thinking = use_run_script(window, cx, thinking_script(), thinking_options);
        let has_ended = has_thinking_ended(&thinking.snapshot);
        let is_answer_active = in_view && has_ended;
        let answer_options = RunScriptOptions {
            is_active: is_answer_active,
            ..RunScriptOptions::new(answer_run())
        };
        let answer = use_run_script(window, cx, answer_script(), answer_options);
        let answer_shown = output_tokens_of(&answer.snapshot);
        let is_answering = answer.snapshot.status == RunStatus::Running;
        let has_answer = answer_shown > 0;
        let announcement = announcement_of(&thinking.snapshot, &answer.snapshot);
        let thinking_store = thinking.store.clone();
        let answer_now = {
            let is_cut = is_cut.clone();
            move |()| {
                let snapshot = thinking_store.snapshot();
                let unfinished = snapshot.plan.iter().filter(|step| is_unfinished(step));
                for step in unfinished {
                    thinking_store.dispatch(step_event(&step.id, StepStatus::Skipped));
                }
                let running_calls = snapshot
                    .calls
                    .iter()
                    .filter(|call| call.status == CallStatus::Running);
                for call in running_calls {
                    thinking_store.dispatch(call_done_event(&call.id));
                }
                thinking_store.dispatch(RunEvent::RunFinished(RunOutcome::Cancelled));
                is_cut.set(true);
            }
        };
        let restart_thinking = thinking.restart.clone();
        let restart_answer = answer.restart.clone();
        let replay = move |()| {
            is_cut.set(false);
            restart_thinking.call(());
            restart_answer.call(());
        };
        div()
            .look(cn([root_look(), Look::new().min_h(kept.min_height())]))
            .child(
                div()
                    .look(Look::new().flex().justify_end())
                    .child(div().look(question_bubble_look()).child(QUESTION)),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2p5())
                    .child(LabTile::new(LabId::Anthropic).look(Look::new().mt_1p5()))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_3())
                            .child(
                                ClockGate::new().is_active(in_view).child(
                                    ThinkingBlock::new(thinking.snapshot.clone())
                                        .on_answer_now(answer_now),
                                ),
                            )
                            .child(AnimatedSize::new().when(has_answer, |parent| {
                                parent.child(
                                    div()
                                        .look(Look::new().text_sm().line_height(relative(1.625)))
                                        .child(
                                            StreamedWords::new()
                                                .words(words_of(ANSWER))
                                                .shown(answer_shown)
                                                .is_streaming(is_answering)
                                                .keeps_place(false),
                                        ),
                                )
                            })),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mt_neg_2()
                            .flex()
                            .h_7()
                            .items_center()
                            .justify_end(),
                    )
                    .child(
                        ReplayButton::new()
                            .is_shown(answer.is_finished)
                            .on_replay(replay)
                            .label("Ask again"),
                    ),
            )
            .child(LiveRegion::new().message(announcement))
            .child(view.probe())
            .child(kept.probe())
    }
}
