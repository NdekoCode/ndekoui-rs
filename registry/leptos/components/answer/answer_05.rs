use std::sync::LazyLock;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::tachys::html::node_ref::NodeRefContainer;
use leptos::web_sys::Element;
use ndekoui_leptos::icons::{CheckIcon, LoaderIcon, RotateCcwIcon};
use ndekoui_leptos::json::JsonValue;
use ndekoui_leptos::motion::{
    BoxSides, CubicBezier, DragDirection, DragElastic, DragLimits, DragNode, DragOptions, PanInfo,
    PresenceMode, PresenceMotion, PresenceNode, PresenceRow, Target, Transition, use_drag,
    use_entering_presence_list, use_layout_slide, use_measured_size, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_agent_run::{RunScriptOptions, RunScriptStep, use_run_script};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::agent_run::{
    CallStatus, RunEvent, RunOutcome, RunSnapshot, RunStatus, Timespan, ToolCall, ToolCallPatch,
    format_duration,
};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::speech_envelope::noise_at;
use crate::components::lib::words::{count_of, words_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::brand_tile::BrandTileSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chip::Chip;
use crate::components::ui::letter_tile::LetterTile;
use crate::components::ui::live_duration::{ClockGate, LiveDuration};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::streamed_text::StreamedWords;
use crate::components::ui::switch::Switch;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

use super::parts::in_view::use_in_view;
use super::parts::lab_tile::LabTile;
use super::parts::labs::LabId;
use super::parts::use_container_width::container_width_of;

const ROOT: &str = "bg-card hairline-ring ring-border flex w-full max-w-[52rem] flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const PROMPT_BAR: &str = "bg-foreground/[0.04] dark:bg-foreground/[0.06] flex flex-wrap items-center gap-x-3 gap-y-2 rounded-xl py-2 ps-3.5 pe-2";

const COLUMN: &str = "hairline-ring flex min-w-0 flex-col gap-3 rounded-xl p-3 transition-[background-color,box-shadow] duration-200";

const PROMPT: &str = "Write a two-sentence note telling customers about the new pallet fee.";

const LETTERS: [&str; 3] = ["A", "B", "C"];

const TOKENS_PER_WORD: f64 = 1.33;

const SWIPE_DISTANCE: f64 = 56.0;

const SWIPE_SPEED: f64 = 400.0;

/// The share of the piece on screen that plays the round.
const IN_VIEW_SHARE: f64 = 0.3;

/// The frame's width until it is measured, as on the server.
const FALLBACK_WIDTH: f64 = 720.0;

const YOUR_PICK: &str = "Your pick";

const NO_WAIT: &str = "0.0s";

/// Motion's ease for a transition that gives only a duration.
const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const LAYOUT_TRANSITION: Transition = Transition::spring(0.35, 0.0);

const VERDICT_PRESENCE: PresenceMotion = PresenceMotion {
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
        ..Target::NONE
    },
    transition: Transition::tween(0.15, EASE_OUT),
    delay: 0.0,
    exit_transition: Transition::tween(0.15, EASE_OUT),
    exit_delay: 0.0,
};

/// A tab's answer fades in as it mounts.
const PANEL_PRESENCE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    transition: Transition::tween(0.18, EASE_OUT),
    delay: 0.0,
    exit_transition: Transition::Instant,
    exit_delay: 0.0,
};

/// A model of the arena, with the answer it streams.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ArenaModel {
    id: &'static str,
    name: &'static str,
    lab: LabId,
    /// How long the model waits before its first word.
    first_token_ms: u64,
    /// How long each next word takes.
    word_ms: u64,
    /// Dollars per million output tokens.
    price_per_million: f64,
    answer: &'static str,
}

const LUMEN: ArenaModel = ArenaModel {
    id: "claude-sonnet",
    name: "Claude Sonnet",
    lab: LabId::Anthropic,
    first_token_ms: 450,
    word_ms: 75,
    price_per_million: 15.0,
    answer: "From 1 October, orders of 40 pallets or more are billed a flat 18.40 EUR per pallet. Smaller orders keep the tiered rate they have today, so nothing changes for most of you.",
};

const QUARRY: ArenaModel = ArenaModel {
    id: "gpt",
    name: "GPT",
    lab: LabId::OpenAi,
    first_token_ms: 1100,
    word_ms: 45,
    price_per_million: 24.0,
    answer: "Bulk orders of 40 pallets and up move to one flat fee of 18.40 EUR per pallet on 1 October. If you order fewer pallets, your current rates stay exactly as they are.",
};

const HALDEN: ArenaModel = ArenaModel {
    id: "gemini-pro",
    name: "Gemini Pro",
    lab: LabId::Google,
    first_token_ms: 300,
    word_ms: 110,
    price_per_million: 6.0,
    answer: "We are simplifying pallet pricing. Starting 1 October, every order of 40 pallets or more costs 18.40 EUR per pallet, and smaller orders keep their tiers.",
};

/// How many models answer each round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ContenderCount {
    Two,
    Three,
}

impl ContenderCount {
    fn contenders(self) -> Vec<ArenaModel> {
        match self {
            Self::Two => vec![LUMEN, QUARRY],
            Self::Three => vec![LUMEN, QUARRY, HALDEN],
        }
    }

    /// Two columns need about 480px to read, three about 640px; below that
    /// the piece switches to tabs.
    fn columns_min_width(self) -> f64 {
        match self {
            Self::Two => 480.0,
            Self::Three => 640.0,
        }
    }

    fn value(self) -> &'static str {
        match self {
            Self::Two => "2",
            Self::Three => "3",
        }
    }

    fn seed(self) -> f64 {
        match self {
            Self::Two => 2.0,
            Self::Three => 3.0,
        }
    }

    fn columns_class(self) -> &'static str {
        match self {
            Self::Two => "grid-cols-2",
            Self::Three => "grid-cols-3",
        }
    }
}

fn count_from(value: &str) -> ContenderCount {
    if value == "3" {
        return ContenderCount::Three;
    }
    ContenderCount::Two
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ArenaVote {
    Pick(&'static str),
    Tie,
    Bad,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Standing {
    wins: u32,
    ties: u32,
}

type Standings = Vec<(&'static str, Standing)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ColumnStatus {
    Waiting,
    Streaming,
    Done,
}

impl ColumnStatus {
    fn key(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Streaming => "streaming",
            Self::Done => "done",
        }
    }

    fn word(self) -> &'static str {
        match self {
            Self::Waiting => "Waiting",
            Self::Streaming => "Answering",
            Self::Done => "Done",
        }
    }
}

/// What the panel under the answers shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Stage {
    Vote,
    Result,
}

#[derive(Clone, Debug, PartialEq)]
struct VoteOption {
    key: &'static str,
    label: String,
    vote: ArenaVote,
}

fn words_shown_of(call: Option<&ToolCall>) -> usize {
    let Some(call) = call else {
        return 0;
    };
    let Some(JsonValue::Object(members)) = &call.output else {
        return 0;
    };
    let words = members.iter().find(|(key, _)| key == "words");
    let Some((_, JsonValue::Number(count))) = words else {
        return 0;
    };
    *count as usize
}

fn call_of<'a>(run: &'a RunSnapshot, model_id: &str) -> Option<&'a ToolCall> {
    run.calls.iter().find(|call| call.id == model_id)
}

fn owned_call_of(run: &RunSnapshot, model_id: &str) -> Option<ToolCall> {
    let call = call_of(run, model_id);
    call.cloned()
}

fn status_of(call: Option<&ToolCall>) -> ColumnStatus {
    let Some(call) = call else {
        return ColumnStatus::Waiting;
    };
    if call.status == CallStatus::Done {
        return ColumnStatus::Done;
    }
    ColumnStatus::Streaming
}

fn tokens_of(words: usize) -> u64 {
    let count = words as f64;
    let tokens = count * TOKENS_PER_WORD;
    let rounded = tokens.round();
    rounded as u64
}

static COST: LazyLock<Option<NumberFormat>> = LazyLock::new(cost_format);

fn cost_format() -> Option<NumberFormat> {
    let options = NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        minimum_fraction_digits: Some(4),
        maximum_fraction_digits: Some(4),
        ..NumberFormatOptions::new()
    };
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    format.ok()
}

fn cost_of(tokens: u64, price_per_million: f64) -> String {
    let token_count = tokens as f64;
    let millions = token_count / 1_000_000.0;
    let cost = millions * price_per_million;
    let Some(format) = COST.as_ref() else {
        return String::new();
    };
    format.format(cost)
}

fn first_token_text_of(run: &RunSnapshot, call: &ToolCall) -> String {
    let run_start = run.started_at.unwrap_or(0.0);
    let call_start = call.started_at.unwrap_or(run_start);
    let wait = call_start - run_start;
    format_duration(wait)
}

fn letter_of(index: usize) -> &'static str {
    let Some(letter) = LETTERS.get(index) else {
        return "A";
    };
    letter
}

fn blind_name_of(index: usize) -> String {
    let letter = letter_of(index);
    format!("Model {letter}")
}

fn label_of(model: ArenaModel, index: usize, is_revealed: bool) -> String {
    if is_revealed {
        return model.name.to_string();
    }
    blind_name_of(index)
}

fn index_of(models: &[ArenaModel], model_id: &str) -> usize {
    let found = models.iter().position(|model| model.id == model_id);
    found.unwrap_or(0)
}

fn index_signal_of(models: Signal<Vec<ArenaModel>>, model_id: &'static str) -> Signal<usize> {
    Signal::derive(move || models.with(|all| index_of(all, model_id)))
}

fn verdict_of(vote: Option<ArenaVote>, model_id: &str) -> Option<&'static str> {
    let vote = vote?;
    match vote {
        ArenaVote::Tie => Some("Tie"),
        ArenaVote::Bad => Some("Bad"),
        ArenaVote::Pick(picked) => pick_verdict_of(picked, model_id),
    }
}

fn pick_verdict_of(picked: &str, model_id: &str) -> Option<&'static str> {
    if picked == model_id {
        return Some(YOUR_PICK);
    }
    None
}

fn verdict_color_of(verdict: &str) -> &'static str {
    if verdict == YOUR_PICK {
        return "var(--primary)";
    }
    "var(--muted-foreground)"
}

fn column_surface_of(is_picked: bool) -> &'static str {
    if is_picked {
        return "bg-primary/[0.05] ring-primary/30";
    }
    "bg-foreground/[0.025] dark:bg-foreground/[0.04] ring-transparent"
}

fn pick_name_of(model: ArenaModel, index: usize, is_revealed: bool) -> String {
    if is_revealed {
        return model.name.to_string();
    }
    let letter = letter_of(index);
    letter.to_string()
}

fn pick_verb_of(is_pair: bool) -> &'static str {
    if is_pair {
        return "is better";
    }
    "is best"
}

fn bad_label_of(is_pair: bool) -> &'static str {
    if is_pair {
        return "Both bad";
    }
    "All bad"
}

fn vote_options_of(models: &[ArenaModel], is_revealed: bool) -> Vec<VoteOption> {
    let is_pair = models.len() == 2;
    let verb = pick_verb_of(is_pair);
    let mut options = Vec::new();
    for (index, model) in models.iter().enumerate() {
        let name = pick_name_of(*model, index, is_revealed);
        options.push(VoteOption {
            key: model.id,
            label: format!("{name} {verb}"),
            vote: ArenaVote::Pick(model.id),
        });
    }
    options.push(VoteOption {
        key: "tie",
        label: "Tie".to_string(),
        vote: ArenaVote::Tie,
    });
    let bad_label = bad_label_of(is_pair);
    options.push(VoteOption {
        key: "bad",
        label: bad_label.to_string(),
        vote: ArenaVote::Bad,
    });
    options
}

fn option_label_of(options: &[VoteOption], key: &str) -> String {
    let found = options.iter().find(|option| option.key == key);
    let Some(option) = found else {
        return String::new();
    };
    option.label.clone()
}

fn result_line_of(vote: ArenaVote, models: &[ArenaModel]) -> String {
    let picked_id = match vote {
        ArenaVote::Tie => return "You called it a tie".to_string(),
        ArenaVote::Bad => return "You marked every answer as bad".to_string(),
        ArenaVote::Pick(picked_id) => picked_id,
    };
    let picked = models.iter().find(|model| model.id == picked_id);
    let name = picked.map_or("a model", |model| model.name);
    format!("You picked {name}")
}

fn standing_of(standings: &[(&'static str, Standing)], model_id: &str) -> Standing {
    let found = standings.iter().find(|(id, _)| *id == model_id);
    let Some((_, standing)) = found else {
        return Standing::default();
    };
    *standing
}

/// Most wins first, then most ties, then by name.
fn by_standing(
    first: &(ArenaModel, Standing),
    second: &(ArenaModel, Standing),
) -> std::cmp::Ordering {
    let wins = second.1.wins.cmp(&first.1.wins);
    let ties = second.1.ties.cmp(&first.1.ties);
    let first_name = first.0.name.to_lowercase();
    let second_name = second.0.name.to_lowercase();
    let names = first_name.cmp(&second_name);
    let by_wins = wins.then(ties);
    by_wins.then(names)
}

fn standing_order_of(
    models: &[ArenaModel],
    standings: &[(&'static str, Standing)],
) -> Vec<ArenaModel> {
    let mut rows = Vec::new();
    for model in models {
        let standing = standing_of(standings, model.id);
        rows.push((*model, standing));
    }
    rows.sort_by(by_standing);
    let mut order = Vec::new();
    for (model, _) in rows {
        order.push(model);
    }
    order
}

fn rounds_line_of(rounds: usize) -> String {
    if rounds == 0 {
        return "No rounds yet".to_string();
    }
    count_of(rounds, "round", None)
}

fn step_index(current: isize, step: isize, count: usize) -> usize {
    let moved = current + step;
    let length = count as isize;
    let last = length - 1;
    let bounded = last.min(moved);
    let index = bounded.max(0);
    index as usize
}

/// The id of the tab `step` away from the one shown, kept inside the row.
fn stepped_id_of(models: &[ArenaModel], active_id: &str, step: isize) -> Option<&'static str> {
    let found = models.iter().position(|model| model.id == active_id);
    let current = found.map_or(-1, |index| index as isize);
    let next = step_index(current, step, models.len());
    let model = models.get(next)?;
    Some(model.id)
}

fn model_by_id(models: &[ArenaModel], model_id: &str) -> Option<ArenaModel> {
    let found = models.iter().find(|model| model.id == model_id);
    found.copied()
}

fn drag_of(should_reduce_motion: bool) -> Option<DragDirection> {
    if should_reduce_motion {
        return None;
    }
    Some(DragDirection::X)
}

fn swipe_limits() -> DragLimits {
    let sides = BoxSides {
        left: Some(0.0),
        right: Some(0.0),
        ..BoxSides::default()
    };
    DragLimits::Sides(sides)
}

/// 1 for a swipe to the next answer, -1 for the previous one, 0 for none.
fn swipe_step_of(info: &PanInfo) -> isize {
    let is_far_left = info.offset.x < -SWIPE_DISTANCE;
    let is_fast_left = info.velocity.x < -SWIPE_SPEED;
    let is_far_right = info.offset.x > SWIPE_DISTANCE;
    let is_fast_right = info.velocity.x > SWIPE_SPEED;
    let goes_next = is_far_left || is_fast_left;
    let goes_previous = is_far_right || is_fast_right;
    if goes_next {
        return 1;
    }
    if goes_previous {
        return -1;
    }
    0
}

fn panel_style_of(look: &str) -> String {
    format!("touch-action:pan-y;{look}")
}

struct Timed {
    at: u64,
    event: RunEvent,
}

fn words_output_of(words: usize) -> JsonValue {
    let count = words as f64;
    JsonValue::object([("words", JsonValue::from(count))])
}

fn timeline_of(model: &ArenaModel) -> Vec<Timed> {
    let words = words_of(model.answer);
    let first_call = ToolCall {
        id: model.id.to_string(),
        tool: "generate".to_string(),
        label: model.name.to_string(),
        status: CallStatus::Running,
        output: Some(words_output_of(1)),
        ..ToolCall::default()
    };
    let mut timed = vec![Timed {
        at: model.first_token_ms,
        event: RunEvent::CallStarted(first_call),
    }];
    let mut at = model.first_token_ms;
    for shown in 2..=words.len() {
        at += model.word_ms;
        let patch = ToolCallPatch {
            output: Some(words_output_of(shown)),
            ..ToolCallPatch::default()
        };
        let id = model.id.to_string();
        let event = RunEvent::CallUpdated { id, patch };
        timed.push(Timed { at, event });
    }
    at += model.word_ms;
    let done = ToolCallPatch {
        status: Some(CallStatus::Done),
        ..ToolCallPatch::default()
    };
    let id = model.id.to_string();
    let event = RunEvent::CallUpdated { id, patch: done };
    timed.push(Timed { at, event });
    timed
}

/// Every model streams on its own clock; the script interleaves them in the
/// order a backend would send them.
fn round_script_of(count: ContenderCount) -> Vec<RunScriptStep> {
    let contenders = count.contenders();
    let mut timed = Vec::new();
    for model in &contenders {
        let model_timeline = timeline_of(model);
        timed.extend(model_timeline);
    }
    timed.sort_by_key(|item| item.at);
    let mut steps = vec![RunScriptStep {
        after: 500,
        event: RunEvent::RunStarted { title: None },
    }];
    let mut previous_at = 0;
    for item in timed {
        let gap = item.at - previous_at;
        steps.push(RunScriptStep {
            after: gap,
            event: item.event,
        });
        previous_at = item.at;
    }
    steps.push(RunScriptStep {
        after: 0,
        event: RunEvent::RunFinished(RunOutcome::Done),
    });
    steps
}

fn round_run() -> RunSnapshot {
    RunSnapshot {
        id: "arena-round".to_string(),
        title: "Arena round".to_string(),
        ..RunSnapshot::default()
    }
}

fn permutations_of(models: &[ArenaModel]) -> Vec<Vec<ArenaModel>> {
    if models.len() <= 1 {
        return vec![models.to_vec()];
    }
    let mut permutations = Vec::new();
    for (index, model) in models.iter().enumerate() {
        let mut rest = models.to_vec();
        rest.remove(index);
        for tail in permutations_of(&rest) {
            let mut permutation = vec![*model];
            permutation.extend(tail);
            permutations.push(permutation);
        }
    }
    permutations
}

/// A steady shuffle, so the server and the browser draw the same order for
/// a round.
fn order_of(count: ContenderCount, round: u32) -> Vec<ArenaModel> {
    let contenders = count.contenders();
    let permutations = permutations_of(&contenders);
    let draw = noise_at(f64::from(round), count.seed());
    let length = permutations.len() as f64;
    let scaled = draw * length;
    let index = scaled.floor() as usize;
    let permutation = permutations.get(index).cloned();
    permutation.unwrap_or(contenders)
}

fn empty_standings(count: ContenderCount) -> Standings {
    let contenders = count.contenders();
    let mut standings = Vec::new();
    for model in contenders {
        standings.push((model.id, Standing::default()));
    }
    standings
}

fn is_winner_of(vote: ArenaVote, model_id: &str) -> bool {
    let ArenaVote::Pick(picked) = vote else {
        return false;
    };
    picked == model_id
}

fn counted_after(count: u32, is_counted: bool) -> u32 {
    if is_counted {
        return count + 1;
    }
    count
}

fn with_vote(
    standings: &[(&'static str, Standing)],
    vote: ArenaVote,
    models: &[ArenaModel],
) -> Standings {
    let mut next = Vec::new();
    for model in models {
        let current = standing_of(standings, model.id);
        let is_winner = is_winner_of(vote, model.id);
        let is_tie = vote == ArenaVote::Tie;
        let standing = Standing {
            wins: counted_after(current.wins, is_winner),
            ties: counted_after(current.ties, is_tie),
        };
        next.push((model.id, standing));
    }
    next
}

fn is_call_done(run: &RunSnapshot, model_id: &str) -> bool {
    let call = call_of(run, model_id);
    call.is_some_and(|call| call.status == CallStatus::Done)
}

fn is_round_done(run: &RunSnapshot, models: &[ArenaModel]) -> bool {
    models.iter().all(|model| is_call_done(run, model.id))
}

fn announcement_of(
    run: &RunSnapshot,
    is_done: bool,
    vote: Option<ArenaVote>,
    models: &[ArenaModel],
) -> String {
    if let Some(vote) = vote {
        let result = result_line_of(vote, models);
        return format!("{result}. The leaderboard is updated");
    }
    if is_done {
        return "Every answer is in. Vote for the better one".to_string();
    }
    if run.status == RunStatus::Running {
        return "The models are answering".to_string();
    }
    String::new()
}

fn count_segments() -> Vec<Segment> {
    vec![Segment::new("2", "2 models"), Segment::new("3", "3 models")]
}

fn stages_of(can_vote: bool, vote: Option<ArenaVote>) -> Vec<Stage> {
    let mut stages = Vec::new();
    if can_vote {
        stages.push(Stage::Vote);
    }
    if vote.is_some() {
        stages.push(Stage::Result);
    }
    stages
}

/// What a leaving panel keeps showing: the fresh value while there is one,
/// else the last, as `AnimatePresence` keeps a leaving child as it was.
fn held_of<T: Clone + Default>(fresh: Option<T>, last: Option<&T>) -> T {
    if let Some(value) = fresh {
        return value;
    }
    let Some(value) = last else {
        return T::default();
    };
    value.clone()
}

fn tab_id_of(active_id: Option<&'static str>, models: &[ArenaModel]) -> &'static str {
    if let Some(id) = active_id {
        return id;
    }
    let first = models.first();
    first.map_or("", |model| model.id)
}

fn status_glyph_of(status: ColumnStatus) -> AnyView {
    match status {
        ColumnStatus::Streaming => {
            view! { <LoaderIcon class="text-muted-foreground size-3.5 animate-spin" /> }.into_any()
        }
        ColumnStatus::Done => {
            view! { <CheckIcon class="text-success-foreground size-3.5" /> }.into_any()
        }
        ColumnStatus::Waiting => {
            view! { <span class="bg-muted-foreground/50 size-1.5 rounded-full"></span> }.into_any()
        }
    }
}

fn mark_of(model: ArenaModel, index: usize, is_revealed: bool) -> AnyView {
    if is_revealed {
        return view! { <LabTile lab=model.lab /> }.into_any();
    }
    let letter = letter_of(index);
    let initial = letter.to_string();
    view! { <LetterTile initial=initial /> }.into_any()
}

/// The column's status as a glyph, with its word for screen readers.
#[component]
fn StatusMark(#[prop(into)] status: Signal<ColumnStatus>) -> impl IntoView {
    let status_key = Signal::derive(move || {
        let current = status.get();
        let key = current.key();
        key.to_string()
    });
    let glyph = move || status_glyph_of(status.get());
    let word = move || {
        let current = status.get();
        current.word()
    };
    view! {
        <span class="inline-flex shrink-0">
            <Swap swap_key=status_key class="size-3.5 justify-center">
                {glyph}
            </Swap>
            <span class="sr-only">{word}</span>
        </span>
    }
}

/// The model's letter while the round is blind, its lab once revealed.
#[component]
fn ModelMark(model: ArenaModel, index: Signal<usize>, is_revealed: Signal<bool>) -> impl IntoView {
    let mark_key = Signal::derive(move || {
        let revealed = is_revealed.get();
        revealed.to_string()
    });
    let mark = move || mark_of(model, index.get(), is_revealed.get());
    view! { <Swap swap_key=mark_key>{mark}</Swap> }
}

/// How long the model took to its first word, and what its answer counts
/// and costs so far.
#[component]
fn ColumnMeters(
    model: ArenaModel,
    run: Signal<RunSnapshot>,
    #[prop(into)] call: Signal<Option<ToolCall>>,
    words: Signal<usize>,
) -> impl IntoView {
    let tokens = Signal::derive(move || tokens_of(words.get()));
    let cost = move || cost_of(tokens.get(), model.price_per_million);
    let started_at = Memo::new(move |_| run.with(|run| run.started_at));
    let has_started = move || started_at.get().is_some();
    let first_token = move || {
        let current = call.get()?;
        let text = run.with(|run| first_token_text_of(run, &current));
        Some(text)
    };
    let shows_wait_clock = move || {
        let has_first_token = call.with(Option::is_some);
        let is_started = has_started();
        !has_first_token && is_started
    };
    let is_run_going = Signal::derive(move || run.with(|run| run.status == RunStatus::Running));
    let run_span = Signal::derive(move || Timespan {
        started_at: started_at.get(),
        ended_at: None,
    });
    let not_started = move || {
        let is_unstarted = !has_started();
        is_unstarted.then_some(NO_WAIT)
    };
    view! {
        <dl class="text-muted-foreground grid grid-cols-3 gap-1 text-[11px]">
            <div class="flex min-w-0 flex-col">
                <dt class="truncate">"First token"</dt>
                <dd class="text-foreground tabular-nums">
                    {first_token}
                    <Show when=shows_wait_clock>
                        <LiveDuration item=run_span is_running=is_run_going class="text-muted-foreground" />
                    </Show>
                    {not_started}
                </dd>
            </div>
            <div class="flex min-w-0 flex-col">
                <dt class="truncate">"Tokens"</dt>
                <dd class="text-foreground tabular-nums">{move || tokens.get()}</dd>
            </div>
            <div class="flex min-w-0 flex-col">
                <dt class="truncate">"Cost"</dt>
                <dd class="text-foreground tabular-nums">{cost}</dd>
            </div>
        </dl>
    }
}

/// The verdict a vote gives the column.
#[component]
fn VerdictChip(verdict: &'static str, presence: PresenceRow) -> impl IntoView {
    let presence = use_row_presence(presence, VERDICT_PRESENCE);
    let color = verdict_color_of(verdict);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            <Chip color=color>{verdict}</Chip>
        </span>
    }
}

/// One model's answer as it streams, with its meters and the verdict once
/// the round is voted.
#[component]
fn ArenaColumn(
    model: ArenaModel,
    index: Signal<usize>,
    run: Signal<RunSnapshot>,
    is_revealed: Signal<bool>,
    vote: Signal<Option<ArenaVote>>,
    /// In tabs the tab names the model, so the column leaves its header out.
    #[prop(default = true)]
    shows_header: bool,
) -> impl IntoView {
    let call = Memo::new(move |_| run.with(|run| owned_call_of(run, model.id)));
    let status = Signal::derive(move || call.with(|call| status_of(call.as_ref())));
    let words = Signal::derive(move || call.with(|call| words_shown_of(call.as_ref())));
    let answer_words = words_of(model.answer);
    let is_streaming = Signal::derive(move || status.get() == ColumnStatus::Streaming);
    let is_waiting = move || status.get() == ColumnStatus::Waiting;
    let verdict = Memo::new(move |_| verdict_of(vote.get(), model.id));
    let label = Signal::derive(move || label_of(model, index.get(), is_revealed.get()));
    let classes = move || {
        let is_picked = verdict.get() == Some(YOUR_PICK);
        let surface = column_surface_of(is_picked);
        cn(&[COLUMN, surface])
    };
    let verdicts = Signal::derive(move || {
        let shown = verdict.get();
        Vec::from_iter(shown)
    });
    let verdict_list = use_presence_list(
        verdicts,
        |verdict: &&'static str| *verdict,
        PresenceMode::Sync,
    );
    view! {
        <section aria-label=move || label.get() class=classes>
            <Show when=move || shows_header>
                <header class="flex min-h-6 items-center gap-2">
                    <ModelMark model=model index=index is_revealed=is_revealed />
                    <span class="min-w-0 flex-1 truncate text-[13px] font-medium">
                        <WordRoll text=label />
                    </span>
                    <StatusMark status=status />
                </header>
            </Show>
            <ColumnMeters model=model run=run call=call words=words />
            <p class="min-h-[6lh] text-[13px] leading-relaxed">
                <Show when=is_waiting>
                    <span class="text-muted-foreground">"Waiting for the first word"</span>
                </Show>
                <StreamedWords words=answer_words shown=words is_streaming=is_streaming keeps_place=false />
            </p>
            <For each=move || verdict_list.rows() key=|row| row.key let:row>
                <VerdictChip verdict=row.key presence=row.presence />
            </For>
        </section>
    }
    .into_any()
}

/// A row of the leaderboard.
#[component]
fn StandingRow(model: ArenaModel, standings: Signal<Standings>) -> impl IntoView {
    let standing = Memo::new(move |_| standings.with(|all| standing_of(all, model.id)));
    let wins = Signal::derive(move || f64::from(standing.get().wins));
    let ties = Signal::derive(move || f64::from(standing.get().ties));
    view! {
        <tr class="h-8">
            <th scope="row" class="text-start font-normal">
                <span class="flex items-center gap-2">
                    <LabTile lab=model.lab size=BrandTileSize::Sm />
                    <span class="truncate">{model.name}</span>
                </span>
            </th>
            <td class="text-end tabular-nums">
                <MotionNumber value=wins />
            </td>
            <td class="text-muted-foreground text-end tabular-nums">
                <MotionNumber value=ties />
            </td>
        </tr>
    }
}

/// The wins and ties of every model across the voted rounds. Its rows slide
/// to their new places as the order changes.
#[component]
fn Leaderboard(
    models: Signal<Vec<ArenaModel>>,
    standings: Signal<Standings>,
    rounds: Signal<usize>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let order = Memo::new(move |_| {
        let all = models.get();
        standings.with(|current| standing_order_of(&all, current))
    });
    let slide = use_layout_slide();
    let drawn = RwSignal::new(order.get_untracked());
    // Effects run after mount, and never on the server. The rows are
    // measured before the page shows the new order, then slide there.
    Effect::new(move |_| {
        let next = order.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(LAYOUT_TRANSITION, reduce);
        drawn.set(next);
    });
    let has_rounds = move || rounds.get() > 0;
    let rounds_line = Signal::derive(move || rounds_line_of(rounds.get()));
    let empty = || {
        view! { <p class="text-muted-foreground text-xs">"Vote on a round to start the board"</p> }
    };
    view! {
        <section aria-label="Leaderboard" class="flex flex-col gap-2">
            <header class="flex items-baseline justify-between gap-3">
                <h3 class="text-[13px] font-medium">"Leaderboard"</h3>
                <span class="text-muted-foreground text-xs">
                    <WordRoll text=rounds_line />
                </span>
            </header>
            <Show when=has_rounds fallback=empty>
                <table class="w-full text-xs">
                    <thead class="text-muted-foreground">
                        <tr>
                            <th scope="col" class="pb-1 text-start font-normal">"Model"</th>
                            <th scope="col" class="w-14 pb-1 text-end font-normal">"Wins"</th>
                            <th scope="col" class="w-14 pb-1 text-end font-normal">"Ties"</th>
                        </tr>
                    </thead>
                    <tbody node_ref=slide.node()>
                        <For each=move || drawn.get() key=|model| model.id let:model>
                            <StandingRow model=model standings=standings />
                        </For>
                    </tbody>
                </table>
            </Show>
        </section>
    }
    .into_any()
}

/// A tab of the narrow layout: the model's name and status.
#[component]
fn ArenaTab(
    model: ArenaModel,
    models: Signal<Vec<ArenaModel>>,
    run: Signal<RunSnapshot>,
    is_revealed: Signal<bool>,
) -> impl IntoView {
    let index = index_signal_of(models, model.id);
    let status = Signal::derive(move || {
        run.with(|run| {
            let call = call_of(run, model.id);
            status_of(call)
        })
    });
    let label = Signal::derive(move || label_of(model, index.get(), is_revealed.get()));
    view! {
        <TabsTab value=model.id class="min-w-0 flex-1 gap-1.5 px-2 text-xs">
            <span class="min-w-0 truncate">
                <WordRoll text=label />
            </span>
            <StatusMark status=status />
        </TabsTab>
    }
}

/// What the swiped answer's `node_ref` takes: its presence and its drag
/// both need the element.
#[derive(Clone)]
struct SwipeNode {
    presence: PresenceNode,
    drag: DragNode,
}

impl<E: ElementType> NodeRefContainer<E> for SwipeNode {
    fn load(self, element: &Element) {
        NodeRefContainer::<E>::load(self.presence, element);
        NodeRefContainer::<E>::load(self.drag, element);
    }
}

/// The answer a tab shows: it fades in as it mounts, and a swipe sideways
/// moves to the next or previous answer.
#[component]
fn SwipeBody(
    presence: PresenceRow,
    model: ArenaModel,
    models: Signal<Vec<ArenaModel>>,
    run: Signal<RunSnapshot>,
    is_revealed: Signal<bool>,
    vote: Signal<Option<ArenaVote>>,
    on_step: Callback<isize>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let presence = use_row_presence(presence, PANEL_PRESENCE);
    let direction = Signal::derive(move || drag_of(should_reduce_motion.get()));
    let on_end = Callback::new(move |info: PanInfo| {
        let step = swipe_step_of(&info);
        if step == 0 {
            return;
        }
        on_step.run(step);
    });
    let drag = use_drag(DragOptions {
        limits: swipe_limits(),
        elastic: DragElastic::Uniform(0.18),
        on_end: Some(on_end),
        ..DragOptions::new(direction)
    });
    let index = index_signal_of(models, model.id);
    let style = move || {
        let look = presence.style();
        panel_style_of(&look)
    };
    let swipe_node = SwipeNode {
        presence: presence.node(),
        drag: drag.node(),
    };
    view! {
        <div node_ref=swipe_node style=style>
            <ArenaColumn
                model=model
                index=index
                run=run
                is_revealed=is_revealed
                vote=vote
                shows_header=false
            />
        </div>
    }
}

/// The panel of one tab, whose answer enters as it mounts.
#[component]
fn SwipePanel(
    model: ArenaModel,
    models: Signal<Vec<ArenaModel>>,
    run: Signal<RunSnapshot>,
    is_revealed: Signal<bool>,
    vote: Signal<Option<ArenaVote>>,
    on_step: Callback<isize>,
) -> impl IntoView {
    let keys = vec![model.id];
    let list = use_entering_presence_list(keys, |key: &&'static str| *key, PresenceMode::Sync);
    view! {
        <For each=move || list.rows() key=|row| row.key let:row>
            <SwipeBody
                presence=row.presence
                model=model
                models=models
                run=run
                is_revealed=is_revealed
                vote=vote
                on_step=on_step
            />
        </For>
    }
}

/// The narrow layout: one answer at a time, behind tabs.
#[component]
fn ArenaTabs(
    models: Signal<Vec<ArenaModel>>,
    run: Signal<RunSnapshot>,
    is_revealed: Signal<bool>,
    vote: Signal<Option<ArenaVote>>,
    active_id: Signal<&'static str>,
    on_active_change: Callback<&'static str>,
) -> impl IntoView {
    let on_step = Callback::new(move |step: isize| {
        let current = active_id.get_untracked();
        let next = models.with_untracked(|all| stepped_id_of(all, current, step));
        if let Some(next) = next {
            on_active_change.run(next);
        }
    });
    let change_tab = Callback::new(move |value: String| {
        let found = models.with_untracked(|all| model_by_id(all, &value));
        if let Some(model) = found {
            on_active_change.run(model.id);
        }
    });
    let value = Signal::derive(move || {
        let current = active_id.get();
        current.to_string()
    });
    view! {
        <Tabs value=value on_value_change=change_tab class="gap-2">
            <TabsList variant=TabsListVariant::Segmented class="w-full">
                <For each=move || models.get() key=|model| model.id let:model>
                    <ArenaTab model=model models=models run=run is_revealed=is_revealed />
                </For>
            </TabsList>
            <For each=move || models.get() key=|model| model.id let:model>
                <TabsPanel value=model.id>
                    <SwipePanel
                        model=model
                        models=models
                        run=run
                        is_revealed=is_revealed
                        vote=vote
                        on_step=on_step
                    />
                </TabsPanel>
            </For>
            <p class="text-muted-foreground text-center text-[11px]">
                "Swipe or use the arrow keys to switch answers"
            </p>
        </Tabs>
    }
    .into_any()
}

/// A vote button, whose label follows the reveal.
#[component]
fn VoteButton(
    option_key: &'static str,
    vote: ArenaVote,
    options: Signal<Vec<VoteOption>>,
    on_vote: Callback<ArenaVote>,
) -> impl IntoView {
    let label = move || options.with(|all| option_label_of(all, option_key));
    view! {
        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=move |_| on_vote.run(vote)>
            {label}
        </Button>
    }
}

/// The panel under the answers: the vote once every answer is in, then its
/// result.
#[component]
fn StagePanel(
    stage: Stage,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    options: Signal<Vec<VoteOption>>,
    result_line: Signal<String>,
    on_vote: Callback<ArenaVote>,
    on_next: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let style = move || presence.style();
    if stage == Stage::Vote {
        return view! {
            <div class="flex flex-col gap-2" style=style node_ref=presence.node()>
                <p class="text-[13px] font-medium">"Which answer is better?"</p>
                <div class="flex flex-wrap gap-1.5">
                    <For each=move || options.get() key=|option| option.key let:option>
                        <VoteButton option_key=option.key vote=option.vote options=options on_vote=on_vote />
                    </For>
                </div>
            </div>
        }
        .into_any();
    }
    view! {
        <div class="flex flex-wrap items-center justify-between gap-2" style=style node_ref=presence.node()>
            <p class="text-[13px]">{move || result_line.get()}</p>
            <Button size=ButtonSize::Sm on_click=move |_| on_next.run(())>
                <RotateCcwIcon />
                "Next round"
            </Button>
        </div>
    }
    .into_any()
}

/// A blind arena: two or three models answer the same prompt side by side,
/// each streaming at its own pace, and a vote reveals them and feeds a
/// leaderboard.
#[component]
pub fn Answer05() -> impl IntoView {
    let count = RwSignal::new(ContenderCount::Two);
    let round = RwSignal::new(1_u32);
    let is_blind = RwSignal::new(true);
    let vote = RwSignal::new(None::<ArenaVote>);
    let standings = RwSignal::new(empty_standings(ContenderCount::Two));
    let voted_rounds = RwSignal::new(0_usize);
    let active_tab_id = RwSignal::new(None::<&'static str>);
    let root_ref = NodeRef::<Div>::new();
    let is_in_view = use_in_view(root_ref, IN_VIEW_SHARE);
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_presence = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let frame = use_measured_size();
    let is_pair = Signal::derive(move || count.get() == ContenderCount::Two);
    let pair_active = Signal::derive(move || {
        let in_view = is_in_view.get();
        let pair = is_pair.get();
        in_view && pair
    });
    let trio_active = Signal::derive(move || {
        let in_view = is_in_view.get();
        let pair = is_pair.get();
        in_view && !pair
    });
    // Each count plays its own script; the other one holds still.
    let pair_run = use_run_script(
        round_script_of(ContenderCount::Two),
        RunScriptOptions {
            initial: round_run(),
            is_active: pair_active,
            loop_after: None,
        },
    );
    let trio_run = use_run_script(
        round_script_of(ContenderCount::Three),
        RunScriptOptions {
            initial: round_run(),
            is_active: trio_active,
            loop_after: None,
        },
    );
    let pair_snapshot = pair_run.snapshot;
    let trio_snapshot = trio_run.snapshot;
    let restart_pair = pair_run.restart;
    let restart_trio = trio_run.restart;
    let snapshot: Signal<RunSnapshot> = Memo::new(move |_| {
        if is_pair.get() {
            return pair_snapshot.get();
        }
        trio_snapshot.get()
    })
    .into();
    let restart = move |next: ContenderCount| {
        if next == ContenderCount::Two {
            restart_pair.run(());
            return;
        }
        restart_trio.run(());
    };
    let ordered = Memo::new(move |_| order_of(count.get(), round.get()));
    let models: Signal<Vec<ArenaModel>> = ordered.into();
    let contending = Memo::new(move |_| {
        let current = count.get();
        current.contenders()
    });
    let contenders: Signal<Vec<ArenaModel>> = contending.into();
    let is_tabs = move || {
        let width = container_width_of(frame.size(), FALLBACK_WIDTH);
        let current = count.get();
        width < current.columns_min_width()
    };
    let is_done = Signal::derive(move || {
        let all = models.get();
        snapshot.with(|run| is_round_done(run, &all))
    });
    let has_voted = Signal::derive(move || vote.with(Option::is_some));
    let is_revealed = Signal::derive(move || {
        let blind = is_blind.get();
        let voted = has_voted.get();
        !blind || voted
    });
    let can_vote = Signal::derive(move || {
        let done = is_done.get();
        let voted = has_voted.get();
        done && !voted
    });
    let options: Signal<Vec<VoteOption>> = Memo::new(move |last: Option<&Vec<VoteOption>>| {
        let is_open = can_vote.get();
        let all = models.get();
        let revealed = is_revealed.get();
        let fresh = is_open.then(|| vote_options_of(&all, revealed));
        held_of(fresh, last)
    })
    .into();
    let result_line: Signal<String> = Memo::new(move |last: Option<&String>| {
        let current = vote.get();
        let all = contenders.get();
        let fresh = current.map(|current| result_line_of(current, &all));
        held_of(fresh, last)
    })
    .into();
    let tab_id = Signal::derive(move || {
        let chosen = active_tab_id.get();
        models.with(|all| tab_id_of(chosen, all))
    });
    let announcement = Signal::derive(move || {
        let current = vote.get();
        let all = contenders.get();
        let done = is_done.get();
        snapshot.with(|run| announcement_of(run, done, current, &all))
    });
    let stages = Signal::derive(move || stages_of(can_vote.get(), vote.get()));
    let stage_list = use_presence_list(stages, |stage: &Stage| *stage, PresenceMode::Wait);
    let run_again = move || {
        round.update(|current| *current += 1);
        vote.set(None);
        active_tab_id.set(None);
        restart(count.get_untracked());
    };
    let on_vote = Callback::new(move |next: ArenaVote| {
        if !can_vote.get_untracked() {
            return;
        }
        vote.set(Some(next));
        let all = contenders.get_untracked();
        standings.update(|current| *current = with_vote(current, next, &all));
        voted_rounds.update(|current| *current += 1);
    });
    let on_next = Callback::new(move |()| run_again());
    let change_count = Callback::new(move |value: String| {
        let next = count_from(&value);
        count.set(next);
        round.set(1);
        vote.set(None);
        standings.set(empty_standings(next));
        voted_rounds.set(0);
        active_tab_id.set(None);
        restart(next);
    });
    let change_tab = Callback::new(move |id: &'static str| active_tab_id.set(Some(id)));
    let blind_checked = Signal::derive(move || is_blind.get());
    let change_blind = Callback::new(move |checked: bool| is_blind.set(checked));
    let count_value = Signal::derive(move || {
        let current = count.get();
        let value = current.value();
        value.to_string()
    });
    let vote_shown: Signal<Option<ArenaVote>> = vote.into();
    let standings_shown: Signal<Standings> = standings.into();
    let rounds_shown: Signal<usize> = voted_rounds.into();
    use_kept_height(root_ref);
    let grid_class = move || {
        let current = count.get();
        let columns_class = current.columns_class();
        cn(&["grid gap-3", columns_class])
    };
    let columns = move || {
        view! {
            <div class=grid_class>
                <For each=move || models.get() key=|model| model.id let:model>
                    <ArenaColumn
                        model=model
                        index=index_signal_of(models, model.id)
                        run=snapshot
                        is_revealed=is_revealed
                        vote=vote_shown
                    />
                </For>
            </div>
        }
        .into_any()
    };
    view! {
        <div node_ref=root_ref class=ROOT>
            <div class=PROMPT_BAR>
                <p class="min-w-0 flex-1 basis-56 text-[13px] leading-snug">{PROMPT}</p>
                <label class="text-muted-foreground flex cursor-pointer items-center gap-2 text-xs">
                    "Blind"
                    <Switch checked=blind_checked on_checked_change=change_blind />
                </label>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on_click=move |_| run_again()>
                    <RotateCcwIcon />
                    "Run again"
                </Button>
            </div>
            <div node_ref=frame.node()>
                <ClockGate is_active=is_in_view>
                    <Show when=is_tabs fallback=columns>
                        <ArenaTabs
                            models=models
                            run=snapshot
                            is_revealed=is_revealed
                            vote=vote_shown
                            active_id=tab_id
                            on_active_change=change_tab
                        />
                    </Show>
                </ClockGate>
            </div>
            <AnimatedSize>
                <For each=move || stage_list.rows() key=|row| row.key let:row>
                    <StagePanel
                        stage=row.key
                        presence=row.presence
                        motion=row_presence
                        options=options
                        result_line=result_line
                        on_vote=on_vote
                        on_next=on_next
                    />
                </For>
            </AnimatedSize>
            <div class="bg-foreground/[0.025] dark:bg-foreground/[0.04] rounded-xl p-3">
                <Leaderboard models=contenders standings=standings_shown rounds=rounds_shown />
            </div>
            <div class="flex flex-wrap items-center justify-between gap-3">
                <p class="text-muted-foreground text-[11px]">
                    "Illustrative: speeds, tokens and prices are made up for this demo"
                </p>
                <Segments
                    value=count_value
                    segments=count_segments()
                    on_value_change=change_count
                    label="Models in the arena"
                    class="w-44"
                />
            </div>
            <LiveRegion message=announcement />
        </div>
    }
}
