use std::sync::LazyLock;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, LoaderIcon, RotateCcwIcon};
use ndekoui_dioxus::json::JsonValue;
use ndekoui_dioxus::motion::{
    BoxSides, CubicBezier, DragDirection, DragElastic, DragLimits, DragOptions, PanInfo,
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_drag,
    use_entering_presence_list, use_layout_slide, use_measured_size, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

/// A tab of the narrow layout: its model, its label and its status.
#[derive(Clone, Debug, PartialEq)]
struct TabEntry {
    model: ArenaModel,
    label: String,
    status: ColumnStatus,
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

fn first_token_of(run: &RunSnapshot, call: Option<&ToolCall>) -> Option<String> {
    let call = call?;
    let text = first_token_text_of(run, call);
    Some(text)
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

/// The order of the leaderboard's rows, which its slide follows.
fn layout_of(order: &[ArenaModel]) -> String {
    let mut ids = Vec::new();
    for model in order {
        ids.push(model.id);
    }
    ids.join(",")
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

fn tab_entries_of(models: &[ArenaModel], run: &RunSnapshot, is_revealed: bool) -> Vec<TabEntry> {
    let mut entries = Vec::new();
    for (index, model) in models.iter().enumerate() {
        let call = call_of(run, model.id);
        entries.push(TabEntry {
            model: *model,
            label: label_of(*model, index, is_revealed),
            status: status_of(call),
        });
    }
    entries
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
fn held_value_of<T: Clone + 'static>(fresh: Option<T>, mut kept: CopyValue<T>) -> T {
    if let Some(value) = fresh {
        kept.set(value.clone());
        return value;
    }
    kept.cloned()
}

fn tab_id_of(active_id: Option<&'static str>, models: &[ArenaModel]) -> &'static str {
    if let Some(id) = active_id {
        return id;
    }
    let first = models.first();
    first.map_or("", |model| model.id)
}

fn chosen_run_of(is_pair: bool, pair: RunSnapshot, trio: RunSnapshot) -> RunSnapshot {
    if is_pair {
        return pair;
    }
    trio
}

/// Starts the round of `count` again; the other count's script holds.
fn restart_round(count: ContenderCount, restart_pair: Callback<()>, restart_trio: Callback<()>) {
    if count == ContenderCount::Two {
        restart_pair.call(());
        return;
    }
    restart_trio.call(());
}

fn kept_selector_of(mark: &str) -> String {
    format!("[data-ndekoui-kept-height=\"{mark}\"]")
}

fn status_glyph_of(status: ColumnStatus) -> Element {
    match status {
        ColumnStatus::Streaming => rsx! {
            LoaderIcon { class: "text-muted-foreground size-3.5 animate-spin" }
        },
        ColumnStatus::Done => rsx! {
            CheckIcon { class: "text-success-foreground size-3.5" }
        },
        ColumnStatus::Waiting => rsx! {
            span { class: "bg-muted-foreground/50 size-1.5 rounded-full" }
        },
    }
}

fn mark_of(model: ArenaModel, index: usize, is_revealed: bool) -> Element {
    if is_revealed {
        return rsx! {
            LabTile { lab: model.lab }
        };
    }
    let initial = letter_of(index);
    rsx! {
        LetterTile { initial }
    }
}

/// Follows whether the piece is on screen. It mounts once the piece carries
/// its mark, so the watch finds it.
#[component]
fn InViewProbe(selector: String, is_in_view: Signal<bool>) -> Element {
    let seen = use_in_view(selector, IN_VIEW_SHARE);
    let mut shared = is_in_view;
    use_effect(move || {
        let shown = seen();
        shared.set(shown);
    });
    rsx! {}
}

/// The column's status as a glyph, with its word for screen readers.
#[component]
fn StatusMark(status: ColumnStatus) -> Element {
    let word = status.word();
    rsx! {
        span { class: "inline-flex shrink-0",
            Swap { swap_key: status.key(), class: "size-3.5 justify-center",
                {status_glyph_of(status)}
            }
            span { class: "sr-only", {word} }
        }
    }
}

/// The model's letter while the round is blind, its lab once revealed.
#[component]
fn ModelMark(model: ArenaModel, index: usize, is_revealed: bool) -> Element {
    let mark_key = is_revealed.to_string();
    rsx! {
        Swap { swap_key: mark_key, {mark_of(model, index, is_revealed)} }
    }
}

/// How long the model took to its first word, and what its answer counts
/// and costs so far.
#[component]
fn ColumnMeters(
    model: ArenaModel,
    run: RunSnapshot,
    #[props(!optional)] call: Option<ToolCall>,
    words: usize,
) -> Element {
    let tokens = tokens_of(words);
    let cost = cost_of(tokens, model.price_per_million);
    let has_first_token = call.is_some();
    let is_run_going = run.status == RunStatus::Running;
    let run_span = Timespan {
        started_at: run.started_at,
        ended_at: None,
    };
    let has_started = run.started_at.is_some();
    let shows_wait_clock = !has_first_token && has_started;
    let first_token = first_token_of(&run, call.as_ref());
    rsx! {
        dl { class: "text-muted-foreground grid grid-cols-3 gap-1 text-[11px]",
            div { class: "flex min-w-0 flex-col",
                dt { class: "truncate", "First token" }
                dd { class: "text-foreground tabular-nums",
                    if let Some(text) = first_token {
                        "{text}"
                    }
                    if shows_wait_clock {
                        LiveDuration {
                            item: run_span,
                            is_running: is_run_going,
                            class: "text-muted-foreground",
                        }
                    }
                    if !has_started {
                        "{NO_WAIT}"
                    }
                }
            }
            div { class: "flex min-w-0 flex-col",
                dt { class: "truncate", "Tokens" }
                dd { class: "text-foreground tabular-nums", "{tokens}" }
            }
            div { class: "flex min-w-0 flex-col",
                dt { class: "truncate", "Cost" }
                dd { class: "text-foreground tabular-nums", "{cost}" }
            }
        }
    }
}

/// The verdict a vote gives the column.
#[component]
fn VerdictChip(verdict: &'static str, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, VERDICT_PRESENCE);
    let color = verdict_color_of(verdict);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Chip { color, "{verdict}" }
        }
    }
}

/// One model's answer as it streams, with its meters and the verdict once
/// the round is voted.
#[component]
fn ArenaColumn(
    model: ArenaModel,
    index: usize,
    run: RunSnapshot,
    is_revealed: bool,
    #[props(!optional)] vote: Option<ArenaVote>,
    /// In tabs the tab names the model, so the column leaves its header out.
    #[props(default = true)]
    shows_header: bool,
) -> Element {
    let call = owned_call_of(&run, model.id);
    let status = status_of(call.as_ref());
    let words = words_shown_of(call.as_ref());
    let answer_words = words_of(model.answer);
    let is_streaming = status == ColumnStatus::Streaming;
    let is_waiting = status == ColumnStatus::Waiting;
    let verdict = verdict_of(vote, model.id);
    let is_picked = verdict == Some(YOUR_PICK);
    let label = label_of(model, index, is_revealed);
    let surface = column_surface_of(is_picked);
    let classes = cn(&[COLUMN, surface]);
    let verdicts = Vec::from_iter(verdict);
    let verdict_list = use_presence_list(
        &verdicts,
        |verdict: &&'static str| *verdict,
        PresenceMode::Sync,
    );
    let verdict_rows = verdict_list.rows();
    rsx! {
        section { aria_label: "{label}", class: classes,
            if shows_header {
                header { class: "flex min-h-6 items-center gap-2",
                    ModelMark { model, index, is_revealed }
                    span { class: "min-w-0 flex-1 truncate text-[13px] font-medium",
                        WordRoll { text: label.clone() }
                    }
                    StatusMark { status }
                }
            }
            ColumnMeters {
                model,
                run,
                call,
                words,
            }
            p { class: "min-h-[6lh] text-[13px] leading-relaxed",
                if is_waiting {
                    span { class: "text-muted-foreground", "Waiting for the first word" }
                }
                StreamedWords {
                    words: answer_words,
                    shown: words,
                    is_streaming,
                    keeps_place: false,
                }
            }
            for row in verdict_rows {
                VerdictChip {
                    key: "{row.key}",
                    verdict: row.key,
                    presence: row.presence,
                }
            }
        }
    }
}

/// A row of the leaderboard.
#[component]
fn StandingRow(model: ArenaModel, standing: Standing) -> Element {
    let wins = f64::from(standing.wins);
    let ties = f64::from(standing.ties);
    rsx! {
        tr { class: "h-8",
            th { scope: "row", class: "text-start font-normal",
                span { class: "flex items-center gap-2",
                    LabTile { lab: model.lab, size: BrandTileSize::Sm }
                    span { class: "truncate", "{model.name}" }
                }
            }
            td { class: "text-end tabular-nums",
                MotionNumber { value: wins }
            }
            td { class: "text-muted-foreground text-end tabular-nums",
                MotionNumber { value: ties }
            }
        }
    }
}

/// The wins and ties of every model across the voted rounds. Its rows slide
/// to their new places as the order changes.
#[component]
fn Leaderboard(models: Vec<ArenaModel>, standings: Standings, rounds: usize) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let slide = use_layout_slide();
    let order = standing_order_of(&models, &standings);
    let layout = layout_of(&order);
    // While rendering, before the page shows the new order.
    slide.follow(&layout, &LAYOUT_TRANSITION, should_reduce_motion());
    let has_rounds = rounds > 0;
    let rounds_line = rounds_line_of(rounds);
    rsx! {
        section { aria_label: "Leaderboard", class: "flex flex-col gap-2",
            header { class: "flex items-baseline justify-between gap-3",
                h3 { class: "text-[13px] font-medium", "Leaderboard" }
                span { class: "text-muted-foreground text-xs",
                    WordRoll { text: rounds_line }
                }
            }
            if !has_rounds {
                p { class: "text-muted-foreground text-xs", "Vote on a round to start the board" }
            }
            if has_rounds {
                table { class: "w-full text-xs",
                    thead { class: "text-muted-foreground",
                        tr {
                            th {
                                scope: "col",
                                class: "pb-1 text-start font-normal",
                                "Model"
                            }
                            th {
                                scope: "col",
                                class: "w-14 pb-1 text-end font-normal",
                                "Wins"
                            }
                            th {
                                scope: "col",
                                class: "w-14 pb-1 text-end font-normal",
                                "Ties"
                            }
                        }
                    }
                    tbody {
                        "data-ndekoui-slide": slide.mark(),
                        onmounted: move |event| slide.on_mounted(event),
                        for model in order {
                            StandingRow {
                                key: "{model.id}",
                                model,
                                standing: standing_of(&standings, model.id),
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The answer a tab shows: it fades in as it mounts, and a swipe sideways
/// moves to the next or previous answer.
#[component]
fn SwipeBody(
    presence: PresenceRow,
    model: ArenaModel,
    index: usize,
    run: RunSnapshot,
    is_revealed: bool,
    #[props(!optional)] vote: Option<ArenaVote>,
    on_step: Callback<isize>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let presence = use_row_presence(presence, PANEL_PRESENCE);
    let direction = drag_of(should_reduce_motion());
    let on_end = use_callback(move |info: PanInfo| {
        let step = swipe_step_of(&info);
        if step == 0 {
            return;
        }
        on_step.call(step);
    });
    let drag = use_drag(DragOptions {
        limits: swipe_limits(),
        elastic: DragElastic::Uniform(0.18),
        on_end: Some(on_end),
        ..DragOptions::new(direction)
    });
    let look = presence.style();
    let style = panel_style_of(&look);
    rsx! {
        div {
            style,
            "data-ndekoui-presence": presence.mark(),
            "data-ndekoui-drag": drag.mark(),
            onmounted: move |event: MountedEvent| {
                drag.on_mounted(event.clone());
                presence.on_mounted(event);
            },
            ArenaColumn {
                model,
                index,
                run,
                is_revealed,
                vote,
                shows_header: false,
            }
        }
    }
}

/// The panel of one tab, whose answer enters as it mounts.
#[component]
fn SwipePanel(
    model: ArenaModel,
    index: usize,
    run: RunSnapshot,
    is_revealed: bool,
    #[props(!optional)] vote: Option<ArenaVote>,
    on_step: Callback<isize>,
) -> Element {
    let keys = [model.id];
    let list = use_entering_presence_list(&keys, |key: &&'static str| *key, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        for row in rows {
            SwipeBody {
                key: "{row.key}",
                presence: row.presence,
                model,
                index,
                run: run.clone(),
                is_revealed,
                vote,
                on_step,
            }
        }
    }
}

/// The narrow layout: one answer at a time, behind tabs.
#[component]
fn ArenaTabs(
    models: Vec<ArenaModel>,
    run: RunSnapshot,
    is_revealed: bool,
    #[props(!optional)] vote: Option<ArenaVote>,
    active_id: &'static str,
    on_active_change: Callback<&'static str>,
) -> Element {
    let step_models = models.clone();
    let on_step = use_callback(move |step: isize| {
        let next = stepped_id_of(&step_models, active_id, step);
        if let Some(next) = next {
            on_active_change.call(next);
        }
    });
    let tab_models = models.clone();
    let change_tab = move |value: String| {
        let found = model_by_id(&tab_models, &value);
        if let Some(model) = found {
            on_active_change.call(model.id);
        }
    };
    let tabs = tab_entries_of(&models, &run, is_revealed);
    rsx! {
        Tabs { value: active_id, on_value_change: change_tab, class: "gap-2",
            TabsList { variant: TabsListVariant::Segmented, class: "w-full",
                for tab in tabs {
                    TabsTab {
                        key: "{tab.model.id}",
                        value: tab.model.id,
                        class: "min-w-0 flex-1 gap-1.5 px-2 text-xs",
                        span { class: "min-w-0 truncate",
                            WordRoll { text: tab.label }
                        }
                        StatusMark { status: tab.status }
                    }
                }
            }
            for (index, model) in models.into_iter().enumerate() {
                TabsPanel { key: "{model.id}", value: model.id,
                    SwipePanel {
                        model,
                        index,
                        run: run.clone(),
                        is_revealed,
                        vote,
                        on_step,
                    }
                }
            }
            p { class: "text-muted-foreground text-center text-[11px]",
                "Swipe or use the arrow keys to switch answers"
            }
        }
    }
}

/// The panel under the answers: the vote once every answer is in, then its
/// result.
#[component]
fn StagePanel(
    stage: Stage,
    presence: PresenceRow,
    motion: PresenceMotion,
    options: Vec<VoteOption>,
    result_line: String,
    on_vote: Callback<ArenaVote>,
    on_next: Callback<()>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let style = presence.style();
    if stage == Stage::Vote {
        return rsx! {
            div {
                class: "flex flex-col gap-2",
                style,
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                p { class: "text-[13px] font-medium", "Which answer is better?" }
                div { class: "flex flex-wrap gap-1.5",
                    for option in options {
                        Button {
                            key: "{option.key}",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_| on_vote.call(option.vote),
                            "{option.label}"
                        }
                    }
                }
            }
        };
    }
    rsx! {
        div {
            class: "flex flex-wrap items-center justify-between gap-2",
            style,
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            p { class: "text-[13px]", "{result_line}" }
            Button { size: ButtonSize::Sm, onclick: move |_| on_next.call(()),
                RotateCcwIcon {}
                "Next round"
            }
        }
    }
}

/// A blind arena: two or three models answer the same prompt side by side,
/// each streaming at its own pace, and a vote reveals them and feeds a
/// leaderboard.
#[component]
pub fn Answer05() -> Element {
    let mut count = use_signal(|| ContenderCount::Two);
    let mut round = use_signal(|| 1_u32);
    let mut is_blind = use_signal(|| true);
    let mut vote = use_signal(|| None::<ArenaVote>);
    let mut standings = use_signal(|| empty_standings(ContenderCount::Two));
    let mut voted_rounds = use_signal(|| 0_usize);
    let mut active_tab_id = use_signal(|| None::<&'static str>);
    let is_in_view = use_signal(|| false);
    let gate = use_hook(|| ReadSignal::new(is_in_view));
    let kept = use_kept_height();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_presence = row_presence_of(should_reduce_motion());
    let frame = use_measured_size();
    let current_count = count();
    let is_pair = current_count == ContenderCount::Two;
    let in_view = is_in_view();
    let pair_active = in_view && is_pair;
    let trio_active = in_view && !is_pair;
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
    let restart_pair = pair_run.restart;
    let restart_trio = trio_run.restart;
    let snapshot = chosen_run_of(is_pair, pair_run.snapshot, trio_run.snapshot);
    let models = order_of(current_count, round());
    let contenders = current_count.contenders();
    let width = container_width_of(frame.size(), FALLBACK_WIDTH);
    let is_tabs = width < current_count.columns_min_width();
    let is_done = is_round_done(&snapshot, &models);
    let current_vote = vote();
    let has_voted = current_vote.is_some();
    let blind = is_blind();
    let is_revealed = !blind || has_voted;
    let can_vote = is_done && !has_voted;
    let kept_options = use_hook(|| CopyValue::new(Vec::<VoteOption>::new()));
    let fresh_options = can_vote.then(|| vote_options_of(&models, is_revealed));
    let options = held_value_of(fresh_options, kept_options);
    let kept_line = use_hook(|| CopyValue::new(String::new()));
    let fresh_line = current_vote.map(|picked| result_line_of(picked, &contenders));
    let result_line = held_value_of(fresh_line, kept_line);
    let tab_id = tab_id_of(active_tab_id(), &models);
    let announcement = announcement_of(&snapshot, is_done, current_vote, &contenders);
    let stages = stages_of(can_vote, current_vote);
    let stage_list = use_presence_list(&stages, |stage: &Stage| *stage, PresenceMode::Wait);
    let stage_rows = stage_list.rows();
    let run_again = use_callback(move |()| {
        round += 1;
        vote.set(None);
        active_tab_id.set(None);
        let current = *count.peek();
        restart_round(current, restart_pair, restart_trio);
    });
    let vote_contenders = contenders.clone();
    let on_vote = use_callback(move |next: ArenaVote| {
        if !can_vote {
            return;
        }
        vote.set(Some(next));
        let updated = with_vote(&standings.peek(), next, &vote_contenders);
        standings.set(updated);
        voted_rounds += 1;
    });
    let change_count = move |value: String| {
        let next = count_from(&value);
        count.set(next);
        round.set(1);
        vote.set(None);
        standings.set(empty_standings(next));
        voted_rounds.set(0);
        active_tab_id.set(None);
        restart_round(next, restart_pair, restart_trio);
    };
    let change_tab = use_callback(move |id: &'static str| active_tab_id.set(Some(id)));
    let columns_class = current_count.columns_class();
    let grid_class = cn(&["grid gap-3", columns_class]);
    let root_mark = kept.mark();
    let probe_mark = root_mark.clone();
    rsx! {
        div {
            class: ROOT,
            "data-ndekoui-kept-height": root_mark,
            onmounted: move |event| kept.on_mounted(event),
            div { class: PROMPT_BAR,
                p { class: "min-w-0 flex-1 basis-56 text-[13px] leading-snug", "{PROMPT}" }
                label { class: "text-muted-foreground flex cursor-pointer items-center gap-2 text-xs",
                    "Blind"
                    Switch {
                        checked: blind,
                        on_checked_change: move |checked: bool| is_blind.set(checked),
                    }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| run_again.call(()),
                    RotateCcwIcon {}
                    "Run again"
                }
            }
            div { onresize: move |event| frame.measure(event),
                ClockGate { is_active: gate,
                    if is_tabs {
                        ArenaTabs {
                            models: models.clone(),
                            run: snapshot.clone(),
                            is_revealed,
                            vote: current_vote,
                            active_id: tab_id,
                            on_active_change: change_tab,
                        }
                    } else {
                        div { class: grid_class,
                            for (index, model) in models.into_iter().enumerate() {
                                ArenaColumn {
                                    key: "{model.id}",
                                    model,
                                    index,
                                    run: snapshot.clone(),
                                    is_revealed,
                                    vote: current_vote,
                                }
                            }
                        }
                    }
                }
            }
            AnimatedSize {
                for row in stage_rows {
                    StagePanel {
                        key: "{row.key:?}",
                        stage: row.key,
                        presence: row.presence,
                        motion: row_presence,
                        options: options.clone(),
                        result_line: result_line.clone(),
                        on_vote,
                        on_next: run_again,
                    }
                }
            }
            div { class: "bg-foreground/[0.025] dark:bg-foreground/[0.04] rounded-xl p-3",
                Leaderboard {
                    models: contenders,
                    standings: standings(),
                    rounds: voted_rounds(),
                }
            }
            div { class: "flex flex-wrap items-center justify-between gap-3",
                p { class: "text-muted-foreground text-[11px]",
                    "Illustrative: speeds, tokens and prices are made up for this demo"
                }
                Segments {
                    value: current_count.value(),
                    segments: count_segments(),
                    on_value_change: change_count,
                    label: "Models in the arena",
                    class: "w-44",
                }
            }
            LiveRegion { message: announcement }
            if let Some(mark) = probe_mark {
                InViewProbe { selector: kept_selector_of(&mark), is_in_view }
            }
        }
    }
}
