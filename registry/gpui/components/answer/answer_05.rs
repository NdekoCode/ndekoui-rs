use std::sync::LazyLock;

use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, LoaderIcon, RotateCcwIcon};
use ndekoui_gpui::json::JsonValue;
use ndekoui_gpui::motion::{
    BoxSides, CubicBezier, DragDirection, DragElastic, DragLimits, DragOptions, InViewOptions,
    PanInfo, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_drag,
    use_entering_presence_list, use_in_view_within, use_layout_slide, use_measured_size,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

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

use super::parts::lab_tile::LabTile;
use super::parts::labs::LabId;
use super::parts::use_container_width::container_width_of;

fn root_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .max_w(rems(52.0))
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn prompt_bar_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_3()
        .gap_y_2()
        .rounded(theme().radius_xl)
        .py_2()
        .pl_3p5()
        .pr_2()
        .dark(|look| look.bg(theme().foreground.opacity(0.06)))
}

fn column_look() -> Look {
    Look::new()
        .ring_width(theme().hairline)
        .flex()
        .min_w_0()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_3()
        .transition(Moves::COLORS | Moves::SHADOW, 200, Curve::Default)
}

const PROMPT: &str = "Write a two-sentence note telling customers about the new pallet fee.";

const LETTERS: [&str; 3] = ["A", "B", "C"];

const TOKENS_PER_WORD: f64 = 1.33;

const SWIPE_DISTANCE: f64 = 56.0;

const SWIPE_SPEED: f64 = 400.0;

const IN_VIEW_SHARE: f64 = 0.3;

const FALLBACK_WIDTH: f64 = 720.0;

const YOUR_PICK: &str = "Your pick";

const NO_WAIT: &str = "0.0s";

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

#[derive(Clone, Copy, Debug, PartialEq)]
struct ArenaModel {
    id: &'static str,
    name: &'static str,
    lab: LabId,
    first_token_ms: u64,
    word_ms: u64,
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

    fn columns_look(self) -> Look {
        match self {
            Self::Two => Look::new().grid_cols(2),
            Self::Three => Look::new().grid_cols(3),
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

fn verdict_color_of(verdict: &str) -> Hsla {
    if verdict == YOUR_PICK {
        return theme().primary;
    }
    theme().muted_foreground
}

fn column_surface_of(is_picked: bool) -> Look {
    if is_picked {
        return Look::new()
            .bg(theme().primary.opacity(0.05))
            .ring_color(theme().primary.opacity(0.3));
    }
    Look::new()
        .bg(theme().foreground.opacity(0.025))
        .ring_color(transparent_black())
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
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

fn panel_style_of(look: Look) -> Look {
    cn([Look::new(), look])
}

#[derive(Clone)]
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

fn held_value_of<T: Clone + 'static>(fresh: Option<T>, kept: CopyValue<T>) -> T {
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

fn restart_round(count: ContenderCount, restart_pair: Callback<()>, restart_trio: Callback<()>) {
    if count == ContenderCount::Two {
        restart_pair.call(());
        return;
    }
    restart_trio.call(());
}

fn status_glyph_of(status: ColumnStatus) -> AnyElement {
    match status {
        ColumnStatus::Streaming => LoaderIcon::new()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .size_3p5()
                    .animate(Animation::Spin),
            )
            .into_any_element(),
        ColumnStatus::Done => CheckIcon::new()
            .look(
                Look::new()
                    .text_color(theme().success_foreground)
                    .size_3p5(),
            )
            .into_any_element(),
        ColumnStatus::Waiting => div()
            .look(
                Look::new()
                    .bg(theme().muted_foreground.opacity(0.5))
                    .size_1p5()
                    .rounded_full(),
            )
            .into_any_element(),
    }
}

fn mark_of(model: ArenaModel, index: usize, is_revealed: bool) -> AnyElement {
    if is_revealed {
        return LabTile::new(model.lab).into_any_element();
    }
    let initial = letter_of(index);
    LetterTile::new().initial(initial).into_any_element()
}

struct StatusMark {
    key: Key,
    status: ColumnStatus,
}

component!(StatusMark);

impl StatusMark {
    #[track_caller]
    pub fn new(status: ColumnStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StatusMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        let word = status.word();
        div()
            .look(Look::new().flex().flex_shrink_0())
            .child(
                Swap::new()
                    .look(Look::new().size_3p5().justify_center())
                    .swap_key(status.key())
                    .content(move || status_glyph_of(status)),
            )
            .child(div().look(Look::new().sr_only()).child(word))
    }
}

struct ModelMark {
    key: Key,
    model: ArenaModel,
    index: usize,
    is_revealed: bool,
}

component!(ModelMark);

impl ModelMark {
    #[track_caller]
    pub fn new(model: ArenaModel) -> Self {
        Self {
            key: Key::here(),
            model,
            index: 0,
            is_revealed: false,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn is_revealed(mut self, is_revealed: bool) -> Self {
        self.is_revealed = is_revealed;
        self
    }
}

impl RenderOnce for ModelMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            model,
            index,
            is_revealed,
            ..
        } = self;

        let mark_key = is_revealed.to_string();
        Swap::new()
            .swap_key(mark_key)
            .content(move || mark_of(model, index, is_revealed))
    }
}

struct ColumnMeters {
    key: Key,
    model: ArenaModel,
    run: RunSnapshot,
    call: Option<ToolCall>,
    words: usize,
}

component!(ColumnMeters);

impl ColumnMeters {
    #[track_caller]
    pub fn new(model: ArenaModel, run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            model,
            run,
            call: None,
            words: 0,
        }
    }

    pub fn call(mut self, call: Option<ToolCall>) -> Self {
        self.call = call;
        self
    }

    pub fn words(mut self, words: usize) -> Self {
        self.words = words;
        self
    }
}

impl RenderOnce for ColumnMeters {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            model,
            run,
            call,
            words,
            ..
        } = self;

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
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .grid()
                    .grid_cols(3)
                    .gap_1()
                    .text_size(px(11.0)),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col())
                    .child(div().look(Look::new().truncate()).child("First token"))
                    .child(
                        div()
                            .look(Look::new().text_color(theme().foreground).tabular())
                            .when_some(first_token, |parent, text| parent.child(text))
                            .when(shows_wait_clock, |parent| {
                                parent.child(
                                    LiveDuration::new()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .item(run_span)
                                        .is_running(is_run_going),
                                )
                            })
                            .when(!has_started, |parent| parent.child(NO_WAIT)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col())
                    .child(div().look(Look::new().truncate()).child("Tokens"))
                    .child(
                        div()
                            .look(Look::new().text_color(theme().foreground).tabular())
                            .child(tokens.to_string()),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col())
                    .child(div().look(Look::new().truncate()).child("Cost"))
                    .child(
                        div()
                            .look(Look::new().text_color(theme().foreground).tabular())
                            .child(cost),
                    ),
            )
    }
}

struct VerdictChip {
    key: Key,
    verdict: &'static str,
    presence: PresenceRow,
}

component!(VerdictChip);

impl VerdictChip {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            verdict: "",
            presence,
        }
    }

    pub fn verdict(mut self, verdict: &'static str) -> Self {
        self.verdict = verdict;
        self
    }
}

impl RenderOnce for VerdictChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            verdict, presence, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, VERDICT_PRESENCE);
        let color = verdict_color_of(verdict);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(Chip::new().color(color).child(verdict))
            .carried(presence)
    }
}

struct ArenaColumn {
    key: Key,
    model: ArenaModel,
    index: usize,
    run: RunSnapshot,
    is_revealed: bool,
    vote: Option<ArenaVote>,
    shows_header: bool,
}

component!(ArenaColumn);

impl ArenaColumn {
    #[track_caller]
    pub fn new(model: ArenaModel, run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            model,
            index: 0,
            run,
            is_revealed: false,
            vote: None,
            shows_header: true,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn is_revealed(mut self, is_revealed: bool) -> Self {
        self.is_revealed = is_revealed;
        self
    }

    pub fn vote(mut self, vote: Option<ArenaVote>) -> Self {
        self.vote = vote;
        self
    }

    pub fn shows_header(mut self, shows_header: bool) -> Self {
        self.shows_header = shows_header;
        self
    }
}

impl RenderOnce for ArenaColumn {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            model,
            index,
            run,
            is_revealed,
            vote,
            shows_header,
            ..
        } = self;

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
        let looks = cn([column_look(), surface]);
        let verdicts = Vec::from_iter(verdict);
        let verdict_list = use_presence_list(
            window,
            cx,
            &verdicts,
            |verdict: &&'static str| *verdict,
            PresenceMode::Sync,
        );
        let verdict_rows = verdict_list.rows();
        div()
            .look(looks)
            .role(Role::Region)
            .aria_label(label.clone())
            .when(shows_header, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().min_h_6().items_center().gap_2())
                        .child(ModelMark::new(model).index(index).is_revealed(is_revealed))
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
                                .child(WordRoll::new().text(label.clone())),
                        )
                        .child(StatusMark::new(status)),
                )
            })
            .child(ColumnMeters::new(model, run).call(call).words(words))
            .child(
                div()
                    .look(
                        Look::new()
                            .using(|look, vars| look.min_h(vars.lh(6.0)))
                            .text_size(px(13.0))
                            .line_height(relative(1.625)),
                    )
                    .when(is_waiting, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .child("Waiting for the first word"),
                        )
                    })
                    .child(
                        StreamedWords::new()
                            .words(answer_words)
                            .shown(words)
                            .is_streaming(is_streaming)
                            .keeps_place(false),
                    ),
            )
            .children(
                verdict_rows
                    .into_iter()
                    .map(|row| VerdictChip::new(row.presence).key(row.key).verdict(row.key)),
            )
    }
}

struct StandingRow {
    key: Key,
    model: ArenaModel,
    standing: Standing,
}

component!(StandingRow);

impl StandingRow {
    #[track_caller]
    pub fn new(model: ArenaModel, standing: Standing) -> Self {
        Self {
            key: Key::here(),
            model,
            standing,
        }
    }
}

impl RenderOnce for StandingRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            model, standing, ..
        } = self;

        let wins = f64::from(standing.wins);
        let ties = f64::from(standing.ties);
        html::table_row()
            .look(Look::new().h_8())
            .child(
                html::table_cell()
                    .look(Look::new().text_left().font_weight(FontWeight::NORMAL))
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(LabTile::new(model.lab).size(BrandTileSize::Sm))
                            .child(div().look(Look::new().truncate()).child(model.name)),
                    ),
            )
            .child(
                html::table_cell()
                    .look(Look::new().text_right().tabular())
                    .child(MotionNumber::new().value(wins)),
            )
            .child(
                html::table_cell()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_right()
                            .tabular(),
                    )
                    .child(MotionNumber::new().value(ties)),
            )
    }
}

struct Leaderboard {
    key: Key,
    models: Vec<ArenaModel>,
    standings: Standings,
    rounds: usize,
}

component!(Leaderboard);

impl Leaderboard {
    #[track_caller]
    pub fn new(models: Vec<ArenaModel>, standings: Standings) -> Self {
        Self {
            key: Key::here(),
            models,
            standings,
            rounds: 0,
        }
    }

    pub fn rounds(mut self, rounds: usize) -> Self {
        self.rounds = rounds;
        self
    }
}

impl RenderOnce for Leaderboard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            models,
            standings,
            rounds,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let slide = use_layout_slide(window, cx);
        let order = standing_order_of(&models, &standings);
        let layout = layout_of(&order);
        slide.follow(&layout, &LAYOUT_TRANSITION, should_reduce_motion());
        let has_rounds = rounds > 0;
        let rounds_line = rounds_line_of(rounds);
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .role(Role::Region)
            .aria_label("Leaderboard")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Leaderboard"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(WordRoll::new().text(rounds_line)),
                    ),
            )
            .when(!has_rounds, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child("Vote on a round to start the board"),
                )
            })
            .when(has_rounds, |parent| {
                parent.child(
                    html::table()
                        .look(Look::new().w_full().text_xs().line_height(rems(1.0)))
                        .child(
                            html::table_part()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .child(
                                    html::table_row()
                                        .child(
                                            html::table_cell()
                                                .look(
                                                    Look::new()
                                                        .pb_1()
                                                        .text_left()
                                                        .font_weight(FontWeight::NORMAL),
                                                )
                                                .child("Model"),
                                        )
                                        .child(
                                            html::table_cell()
                                                .look(
                                                    Look::new()
                                                        .w(rems(3.5))
                                                        .pb_1()
                                                        .text_right()
                                                        .font_weight(FontWeight::NORMAL),
                                                )
                                                .child("Wins"),
                                        )
                                        .child(
                                            html::table_cell()
                                                .look(
                                                    Look::new()
                                                        .w(rems(3.5))
                                                        .pb_1()
                                                        .text_right()
                                                        .font_weight(FontWeight::NORMAL),
                                                )
                                                .child("Ties"),
                                        ),
                                ),
                        )
                        .child(html::table_part().children(order.into_iter().map(|model| {
                            StandingRow::new(model, standing_of(&standings, model.id)).key(model.id)
                        }))),
                )
            })
    }
}

struct SwipeBody {
    key: Key,
    presence: PresenceRow,
    model: ArenaModel,
    index: usize,
    run: RunSnapshot,
    is_revealed: bool,
    vote: Option<ArenaVote>,
    on_step: Callback<isize>,
}

component!(SwipeBody);

impl SwipeBody {
    #[track_caller]
    pub fn new(presence: PresenceRow, model: ArenaModel, run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            presence,
            model,
            index: 0,
            run,
            is_revealed: false,
            vote: None,
            on_step: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn is_revealed(mut self, is_revealed: bool) -> Self {
        self.is_revealed = is_revealed;
        self
    }

    pub fn vote(mut self, vote: Option<ArenaVote>) -> Self {
        self.vote = vote;
        self
    }

    pub fn on_step(mut self, on_step: impl Fn(isize) + 'static) -> Self {
        self.on_step = Callback::new(on_step);
        self
    }
}

impl RenderOnce for SwipeBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            model,
            index,
            run,
            is_revealed,
            vote,
            on_step,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let presence = use_row_presence(window, cx, presence, PANEL_PRESENCE);
        let direction = drag_of(should_reduce_motion());
        let on_end = use_callback(window, cx, move |info: PanInfo| {
            let step = swipe_step_of(&info);
            if step == 0 {
                return;
            }
            on_step.call(step);
        });
        let drag = use_drag(
            window,
            cx,
            DragOptions {
                limits: swipe_limits(),
                elastic: DragElastic::Uniform(0.18),
                on_end: Some(on_end),
                ..DragOptions::new(direction)
            },
        );
        let look = presence.look();
        let style = panel_style_of(look);
        div()
            .look(style)
            .child(
                ArenaColumn::new(model, run)
                    .index(index)
                    .is_revealed(is_revealed)
                    .vote(vote)
                    .shows_header(false),
            )
            .carried(presence)
            .carried(drag)
    }
}

struct SwipePanel {
    key: Key,
    model: ArenaModel,
    index: usize,
    run: RunSnapshot,
    is_revealed: bool,
    vote: Option<ArenaVote>,
    on_step: Callback<isize>,
}

roots!(SwipePanel);

impl SwipePanel {
    #[track_caller]
    pub fn new(model: ArenaModel, run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            model,
            index: 0,
            run,
            is_revealed: false,
            vote: None,
            on_step: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn is_revealed(mut self, is_revealed: bool) -> Self {
        self.is_revealed = is_revealed;
        self
    }

    pub fn vote(mut self, vote: Option<ArenaVote>) -> Self {
        self.vote = vote;
        self
    }

    pub fn on_step(mut self, on_step: impl Fn(isize) + 'static) -> Self {
        self.on_step = Callback::new(on_step);
        self
    }
}

impl RenderRoots for SwipePanel {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            model,
            index,
            run,
            is_revealed,
            vote,
            on_step,
            ..
        } = self;

        let keys = [model.id];
        let list = use_entering_presence_list(
            window,
            cx,
            &keys,
            |key: &&'static str| *key,
            PresenceMode::Sync,
        );
        let rows = list.rows();
        Roots::new().children(rows.into_iter().map(|row| {
            SwipeBody::new(row.presence, model, run.clone())
                .key(row.key)
                .index(index)
                .is_revealed(is_revealed)
                .vote(vote)
                .on_step({
                    let on_step = on_step.clone();
                    move |event| on_step.call(event)
                })
        }))
    }
}

struct ArenaTabs {
    key: Key,
    models: Vec<ArenaModel>,
    run: RunSnapshot,
    is_revealed: bool,
    vote: Option<ArenaVote>,
    active_id: &'static str,
    on_active_change: Callback<&'static str>,
}

component!(ArenaTabs);

impl ArenaTabs {
    #[track_caller]
    pub fn new(models: Vec<ArenaModel>, run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            models,
            run,
            is_revealed: false,
            vote: None,
            active_id: "",
            on_active_change: Callback::new(|_| {}),
        }
    }

    pub fn is_revealed(mut self, is_revealed: bool) -> Self {
        self.is_revealed = is_revealed;
        self
    }

    pub fn vote(mut self, vote: Option<ArenaVote>) -> Self {
        self.vote = vote;
        self
    }

    pub fn active_id(mut self, active_id: &'static str) -> Self {
        self.active_id = active_id;
        self
    }

    pub fn on_active_change(mut self, on_active_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_active_change = Callback::new(on_active_change);
        self
    }
}

impl RenderOnce for ArenaTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            models,
            run,
            is_revealed,
            vote,
            active_id,
            on_active_change,
            ..
        } = self;

        let step_models = models.clone();
        let on_step = use_callback(window, cx, {
            let active_id = active_id;
            let on_active_change = on_active_change.clone();
            move |step: isize| {
                let next = stepped_id_of(&step_models, active_id, step);
                if let Some(next) = next {
                    on_active_change.call(next);
                }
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
        Tabs::new()
            .look(Look::new().gap_2())
            .value(active_id)
            .on_value_change(change_tab)
            .child(
                TabsList::new()
                    .look(Look::new().w_full())
                    .variant(TabsListVariant::Segmented)
                    .children(tabs.into_iter().map(|tab| {
                        TabsTab::new()
                            .key(tab.model.id)
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .gap_1p5()
                                    .px_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .value(tab.model.id)
                            .child(
                                div()
                                    .look(Look::new().min_w_0().truncate())
                                    .child(WordRoll::new().text(tab.label.clone())),
                            )
                            .child(StatusMark::new(tab.status))
                    })),
            )
            .children(models.into_iter().enumerate().map(|(index, model)| {
                TabsPanel::new().key(model.id).value(model.id).children(
                    SwipePanel::new(model, run.clone())
                        .index(index)
                        .is_revealed(is_revealed)
                        .vote(vote)
                        .on_step({
                            let on_step = on_step.clone();
                            move |event| on_step.call(event)
                        })
                        .roots(window, cx),
                )
            }))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_center()
                            .text_size(px(11.0)),
                    )
                    .child("Swipe or use the arrow keys to switch answers"),
            )
    }
}

struct StagePanel {
    key: Key,
    stage: Stage,
    presence: PresenceRow,
    motion: PresenceMotion,
    options: Vec<VoteOption>,
    result_line: String,
    on_vote: Callback<ArenaVote>,
    on_next: Callback<()>,
}

component!(StagePanel);

impl StagePanel {
    #[track_caller]
    pub fn new(
        stage: Stage,
        presence: PresenceRow,
        motion: PresenceMotion,
        options: Vec<VoteOption>,
    ) -> Self {
        Self {
            key: Key::here(),
            stage,
            presence,
            motion,
            options,
            result_line: String::new(),
            on_vote: Callback::new(|_| {}),
            on_next: Callback::new(|_| {}),
        }
    }

    pub fn result_line(mut self, result_line: impl Into<String>) -> Self {
        self.result_line = result_line.into();
        self
    }

    pub fn on_vote(mut self, on_vote: impl Fn(ArenaVote) + 'static) -> Self {
        self.on_vote = Callback::new(on_vote);
        self
    }

    pub fn on_next(mut self, on_next: impl Fn(()) + 'static) -> Self {
        self.on_next = Callback::new(on_next);
        self
    }
}

impl RenderOnce for StagePanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            stage,
            presence,
            motion,
            options,
            result_line,
            on_vote,
            on_next,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let style = presence.look();
        if stage == Stage::Vote {
            return div()
                .look(cn([Look::new().flex().flex_col().gap_2(), style]))
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child("Which answer is better?"),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_wrap().gap_1p5())
                        .children(options.into_iter().map(|option| {
                            Button::new()
                                .key(option.key)
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click({
                                    let on_vote = on_vote.clone();
                                    let option = option.clone();
                                    move |_| on_vote.call(option.vote)
                                })
                                .child(option.label.clone())
                        })),
                )
                .carried(presence)
                .into_any_element();
        }
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2(),
                style,
            ]))
            .child(
                div()
                    .look(Look::new().text_size(px(13.0)))
                    .child(result_line),
            )
            .child(
                Button::new()
                    .size(ButtonSize::Sm)
                    .on_click(move |_| on_next.call(()))
                    .child(RotateCcwIcon::new())
                    .child("Next round"),
            )
            .carried(presence)
            .into_any_element()
    }
}

pub struct Answer05 {
    key: Key,
}

component!(Answer05);
ndekoui_gpui::default_new!(Answer05);

#[allow(dead_code)]
impl Answer05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Answer05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let count = use_signal(window, cx, || ContenderCount::Two);
        let round = use_signal(window, cx, || 1_u32);
        let is_blind = use_signal(window, cx, || true);
        let vote = use_signal(window, cx, || None::<ArenaVote>);
        let standings = use_signal(window, cx, || empty_standings(ContenderCount::Two));
        let voted_rounds = use_signal(window, cx, || 0_usize);
        let active_tab_id = use_signal(window, cx, || None::<&'static str>);
        let view_options = InViewOptions {
            amount: IN_VIEW_SHARE,
            ..InViewOptions::default()
        };
        let view = use_in_view_within(window, cx, view_options);
        let kept = use_kept_height(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_presence = row_presence_of(should_reduce_motion());
        let frame = use_measured_size(window, cx);
        let current_count = count();
        let is_pair = current_count == ContenderCount::Two;
        let in_view = view.is_in_view();
        let pair_active = in_view && is_pair;
        let trio_active = in_view && !is_pair;
        let pair_run = use_run_script(
            window,
            cx,
            round_script_of(ContenderCount::Two),
            RunScriptOptions {
                initial: round_run(),
                is_active: pair_active,
                loop_after: None,
            },
        );
        let trio_run = use_run_script(
            window,
            cx,
            round_script_of(ContenderCount::Three),
            RunScriptOptions {
                initial: round_run(),
                is_active: trio_active,
                loop_after: None,
            },
        );
        let restart_pair = pair_run.restart.clone();
        let restart_trio = trio_run.restart.clone();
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
        let kept_options = use_hook(window, cx, || CopyValue::new(Vec::<VoteOption>::new()));
        let fresh_options = can_vote.then(|| vote_options_of(&models, is_revealed));
        let options = held_value_of(fresh_options, kept_options);
        let kept_line = use_hook(window, cx, || CopyValue::new(String::new()));
        let fresh_line = current_vote.map(|picked| result_line_of(picked, &contenders));
        let result_line = held_value_of(fresh_line, kept_line);
        let tab_id = tab_id_of(active_tab_id(), &models);
        let announcement = announcement_of(&snapshot, is_done, current_vote, &contenders);
        let stages = stages_of(can_vote, current_vote);
        let stage_list = use_presence_list(
            window,
            cx,
            &stages,
            |stage: &Stage| *stage,
            PresenceMode::Wait,
        );
        let stage_rows = stage_list.rows();
        let run_again = use_callback(window, cx, {
            let active_tab_id = active_tab_id.clone();
            let count = count.clone();
            let restart_pair = restart_pair.clone();
            let restart_trio = restart_trio.clone();
            let round = round.clone();
            let vote = vote.clone();
            move |()| {
                *round.write() += 1;
                vote.set(None);
                active_tab_id.set(None);
                let current = *count.peek();
                restart_round(current, restart_pair.clone(), restart_trio.clone());
            }
        });
        let vote_contenders = contenders.clone();
        let on_vote = use_callback(window, cx, {
            let standings = standings.clone();
            let vote = vote.clone();
            let voted_rounds = voted_rounds.clone();
            move |next: ArenaVote| {
                if !can_vote {
                    return;
                }
                vote.set(Some(next));
                let updated = with_vote(&standings.peek(), next, &vote_contenders);
                standings.set(updated);
                *voted_rounds.write() += 1;
            }
        });
        let change_count = {
            let active_tab_id = active_tab_id.clone();
            let standings = standings.clone();
            let voted_rounds = voted_rounds.clone();
            move |value: String| {
                let next = count_from(&value);
                count.set(next);
                round.set(1);
                vote.set(None);
                standings.set(empty_standings(next));
                voted_rounds.set(0);
                active_tab_id.set(None);
                restart_round(next, restart_pair.clone(), restart_trio.clone());
            }
        };
        let change_tab = use_callback(window, cx, move |id: &'static str| {
            active_tab_id.set(Some(id))
        });
        let columns_look = current_count.columns_look();
        let grid_look = cn([Look::new().grid().gap_3(), columns_look]);
        div()
            .look(cn([root_look(), Look::new().min_h(kept.min_height())]))
            .child(
                div()
                    .look(prompt_bar_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_basis(rems(14.0))
                                    .text_size(px(13.0))
                                    .line_height(relative(1.375)),
                            )
                            .child(PROMPT),
                    )
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .cursor_pointer()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Blind")
                            .child(
                                Switch::new()
                                    .checked(blind)
                                    .on_checked_change(move |checked: bool| is_blind.set(checked)),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click({
                                let run_again = run_again.clone();
                                move |_| run_again.call(())
                            })
                            .child(RotateCcwIcon::new())
                            .child("Run again"),
                    ),
            )
            .child(
                div()
                    .child(ClockGate::new().is_active(in_view).map(|parent| {
                        if is_tabs {
                            return parent.child(
                                ArenaTabs::new(models.clone(), snapshot.clone())
                                    .is_revealed(is_revealed)
                                    .vote(current_vote)
                                    .active_id(tab_id)
                                    .on_active_change(move |event| change_tab.call(event)),
                            );
                        }
                        parent.child(div().look(grid_look).children(
                            models.into_iter().enumerate().map(|(index, model)| {
                                ArenaColumn::new(model, snapshot.clone())
                                    .key(model.id)
                                    .index(index)
                                    .is_revealed(is_revealed)
                                    .vote(current_vote)
                            }),
                        ))
                    }))
                    .child(frame.probe()),
            )
            .child(
                AnimatedSize::new().children(stage_rows.into_iter().map(|row| {
                    StagePanel::new(row.key, row.presence, row_presence, options.clone())
                        .key(format!("{:?}", row.key))
                        .result_line(result_line.clone())
                        .on_vote({
                            let on_vote = on_vote.clone();
                            move |event| on_vote.call(event)
                        })
                        .on_next({
                            let run_again = run_again.clone();
                            move |event| run_again.call(event)
                        })
                })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.025))
                            .rounded(theme().radius_xl)
                            .p_3()
                            .dark(|look| look.bg(theme().foreground.opacity(0.04))),
                    )
                    .child(Leaderboard::new(contenders, standings()).rounds(voted_rounds())),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(11.0)),
                            )
                            .child(
                                "Illustrative: speeds, tokens and prices are made up for this demo",
                            ),
                    )
                    .child(
                        Segments::new()
                            .look(Look::new().w(rems(11.0)))
                            .value(current_count.value())
                            .segments(count_segments())
                            .on_value_change(change_count)
                            .label("Models in the arena"),
                    ),
            )
            .child(LiveRegion::new().message(announcement))
            .child(view.probe())
            .child(kept.probe())
    }
}
