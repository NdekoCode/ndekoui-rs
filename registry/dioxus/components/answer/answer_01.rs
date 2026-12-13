use std::sync::LazyLock;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ArrowUpIcon, ChevronDownIcon, CircleDashedIcon, RefreshCwIcon, ThumbsDownIcon, ThumbsUpIcon,
};
use ndekoui_dioxus::motion::{
    EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_presence_list, use_row_presence, use_swap,
};
use ndekoui_dioxus::preview_card::{
    Align, PreviewCardHandle, PreviewCardPayload, PreviewCardPopup, PreviewCardPortal,
    PreviewCardPositioner, PreviewCardRoot, PreviewCardStore, PreviewCardTrigger, Side,
    use_preview_card_handle,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::hooks::use_agent_run::{RunScriptOptions, RunScriptStep, use_run_script};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{
    AddedUsage, CallStatus, PlanStep, PlanStepPatch, RunEvent, RunOutcome, RunSnapshot, RunStatus,
    StepStatus, Timespan, ToolCall, elapsed_of, format_duration,
};
use crate::components::lib::motion_presets::{SPRING, row_presence_of};
use crate::components::lib::recipes::POPUP_TRANSITION;
use crate::components::lib::words::{append_word, leading_space_of, noun_of, words_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_message::MessageActions;
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::popover::POPOVER_GLIDE;
use crate::components::ui::textarea::Textarea;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::parts::copy_action::CopyAction;
use super::parts::in_view::use_in_view;
use super::parts::lab_tile::LabTile;
use super::parts::labs::LabId;

const PARAGRAPH_BREAK: &str = "\n\n";

const CARD_OPEN_DELAY_MS: u32 = 150;

const CARD_CLOSE_DELAY_MS: u32 = 90;

const IN_VIEW_SHARE: f64 = 0.3;

const START_MS: u64 = 400;

const SOURCE_MS: u64 = 280;

const SEARCH_DONE_MS: u64 = 200;

const READ_MS: u64 = 900;

const TOKEN_MS: u64 = 55;

const FILL_WORD_MS: u64 = 70;

const SEND_PAUSE_MS: u64 = 350;

const ROOT: &str = "bg-card hairline-ring ring-border flex w-full max-w-[36rem] flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const CITATION_MARK: &str = "keycap-3d focus-visible:ring-ring/25 relative ms-0.5 inline-flex h-4 min-w-4 items-center justify-center rounded-[4px] px-1 align-[0.12em] text-[10px] leading-none font-medium tabular-nums no-underline transition-[color,opacity,scale] duration-200 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px] starting:scale-75 starting:opacity-0";

const CITATION_OVERLAY: &str = "bg-primary/15 pointer-events-none absolute inset-0 rounded-[inherit] transition-opacity duration-150";

const POPUP: &str = "surface-raised w-72 max-w-[calc(100vw-2rem)] rounded-xl p-3 outline-none";

const PILL_LINK: &str = "bg-foreground/[0.05] focus-visible:ring-ring/25 relative flex h-6 max-w-52 items-center gap-1.5 overflow-hidden rounded-full ps-1 pe-1 text-xs no-underline outline-none focus-visible:ring-[3px]";

const PILL_OVERLAY: &str =
    "bg-primary/12 pointer-events-none absolute inset-0 transition-opacity duration-150";

const PILL_SITE: &str = "relative min-w-0 truncate transition-colors duration-150";

const PILL_NUMBER: &str = "keycap-3d text-muted-foreground relative inline-flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-[10px] tabular-nums";

const WORD: &str = "transition-opacity duration-300 ease-(--ease-out-strong) starting:opacity-0";

const CARET: &str =
    "bg-foreground/50 ms-1 inline-block h-[1em] w-[2px] animate-pulse rounded-full align-[-0.15em]";

const STEPS_BUTTON: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 -ms-1 flex h-7 w-fit max-w-full cursor-pointer items-center gap-1.5 rounded-md px-1 text-[13px] transition-colors outline-none focus-visible:ring-[3px]";

const STEPS_CHEVRON: &str =
    "size-3.5 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

const ACTION_BUTTON: &str =
    "text-muted-foreground aria-pressed:bg-foreground/[0.07] aria-pressed:text-primary-ink";

const COMPOSER: &str = "bg-card hairline-ring ring-foreground/12 dark:ring-foreground/15 has-[textarea:focus]:ring-ring/25 flex items-end gap-1.5 rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-shadow duration-150 has-[textarea:focus]:ring-[3px]";

const COMPOSER_FIELD: &str = "min-h-8 border-0 bg-transparent px-2 py-1.5 shadow-none ring-0 focus-visible:ring-0 dark:bg-transparent";

const BUBBLE: &str = "bg-foreground/[0.05] dark:bg-foreground/[0.07] max-w-[85%] rounded-xl px-3.5 py-2 text-sm leading-relaxed text-balance";

const EARLIER_BUTTON: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex h-8 w-full cursor-pointer items-center gap-2 rounded-lg px-2 text-start text-[13px] outline-none focus-visible:ring-[3px]";

const EARLIER_CHEVRON: &str = "text-muted-foreground size-3.5 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

const HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const PILL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.9),
    ..Target::NONE
};

const PILL_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const TURN_TRANSITION: Transition = Transition::tween(0.2, EASE_IN_OUT);

const PILL_FADE_TRANSITION: Transition = Transition::tween(0.15, EASE_IN_OUT);

/// A turn fades out of the flow while the next one fades in.
const TURN_FADE: PresenceMotion = PresenceMotion {
    initial: HIDDEN,
    animate: SHOWN,
    exit: HIDDEN,
    transition: TURN_TRANSITION,
    delay: 0.0,
    exit_transition: TURN_TRANSITION,
    exit_delay: 0.0,
};

const PILL_ENTER: PresenceMotion = PresenceMotion {
    initial: PILL_HIDDEN,
    animate: PILL_SHOWN,
    exit: PILL_HIDDEN,
    transition: SPRING,
    delay: 0.0,
    exit_transition: SPRING,
    exit_delay: 0.0,
};

const PILL_FADE: PresenceMotion = PresenceMotion {
    initial: HIDDEN,
    animate: SHOWN,
    exit: HIDDEN,
    transition: PILL_FADE_TRANSITION,
    delay: 0.0,
    exit_transition: PILL_FADE_TRANSITION,
    exit_delay: 0.0,
};

/// A page an answer cites.
#[derive(Clone, Debug, PartialEq)]
struct AnswerSource {
    id: &'static str,
    site: &'static str,
    title: &'static str,
    href: String,
    /// The line of the page the answer leans on.
    quote: &'static str,
}

/// A piece of a streamed answer: a word, a citation mark or a paragraph
/// break.
#[derive(Clone, Debug, PartialEq)]
enum AnswerToken {
    Word(String),
    Cite(usize),
    Break,
}

/// A token of a paragraph, with its place in the answer and in the
/// paragraph.
#[derive(Clone, Debug, PartialEq)]
struct PlacedToken {
    index: usize,
    position: usize,
    token: AnswerToken,
}

/// What a citation mark hands its card.
#[derive(Clone, Debug, PartialEq)]
struct CitationPayload {
    number: usize,
    source: AnswerSource,
}

/// A cited source shown as a pill under the answer.
#[derive(Clone, Debug, PartialEq)]
struct Pill {
    number: usize,
    source: AnswerSource,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AnswerStage {
    Idle,
    Searching,
    Reading,
    Writing,
    Done,
    Stopped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Feedback {
    Good,
    Bad,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AnswerId {
    PalletFee,
    OldTiers,
    Harbourline,
    Announced,
}

impl AnswerId {
    /// Its place in `ANSWERS`.
    const fn index(self) -> usize {
        match self {
            Self::PalletFee => 0,
            Self::OldTiers => 1,
            Self::Harbourline => 2,
            Self::Announced => 3,
        }
    }
}

const ANSWER_IDS: [AnswerId; 4] = [
    AnswerId::PalletFee,
    AnswerId::OldTiers,
    AnswerId::Harbourline,
    AnswerId::Announced,
];

const FOLLOW_UP_ORDER: [AnswerId; 3] = [
    AnswerId::OldTiers,
    AnswerId::Harbourline,
    AnswerId::Announced,
];

/// A canned answer: the question, the search, the text and its sources.
struct CannedAnswer {
    id: AnswerId,
    question: &'static str,
    query: &'static str,
    text: &'static str,
    found: Vec<AnswerSource>,
    /// Source ids in mark order.
    cited: Vec<&'static str>,
    follow_ups: Vec<AnswerId>,
}

/// A question asked: the current one, or one folded above it.
#[derive(Clone, Debug, PartialEq)]
struct Turn {
    id: String,
    question: String,
    answer_id: AnswerId,
}

/// An earlier question, as it stood when the next one was asked.
#[derive(Clone, Debug, PartialEq)]
struct TurnRecord {
    id: String,
    question: String,
    answer_id: AnswerId,
    stage: AnswerStage,
    shown_tokens: usize,
}

/// The follow-up questions offered once an answer is done.
#[derive(Clone, Debug, PartialEq)]
struct FollowUps {
    key: String,
    ids: Vec<AnswerId>,
}

fn make_source(
    id: &'static str,
    site: &'static str,
    slug: &str,
    title: &'static str,
    quote: &'static str,
) -> AnswerSource {
    let href = format!("https://{site}/{slug}");
    AnswerSource {
        id,
        site,
        title,
        href,
        quote,
    }
}

fn pallet_fee_answer() -> CannedAnswer {
    CannedAnswer {
        id: AnswerId::PalletFee,
        question: "Did Brightmoor change its pallet fees this year?",
        query: "brightmoor pallet fee 2026",
        text: "Yes. Brightmoor moved bulk orders to a flat fee of 18.40 EUR per pallet on 1 October.[1] Before that, its tiered rate started at 15.90 EUR.[2]\n\nThe flat fee applies from 40 pallets, so smaller orders keep the old tiers.[1] Two regional carriers matched it within a month,[3] and contracts signed before September keep the old rate until they renew.[4]",
        found: vec![
            make_source(
                "fees",
                "brightmoor-supply.example",
                "pricing/pallets",
                "Pallet fees from 1 October",
                "From 1 October, bulk orders are billed a flat fee of 18.40 EUR per pallet. Orders under 40 pallets keep the tiers in Annex B.",
            ),
            make_source(
                "rates",
                "harbourline-freight.example",
                "news/autumn-rates",
                "Regional pallet rates, autumn update",
                "Until September, the Brightmoor tiered rate started at 15.90 EUR per pallet.",
            ),
            make_source(
                "index",
                "freightdesk.example",
                "index/q3",
                "Q3 freight index",
                "Pallet prices in the region rose 6% over the quarter.",
            ),
            make_source(
                "matched",
                "palletwatch.example",
                "flat-fees",
                "Who matched the new flat fees",
                "Two regional carriers matched the 18.40 EUR fee within a month of the change.",
            ),
            make_source(
                "waivers",
                "buyers-circle.example",
                "t/brightmoor-waivers",
                "Thread: Brightmoor fee waivers",
                "Brightmoor confirmed that contracts signed before September keep the old rate until renewal.",
            ),
            make_source(
                "tracker",
                "ledgerline.example",
                "suppliers/brightmoor",
                "Supplier fee tracker",
                "Brightmoor: one fee change recorded this year.",
            ),
        ],
        cited: vec!["fees", "rates", "matched", "waivers"],
        follow_ups: vec![
            AnswerId::OldTiers,
            AnswerId::Harbourline,
            AnswerId::Announced,
        ],
    }
}

fn old_tiers_answer() -> CannedAnswer {
    CannedAnswer {
        id: AnswerId::OldTiers,
        question: "Which orders keep the old tiers?",
        query: "brightmoor annex b tiered pallet rate",
        text: "Two kinds of orders keep the tiers. Orders under 40 pallets are still billed by tier, from 15.90 EUR for the first ten pallets.[1]\n\nContracts signed before 1 September also keep the tiered rate until their renewal date, whatever the order size.[2]",
        found: vec![
            make_source(
                "annex",
                "brightmoor-supply.example",
                "pricing/annex-b",
                "Annex B: tiered pallet rates",
                "Orders under 40 pallets are billed by tier, from 15.90 EUR for the first ten pallets.",
            ),
            make_source(
                "tracker",
                "ledgerline.example",
                "suppliers/brightmoor",
                "Supplier fee tracker",
                "Brightmoor: one fee change recorded this year.",
            ),
            make_source(
                "renewal",
                "buyers-circle.example",
                "t/brightmoor-waivers",
                "Thread: Brightmoor fee waivers",
                "Contracts signed before 1 September keep the tiered rate until their renewal date.",
            ),
        ],
        cited: vec!["annex", "renewal"],
        follow_ups: vec![AnswerId::Harbourline, AnswerId::Announced],
    }
}

fn harbourline_answer() -> CannedAnswer {
    CannedAnswer {
        id: AnswerId::Harbourline,
        question: "How does Harbourline price pallets now?",
        query: "harbourline freight pallet rate 2026",
        text: "Harbourline still prices by tier. Its first tier is 16.20 EUR per pallet and drops to 14.80 EUR above 60 pallets.[1]\n\nIt matched the Brightmoor flat fee of 18.40 EUR only on overnight routes.[2] For a regular order of 50 pallets, Harbourline comes out cheaper.[1]",
        found: vec![
            make_source(
                "tiers",
                "harbourline-freight.example",
                "rates",
                "Pallet rates and tiers",
                "Tier one is 16.20 EUR per pallet. Above 60 pallets, tier three is 14.80 EUR.",
            ),
            make_source(
                "index",
                "freightdesk.example",
                "index/q3",
                "Q3 freight index",
                "Pallet prices in the region rose 6% over the quarter.",
            ),
            make_source(
                "overnight",
                "palletwatch.example",
                "flat-fees",
                "Who matched the new flat fees",
                "Harbourline matched the 18.40 EUR flat fee on overnight routes only.",
            ),
        ],
        cited: vec!["tiers", "overnight"],
        follow_ups: vec![AnswerId::OldTiers, AnswerId::Announced],
    }
}

fn announced_answer() -> CannedAnswer {
    CannedAnswer {
        id: AnswerId::Announced,
        question: "When was the change announced?",
        query: "brightmoor flat pallet fee announcement",
        text: "Brightmoor announced the flat fee on 2 September in a news post.[1] The note reached account holders the same day,[2] four weeks before the fee took effect on 1 October.[3]",
        found: vec![
            make_source(
                "news",
                "brightmoor-supply.example",
                "news/flat-pallet-fee",
                "News: a flat fee for bulk pallets",
                "Today we are announcing a flat pallet fee for bulk orders, effective 1 October.",
            ),
            make_source(
                "coverage",
                "palletwatch.example",
                "brightmoor-goes-flat",
                "Brightmoor goes flat",
                "The note went to account holders on 2 September, four weeks ahead of the change.",
            ),
            make_source(
                "fees",
                "brightmoor-supply.example",
                "pricing/pallets",
                "Pallet fees from 1 October",
                "From 1 October, bulk orders are billed a flat fee of 18.40 EUR per pallet.",
            ),
        ],
        cited: vec!["news", "coverage", "fees"],
        follow_ups: vec![AnswerId::OldTiers, AnswerId::Harbourline],
    }
}

/// The answers in `AnswerId` order.
fn answers() -> Vec<CannedAnswer> {
    vec![
        pallet_fee_answer(),
        old_tiers_answer(),
        harbourline_answer(),
        announced_answer(),
    ]
}

static ANSWERS: LazyLock<Vec<CannedAnswer>> = LazyLock::new(answers);

fn tokens_by_answer() -> Vec<Vec<AnswerToken>> {
    let all = ANSWERS.iter().map(|answer| tokens_of(answer.text));
    all.collect()
}

static TOKENS: LazyLock<Vec<Vec<AnswerToken>>> = LazyLock::new(tokens_by_answer);

fn answer_of(id: AnswerId) -> &'static CannedAnswer {
    let index = id.index();
    &ANSWERS[index]
}

fn tokens_for(id: AnswerId) -> &'static [AnswerToken] {
    let index = id.index();
    &TOKENS[index]
}

fn is_not_digit(character: char) -> bool {
    !character.is_ascii_digit()
}

/// The numbers of the `[n]` marks in `piece`.
fn cite_numbers_of(piece: &str) -> Vec<usize> {
    let mut numbers = Vec::new();
    let mut rest = piece;
    while let Some(open) = rest.find('[') {
        let after = &rest[open + 1..];
        let found_end = after.find(is_not_digit);
        let digits_end = found_end.unwrap_or(after.len());
        let digits = &after[..digits_end];
        let tail = &after[digits_end..];
        let closes = tail.starts_with(']');
        let has_digits = !digits.is_empty();
        let is_mark = closes && has_digits;
        rest = after;
        if !is_mark {
            continue;
        }
        let parsed = digits.parse::<usize>();
        if let Ok(number) = parsed {
            numbers.push(number);
        }
    }
    numbers
}

fn tokens_of_piece(piece: &str) -> Vec<AnswerToken> {
    let Some(first_mark) = piece.find('[') else {
        let word = AnswerToken::Word(piece.to_string());
        return vec![word];
    };
    let mut tokens = Vec::new();
    let text = &piece[..first_mark];
    if !text.is_empty() {
        let word = AnswerToken::Word(text.to_string());
        tokens.push(word);
    }
    for number in cite_numbers_of(piece) {
        tokens.push(AnswerToken::Cite(number));
    }
    tokens
}

/// "fee.[1] Before" gives the word "fee.", the mark 1 and the word
/// "Before"; a blank line starts a paragraph.
fn tokens_of(text: &str) -> Vec<AnswerToken> {
    let mut tokens = Vec::new();
    let paragraphs = text.split(PARAGRAPH_BREAK);
    for (index, paragraph) in paragraphs.enumerate() {
        if index > 0 {
            tokens.push(AnswerToken::Break);
        }
        for piece in words_of(paragraph) {
            let piece_tokens = tokens_of_piece(&piece);
            tokens.extend(piece_tokens);
        }
    }
    tokens
}

fn visible_of(tokens: &[AnswerToken], shown: usize) -> &[AnswerToken] {
    let count = shown.min(tokens.len());
    &tokens[..count]
}

fn paragraphs_of(tokens: &[AnswerToken], shown: usize) -> Vec<Vec<PlacedToken>> {
    let mut paragraphs: Vec<Vec<PlacedToken>> = vec![Vec::new()];
    let visible = visible_of(tokens, shown);
    for (index, token) in visible.iter().enumerate() {
        if *token == AnswerToken::Break {
            paragraphs.push(Vec::new());
            continue;
        }
        let Some(current) = paragraphs.last_mut() else {
            continue;
        };
        let position = current.len();
        let placed = PlacedToken {
            index,
            position,
            token: token.clone(),
        };
        current.push(placed);
    }
    paragraphs.retain(|paragraph| !paragraph.is_empty());
    paragraphs
}

fn cited_numbers_of(tokens: &[AnswerToken], shown: usize) -> Vec<usize> {
    let mut numbers = Vec::new();
    let visible = visible_of(tokens, shown);
    for token in visible {
        let AnswerToken::Cite(number) = token else {
            continue;
        };
        let is_known = numbers.contains(number);
        if !is_known {
            numbers.push(*number);
        }
    }
    numbers
}

fn plain_part_of(token: &AnswerToken) -> String {
    match token {
        AnswerToken::Word(text) => format!(" {text}"),
        AnswerToken::Cite(number) => format!("[{number}]"),
        AnswerToken::Break => PARAGRAPH_BREAK.to_string(),
    }
}

fn plain_text_of(tokens: &[AnswerToken]) -> String {
    let parts = tokens.iter().map(plain_part_of);
    let joined: String = parts.collect();
    let tidied = joined.replace("\n\n ", PARAGRAPH_BREAK);
    tidied.trim().to_string()
}

fn source_line_of(index: usize, source: &AnswerSource) -> String {
    let number = index + 1;
    format!("[{number}] {}, {}", source.title, source.href)
}

fn copy_text_of(tokens: &[AnswerToken], sources: &[AnswerSource]) -> String {
    let body = plain_text_of(tokens);
    let numbered = sources.iter().enumerate();
    let lines: Vec<String> = numbered
        .map(|(index, source)| source_line_of(index, source))
        .collect();
    let list = lines.join("\n");
    format!("{body}\n\nSources\n{list}")
}

fn cited_sources_of(answer: &CannedAnswer) -> Vec<AnswerSource> {
    let mut cited = Vec::new();
    for id in &answer.cited {
        let found = answer.found.iter().find(|candidate| candidate.id == *id);
        if let Some(source) = found {
            cited.push(source.clone());
        }
    }
    cited
}

fn found_of(answer: &CannedAnswer, count: usize) -> Vec<AnswerSource> {
    let shown = count.min(answer.found.len());
    answer.found[..shown].to_vec()
}

fn pills_of(sources: &[AnswerSource], shown_numbers: &[usize]) -> Vec<Pill> {
    let mut pills = Vec::new();
    for (index, source) in sources.iter().enumerate() {
        let number = index + 1;
        let is_shown = shown_numbers.contains(&number);
        if !is_shown {
            continue;
        }
        let pill = Pill {
            number,
            source: source.clone(),
        };
        pills.push(pill);
    }
    pills
}

fn lit_overlay_of(is_lit: bool) -> &'static str {
    if is_lit {
        return "opacity-100";
    }
    "opacity-0"
}

fn lit_text_of(is_lit: bool) -> &'static str {
    if is_lit {
        return "text-primary-ink";
    }
    "text-muted-foreground"
}

fn pill_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return PILL_FADE;
    }
    PILL_ENTER
}

fn step_by_id<'a>(plan: &'a [PlanStep], id: &str) -> Option<&'a PlanStep> {
    plan.iter().find(|step| step.id == id)
}

fn stage_of(run: &RunSnapshot) -> AnswerStage {
    if run.status == RunStatus::Cancelled {
        return AnswerStage::Stopped;
    }
    if run.status == RunStatus::Done {
        return AnswerStage::Done;
    }
    let running = run
        .plan
        .iter()
        .find(|step| step.status == StepStatus::Running);
    let Some(running) = running else {
        return AnswerStage::Idle;
    };
    if running.id == "search" {
        return AnswerStage::Searching;
    }
    if running.id == "read" {
        return AnswerStage::Reading;
    }
    AnswerStage::Writing
}

fn search_span_of(plan: &[PlanStep]) -> Timespan {
    let search = step_by_id(plan, "search");
    let read = step_by_id(plan, "read");
    let started_at = search.and_then(|step| step.started_at);
    let ended_at = read.and_then(|step| step.ended_at);
    Timespan {
        started_at,
        ended_at,
    }
}

fn is_looking_stage(stage: AnswerStage) -> bool {
    let is_searching = stage == AnswerStage::Searching;
    let is_reading = stage == AnswerStage::Reading;
    is_searching || is_reading
}

fn span_text_of(span: Timespan) -> String {
    let start_or_zero = span.started_at.unwrap_or(0.0);
    let end = span.ended_at.unwrap_or(start_or_zero);
    let elapsed = elapsed_of(span, end);
    format_duration(elapsed)
}

fn call_status_of(status: StepStatus) -> CallStatus {
    match status {
        StepStatus::Upcoming => CallStatus::Queued,
        StepStatus::Running => CallStatus::Running,
        StepStatus::Done => CallStatus::Done,
        StepStatus::Failed => CallStatus::Failed,
        StepStatus::Skipped => CallStatus::Queued,
    }
}

/// What a step says before, while and after it runs, and once stopped.
struct StepWording {
    upcoming: String,
    running: String,
    done: String,
    stopped: String,
}

fn step_wording_of(id: &str, found_count: usize, cite_count: usize) -> StepWording {
    let source_noun = noun_of(found_count, "source", None);
    let sources = format!("{found_count} {source_noun}");
    let citation_noun = noun_of(cite_count, "citation", None);
    let citations = format!("{cite_count} {citation_noun}");
    if id == "search" {
        return StepWording {
            upcoming: "Search the web".to_string(),
            running: "Searching the web".to_string(),
            done: "Searched the web".to_string(),
            stopped: "Stopped while searching".to_string(),
        };
    }
    if id == "read" {
        return StepWording {
            upcoming: "Read the sources".to_string(),
            running: format!("Reading {sources}"),
            done: format!("Read {sources}"),
            stopped: "Stopped while reading".to_string(),
        };
    }
    StepWording {
        upcoming: "Write the answer".to_string(),
        running: "Writing the answer".to_string(),
        done: format!("Wrote the answer with {citations}"),
        stopped: "Stopped while writing".to_string(),
    }
}

fn step_label_of(id: &str, status: StepStatus, found_count: usize, cite_count: usize) -> String {
    let wording = step_wording_of(id, found_count, cite_count);
    if status == StepStatus::Running {
        return wording.running;
    }
    if status == StepStatus::Done {
        return wording.done;
    }
    if status == StepStatus::Skipped {
        return wording.stopped;
    }
    wording.upcoming
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

fn toggled_feedback(current: Option<Feedback>, choice: Feedback) -> Option<Feedback> {
    if current == Some(choice) {
        return None;
    }
    Some(choice)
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

fn script_step(after: u64, event: RunEvent) -> RunScriptStep {
    RunScriptStep { after, event }
}

fn search_call_of(source: &AnswerSource) -> RunEvent {
    let call = ToolCall {
        id: source.id.to_string(),
        tool: "web_search".to_string(),
        label: source.title.to_string(),
        status: CallStatus::Done,
        ..ToolCall::default()
    };
    RunEvent::CallStarted(call)
}

fn one_token() -> RunEvent {
    let usage = AddedUsage {
        output_tokens: Some(1.0),
        ..AddedUsage::default()
    };
    RunEvent::UsageAdded(usage)
}

fn script_of(id: AnswerId) -> Vec<RunScriptStep> {
    let answer = answer_of(id);
    let token_count = tokens_for(id).len();
    let started = RunEvent::RunStarted { title: None };
    let mut steps = vec![
        script_step(START_MS, started),
        script_step(0, step_event("search", StepStatus::Running)),
    ];
    for found in &answer.found {
        steps.push(script_step(SOURCE_MS, search_call_of(found)));
    }
    steps.push(script_step(
        SEARCH_DONE_MS,
        step_event("search", StepStatus::Done),
    ));
    steps.push(script_step(0, step_event("read", StepStatus::Running)));
    steps.push(script_step(READ_MS, step_event("read", StepStatus::Done)));
    steps.push(script_step(0, step_event("write", StepStatus::Running)));
    for _ in 0..token_count {
        steps.push(script_step(TOKEN_MS, one_token()));
    }
    steps.push(script_step(0, step_event("write", StepStatus::Done)));
    let finished = RunEvent::RunFinished(RunOutcome::Done);
    steps.push(script_step(0, finished));
    steps
}

fn plan_step(id: &str, title: &str) -> PlanStep {
    PlanStep {
        id: id.to_string(),
        title: title.to_string(),
        ..PlanStep::default()
    }
}

fn idle_run() -> RunSnapshot {
    let plan = vec![
        plan_step("search", "Searched the web"),
        plan_step("read", "Read the sources"),
        plan_step("write", "Wrote the answer"),
    ];
    RunSnapshot {
        id: "answer".to_string(),
        title: "Answer".to_string(),
        plan,
        ..RunSnapshot::default()
    }
}

fn answer_id_for_question(question: &str, asked: &[AnswerId]) -> AnswerId {
    let cleaned = question.trim();
    let trimmed = cleaned.to_lowercase();
    let matched = ANSWERS
        .iter()
        .find(|answer| answer.question.to_lowercase() == trimmed);
    if let Some(answer) = matched {
        return answer.id;
    }
    let unasked = FOLLOW_UP_ORDER.into_iter().find(|id| !asked.contains(id));
    unasked.unwrap_or(FOLLOW_UP_ORDER[0])
}

fn finished_count_of(is_finished: bool, total: usize, run: &RunSnapshot) -> usize {
    if is_finished {
        return total;
    }
    run.usage.output_tokens as usize
}

fn record_of(turn: &Turn, run: &RunSnapshot) -> TurnRecord {
    let stage = stage_of(run);
    let is_finished = stage == AnswerStage::Done;
    let total = tokens_for(turn.answer_id).len();
    let shown_tokens = finished_count_of(is_finished, total, run);
    TurnRecord {
        id: turn.id.clone(),
        question: turn.question.clone(),
        answer_id: turn.answer_id,
        stage,
        shown_tokens,
    }
}

fn announcement_of(stage: AnswerStage, notice: &str) -> String {
    if !notice.is_empty() {
        return notice.to_string();
    }
    let said = match stage {
        AnswerStage::Searching => "Searching sources",
        AnswerStage::Writing => "Writing the answer",
        AnswerStage::Done => "Answer ready",
        AnswerStage::Stopped => "Answer stopped",
        _ => "",
    };
    said.to_string()
}

fn feedback_notice_of(feedback: Option<Feedback>) -> &'static str {
    match feedback {
        Some(Feedback::Good) => "Marked as a good answer",
        Some(Feedback::Bad) => "Marked as a bad answer",
        None => "Feedback removed",
    }
}

fn is_settled_stage(stage: AnswerStage) -> bool {
    let is_done = stage == AnswerStage::Done;
    let is_stopped = stage == AnswerStage::Stopped;
    is_done || is_stopped
}

fn composer_key_label_of(is_answering: bool) -> &'static str {
    if is_answering {
        return "Stop the answer";
    }
    "Send the question"
}

fn follow_up_ids_of(answer_id: AnswerId, asked: &[AnswerId]) -> Vec<AnswerId> {
    let answer = answer_of(answer_id);
    let unasked = answer.follow_ups.iter().filter(|id| !asked.contains(id));
    unasked.copied().collect()
}

fn follow_up_items_of(shows: bool, key: String, ids: Vec<AnswerId>) -> Vec<FollowUps> {
    if !shows {
        return Vec::new();
    }
    vec![FollowUps { key, ids }]
}

fn earlier_summary_of(is_stopped: bool, count: usize) -> String {
    if is_stopped {
        return "Stopped".to_string();
    }
    let noun = noun_of(count, "source", None);
    format!("{count} {noun}")
}

fn first_index_of(paragraph: &[PlacedToken]) -> usize {
    paragraph.first().map_or(0, |placed| placed.index)
}

/// The current turn as its row draws it: a leaving row keeps the last one
/// it had.
#[derive(Clone, Debug, PartialEq)]
struct TurnItem {
    turn: Turn,
    run: RunSnapshot,
    feedback: Option<Feedback>,
}

/// A paragraph of the answer, keyed by its first token.
#[derive(Clone, Debug, PartialEq)]
struct ParagraphView {
    start: usize,
    tokens: Vec<PlacedToken>,
    shows_caret: bool,
}

fn cited_by_answer() -> Vec<Vec<AnswerSource>> {
    let all = ANSWERS.iter().map(cited_sources_of);
    all.collect()
}

static CITED: LazyLock<Vec<Vec<AnswerSource>>> = LazyLock::new(cited_by_answer);

/// The cited sources of an answer, in mark order.
fn cited_for(id: AnswerId) -> &'static [AnswerSource] {
    let index = id.index();
    &CITED[index]
}

fn count_word_of(count: usize, value: f64) -> WordRollWord {
    let text = count.to_string();
    let number = rsx! {
        MotionNumber { value }
    };
    WordRollWord::node("count", text, number)
}

fn summary_words_of(
    stage: AnswerStage,
    found_count: usize,
    span: Timespan,
    value: f64,
) -> Vec<WordRollWord> {
    let noun = noun_of(found_count, "source", None);
    let count = count_word_of(found_count, value);
    if stage == AnswerStage::Idle {
        return vec!["Getting".into(), "ready".into()];
    }
    if stage == AnswerStage::Searching {
        return vec!["Searching,".into(), count, noun.into(), "found".into()];
    }
    if stage == AnswerStage::Reading {
        return vec!["Reading".into(), count, noun.into()];
    }
    let time = span_text_of(span);
    vec![
        "Searched".into(),
        count,
        noun.into(),
        "in".into(),
        time.into(),
    ]
}

fn paragraph_views_of(
    tokens: &[AnswerToken],
    shown: usize,
    is_streaming: bool,
) -> Vec<ParagraphView> {
    let paragraphs = paragraphs_of(tokens, shown);
    let last = paragraphs.len().saturating_sub(1);
    let mut views = Vec::new();
    for (place, paragraph) in paragraphs.into_iter().enumerate() {
        let start = first_index_of(&paragraph);
        let is_last = place == last;
        let shows_caret = is_streaming && is_last;
        let view = ParagraphView {
            start,
            tokens: paragraph,
            shows_caret,
        };
        views.push(view);
    }
    views
}

fn questions_of(ids: &[AnswerId]) -> Vec<&'static str> {
    let questions = ids.iter().map(|id| answer_of(*id).question);
    questions.collect()
}

fn is_send_key(event: &KeyboardEvent) -> bool {
    let is_enter = event.key() == Key::Enter;
    let is_new_line = event.modifiers().shift();
    let is_composing = event.is_composing();
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

fn turn_key_of(item: &TurnItem) -> String {
    item.turn.id.clone()
}

fn record_key_of(record: &TurnRecord) -> String {
    record.id.clone()
}

fn follow_ups_key_of(item: &FollowUps) -> String {
    item.key.clone()
}

fn kept_selector_of(mark: String) -> String {
    format!("[data-ndekoui-kept-height=\"{mark}\"]")
}

fn first_turn() -> Turn {
    let first = answer_of(AnswerId::PalletFee);
    Turn {
        id: "turn-0".to_string(),
        question: first.question.to_string(),
        answer_id: first.id,
    }
}

/// A citation mark in the answer: a link to its source that opens the
/// source's card, and lights its pill.
#[component]
fn CitationMark(
    number: usize,
    source: AnswerSource,
    card: PreviewCardHandle<CitationPayload>,
    lit: Signal<Option<usize>>,
) -> Element {
    let mut lit = lit;
    let is_lit = lit() == Some(number);
    let tone = lit_text_of(is_lit);
    let classes = cn(&[CITATION_MARK, tone]);
    let shade = lit_overlay_of(is_lit);
    let overlay = cn(&[CITATION_OVERLAY, shade]);
    let label = format!("Source {number}: {}, {}", source.title, source.site);
    let href = source.href.clone();
    let payload_value = CitationPayload { number, source };
    let payload = PreviewCardPayload::new(payload_value);
    // The card's link takes no pointer or focus handlers of its own, so
    // they join its attributes.
    let light_on_pointer =
        dioxus_elements::events::onpointerenter(move |_: PointerEvent| lit.set(Some(number)));
    let dim_on_pointer =
        dioxus_elements::events::onpointerleave(move |_: PointerEvent| lit.set(None));
    let light_on_focus =
        dioxus_elements::events::onfocus(move |_: FocusEvent| lit.set(Some(number)));
    let dim_on_blur = dioxus_elements::events::onblur(move |_: FocusEvent| lit.set(None));
    let listeners = vec![
        light_on_pointer,
        dim_on_pointer,
        light_on_focus,
        dim_on_blur,
    ];
    rsx! {
        PreviewCardTrigger {
            handle: PreviewCardStore::from(card),
            payload,
            delay: CARD_OPEN_DELAY_MS,
            close_delay: CARD_CLOSE_DELAY_MS,
            class: classes,
            attributes: listeners,
            href,
            target: "_blank",
            rel: "noreferrer",
            aria_label: label,
            span { "aria-hidden": "true", class: overlay }
            span { class: "relative", "{number}" }
        }
    }
}

/// The card of a citation: its site, title and the line quoted.
#[component]
fn CitationBody(payload: CitationPayload) -> Element {
    let CitationPayload { number, source } = payload;
    let quote = format!("\u{201c}{}\u{201d}", source.quote);
    rsx! {
        div { class: "flex flex-col gap-2",
            span { class: "flex items-center gap-1.5",
                CompanyMark { seed: source.site, size: CompanyMarkSize::Sm }
                span { class: "text-primary-ink min-w-0 flex-1 truncate text-xs", "{source.site}" }
                span { class: "text-muted-foreground text-xs tabular-nums", "Source {number}" }
            }
            span { class: "text-[13px] font-medium text-balance", "{source.title}" }
            blockquote { class: "border-foreground/10 text-muted-foreground border-s-2 ps-3 text-[13px] leading-relaxed",
                "{quote}"
            }
        }
    }
}

/// The card the citation marks open, placed over the mark that opened it.
#[component]
fn CitationPopup(card: PreviewCardHandle<CitationPayload>) -> Element {
    let positioner_class = cn(&["z-50", POPOVER_GLIDE]);
    let popup_class = cn(&[POPUP, POPUP_TRANSITION]);
    let payload = card.payload();
    rsx! {
        PreviewCardRoot { handle: PreviewCardStore::from(card),
            PreviewCardPortal {
                PreviewCardPositioner {
                    side: Side::Top,
                    side_offset: 8.0,
                    align: Align::Center,
                    class: positioner_class,
                    PreviewCardPopup { class: popup_class,
                        AnimatedSize {
                            if let Some(payload) = payload {
                                CitationBody { payload }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One cited source under the answer.
#[component]
fn PillRow(
    pill: Pill,
    presence: PresenceRow,
    motion: PresenceMotion,
    lit: Signal<Option<usize>>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let mut lit = lit;
    let Pill { number, source } = pill;
    let is_lit = lit() == Some(number);
    let shade = lit_overlay_of(is_lit);
    let overlay = cn(&[PILL_OVERLAY, shade]);
    let tone = lit_text_of(is_lit);
    let site_class = cn(&[PILL_SITE, tone]);
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            a {
                href: source.href,
                target: "_blank",
                rel: "noreferrer",
                onpointerenter: move |_| lit.set(Some(number)),
                onpointerleave: move |_| lit.set(None),
                onfocus: move |_| lit.set(Some(number)),
                onblur: move |_| lit.set(None),
                class: PILL_LINK,
                span { "aria-hidden": "true", class: overlay }
                CompanyMark {
                    seed: source.site,
                    size: CompanyMarkSize::Sm,
                    class: "relative rounded-full",
                }
                span { class: site_class, "{source.site}" }
                span { class: PILL_NUMBER, "{number}" }
            }
        }
    }
}

/// The sources cited so far, as pills that light with their marks.
#[component]
fn SourcePills(
    sources: &'static [AnswerSource],
    shown_numbers: Vec<usize>,
    lit: Signal<Option<usize>>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = pill_motion_of(should_reduce_motion());
    let pills = pills_of(sources, &shown_numbers);
    let list = use_presence_list(
        &pills,
        |pill: &Pill| pill.source.id,
        PresenceMode::PopLayout,
    );
    let rows = list.rows();
    rsx! {
        ul { "aria-label": "Sources", class: "flex flex-wrap gap-1.5",
            for row in rows {
                PillRow {
                    key: "{row.key}",
                    pill: row.item,
                    presence: row.presence,
                    motion,
                    lit,
                }
            }
        }
    }
}

/// A word of the answer, or a citation mark.
#[component]
fn TokenView(
    placed: PlacedToken,
    sources: &'static [AnswerSource],
    card: PreviewCardHandle<CitationPayload>,
    lit: Signal<Option<usize>>,
) -> Element {
    match placed.token {
        AnswerToken::Word(text) => {
            let space = leading_space_of(placed.position);
            rsx! {
                span { class: WORD, "{space}{text}" }
            }
        }
        AnswerToken::Cite(number) => {
            let Some(place) = number.checked_sub(1) else {
                return rsx! {};
            };
            let Some(source) = sources.get(place) else {
                return rsx! {};
            };
            rsx! {
                CitationMark {
                    number,
                    source: source.clone(),
                    card,
                    lit,
                }
            }
        }
        AnswerToken::Break => rsx! {},
    }
}

/// One paragraph of the answer, with the caret while it streams last.
#[component]
fn AnswerParagraph(
    tokens: Vec<PlacedToken>,
    sources: &'static [AnswerSource],
    card: PreviewCardHandle<CitationPayload>,
    lit: Signal<Option<usize>>,
    shows_caret: bool,
) -> Element {
    rsx! {
        p {
            for placed in tokens {
                TokenView {
                    key: "{placed.index}",
                    placed: placed.clone(),
                    sources,
                    card,
                    lit,
                }
            }
            if shows_caret {
                span { "aria-hidden": "true", class: CARET }
            }
        }
    }
}

/// An answer whose citation marks open their source's card, with the cited
/// sources as pills under it.
#[component]
fn CitedAnswer(
    tokens: &'static [AnswerToken],
    /// The cited sources in mark order: mark 1 is the first.
    sources: &'static [AnswerSource],
    /// How many tokens have streamed so far.
    shown_tokens: usize,
    is_streaming: bool,
) -> Element {
    let lit = use_signal(|| None::<usize>);
    let card = use_preview_card_handle::<CitationPayload>();
    let paragraphs = paragraph_views_of(tokens, shown_tokens, is_streaming);
    let shown_numbers = cited_numbers_of(tokens, shown_tokens);
    rsx! {
        div { class: "flex flex-col gap-3",
            div { class: "text-foreground flex flex-col gap-2.5 text-sm leading-relaxed",
                for paragraph in paragraphs {
                    AnswerParagraph {
                        key: "{paragraph.start}",
                        tokens: paragraph.tokens,
                        sources,
                        card,
                        lit,
                        shows_caret: paragraph.shows_caret,
                    }
                }
            }
            SourcePills { sources, shown_numbers, lit }
            CitationPopup { card }
        }
    }
}

/// Where a step stands, or the dashed ring once it was stopped.
#[component]
fn StepGlyph(status: StepStatus) -> Element {
    if status == StepStatus::Skipped {
        return rsx! {
            span { class: "inline-flex size-4 shrink-0",
                CircleDashedIcon { class: "text-muted-foreground size-4" }
                span { class: "sr-only", "Stopped" }
            }
        };
    }
    let call_status = call_status_of(status);
    rsx! {
        CallStatusMark { status: call_status }
    }
}

/// A source the search found.
#[component]
fn FoundRow(source: AnswerSource, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            span { class: "flex h-6 items-center gap-1.5 text-xs",
                CompanyMark { seed: source.site, size: CompanyMarkSize::Sm }
                span { class: "min-w-0 truncate", "{source.title}" }
                span { class: "text-muted-foreground hidden shrink-0 @sm:inline", "{source.site}" }
            }
        }
    }
}

/// The sources the search found so far.
#[component]
fn FoundList(found: Vec<AnswerSource>, motion: PresenceMotion) -> Element {
    let list = use_presence_list(
        &found,
        |source: &AnswerSource| source.id,
        PresenceMode::Sync,
    );
    let rows = list.rows();
    rsx! {
        ul { "aria-label": "Sources found", class: "flex flex-col",
            for row in rows {
                FoundRow {
                    key: "{row.key}",
                    source: row.item,
                    presence: row.presence,
                    motion,
                }
            }
        }
    }
}

/// One step of the plan, and under the search, the query and what it found.
#[component]
fn StepRow(
    id: String,
    status: StepStatus,
    query: &'static str,
    found: Vec<AnswerSource>,
    cite_count: usize,
    motion: PresenceMotion,
) -> Element {
    let found_count = found.len();
    let label = step_label_of(&id, status, found_count, cite_count);
    let is_search = id == "search";
    rsx! {
        li { class: "flex flex-col gap-1.5",
            span { class: "flex items-center gap-2 text-[13px]",
                Swap { swap_key: status.name(), class: "size-4 shrink-0",
                    StepGlyph { status }
                }
                span { class: "min-w-0 truncate", "{label}" }
            }
            if is_search {
                div { class: "flex flex-col gap-1 ps-6",
                    span { class: "text-muted-foreground truncate font-mono text-xs",
                        "{query}"
                    }
                    FoundList { found, motion }
                }
            }
        }
    }
}

/// The steps of an answer folded into one rolling line: what it searched,
/// read and wrote, with the clock while it looks.
#[component]
fn AnswerSteps(
    plan: Vec<PlanStep>,
    /// What the search query was, shown under the first step.
    query: &'static str,
    found: Vec<AnswerSource>,
    cite_count: usize,
    stage: AnswerStage,
) -> Element {
    let mut is_open = use_signal(|| false);
    let panel_id = use_id();
    let controls_id = panel_id.clone();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let span = search_span_of(&plan);
    let found_count = found.len();
    let count_value = found_count as f64;
    let words = summary_words_of(stage, found_count, span, count_value);
    let is_looking = is_looking_stage(stage);
    let has_started = span.started_at.is_some();
    let shows_clock = is_looking && has_started;
    let open = is_open();
    let expanded = open.to_string();
    let chevron_turn = chevron_turn_of(open);
    let chevron = cn(&[STEPS_CHEVRON, chevron_turn]);
    rsx! {
        div { class: "@container flex flex-col",
            button {
                r#type: "button",
                "aria-expanded": expanded,
                "aria-controls": controls_id,
                onclick: move |_| is_open.toggle(),
                class: STEPS_BUTTON,
                span { class: "min-w-0 truncate",
                    WordRoll { words }
                }
                if shows_clock {
                    LiveDuration {
                        item: span,
                        is_running: is_looking,
                        class: "text-muted-foreground/80 text-xs",
                    }
                }
                ChevronDownIcon { class: chevron }
            }
            Fold { open, id: panel_id,
                ol { class: "flex flex-col gap-2 pt-2 pb-1",
                    for step in plan.iter() {
                        StepRow {
                            key: "{step.id}",
                            id: step.id.clone(),
                            status: step.status,
                            query,
                            found: found.clone(),
                            cite_count,
                            motion,
                        }
                    }
                }
            }
        }
    }
}

/// An icon action under the answer, with its own tooltip.
#[component]
fn ActionButton(
    tooltip: &'static str,
    label: &'static str,
    pressed: Option<bool>,
    on_press: EventHandler<()>,
    children: Element,
) -> Element {
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let classes = cn(&[&look, ACTION_BUTTON]);
    let is_pressed = pressed.map(|is_pressed| is_pressed.to_string());
    rsx! {
        Tooltip {
            TooltipTrigger {
                class: classes,
                onclick: move |_| on_press.call(()),
                aria_label: label,
                aria_pressed: is_pressed,
                {children}
            }
            TooltipContent { "{tooltip}" }
        }
    }
}

/// Copy, regenerate and rate the answer.
#[component]
fn AnswerActions(
    copy_text: String,
    feedback: Option<Feedback>,
    on_feedback: EventHandler<Option<Feedback>>,
    on_regenerate: EventHandler<()>,
    on_copied: EventHandler<()>,
) -> Element {
    let is_good = feedback == Some(Feedback::Good);
    let is_bad = feedback == Some(Feedback::Bad);
    let next_good = toggled_feedback(feedback, Feedback::Good);
    let next_bad = toggled_feedback(feedback, Feedback::Bad);
    rsx! {
        MessageActions { class: "-ms-1.5",
            CopyAction {
                text: copy_text,
                label: "Copy the answer",
                tooltip: "Copy",
                on_copied,
            }
            ActionButton {
                tooltip: "Regenerate",
                label: "Regenerate the answer",
                on_press: on_regenerate,
                RefreshCwIcon { class: "size-3.5" }
            }
            ActionButton {
                tooltip: "Good answer",
                label: "Good answer",
                pressed: is_good,
                on_press: move |()| on_feedback.call(next_good),
                ThumbsUpIcon { class: "size-3.5" }
            }
            ActionButton {
                tooltip: "Bad answer",
                label: "Bad answer",
                pressed: is_bad,
                on_press: move |()| on_feedback.call(next_bad),
                ThumbsDownIcon { class: "size-3.5" }
            }
        }
    }
}

/// The question asked, on the right.
#[component]
fn QuestionBubble(question: String) -> Element {
    rsx! {
        div { class: "flex justify-end",
            p { class: BUBBLE, "{question}" }
        }
    }
}

/// The question, the steps, the answer and its actions of one turn.
#[component]
fn TurnBody(
    turn: Turn,
    run: RunSnapshot,
    feedback: Option<Feedback>,
    on_feedback: EventHandler<Option<Feedback>>,
    on_regenerate: EventHandler<()>,
    on_copied: EventHandler<()>,
) -> Element {
    let answer = answer_of(turn.answer_id);
    let tokens = tokens_for(turn.answer_id);
    let cited = cited_for(turn.answer_id);
    let cite_count = cited.len();
    let copy_text = copy_text_of(tokens, cited);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let stage = stage_of(&run);
    let found = found_of(answer, run.calls.len());
    let is_done = stage == AnswerStage::Done;
    let shown_tokens = finished_count_of(is_done, tokens.len(), &run);
    let has_answer_text = shown_tokens > 0;
    let is_writing = stage == AnswerStage::Writing;
    let is_settled = is_settled_stage(stage);
    let actions = use_presence(is_settled, motion);
    rsx! {
        QuestionBubble { question: turn.question }
        div { class: "flex items-start gap-2.5",
            LabTile { lab: LabId::Anthropic, class: "mt-1" }
            div { class: "flex min-w-0 flex-1 flex-col gap-2",
                AnswerSteps {
                    plan: run.plan,
                    query: answer.query,
                    found,
                    cite_count,
                    stage,
                }
                AnimatedSize {
                    if has_answer_text {
                        CitedAnswer {
                            tokens,
                            sources: cited,
                            shown_tokens,
                            is_streaming: is_writing,
                        }
                    }
                }
                if actions.is_mounted() {
                    div {
                        class: "overflow-hidden",
                        style: actions.style(),
                        "data-ndekoui-presence": actions.mark(),
                        onmounted: move |event| actions.on_mounted(event),
                        AnswerActions {
                            copy_text,
                            feedback,
                            on_feedback,
                            on_regenerate,
                            on_copied,
                        }
                    }
                }
            }
        }
    }
}

/// The current turn, fading in, at rest, or fading out of the flow and
/// holding what it showed once the next question comes.
#[component]
fn TurnRow(
    item: TurnItem,
    presence: PresenceRow,
    on_feedback: EventHandler<Option<Feedback>>,
    on_regenerate: EventHandler<()>,
    on_copied: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, TURN_FADE);
    let TurnItem {
        turn,
        run,
        feedback,
    } = item;
    rsx! {
        div {
            class: "flex flex-col gap-3",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            TurnBody {
                turn,
                run,
                feedback,
                on_feedback,
                on_regenerate,
                on_copied,
            }
        }
    }
}

/// An earlier question, folded to one line that opens on its answer.
#[component]
fn EarlierTurn(record: TurnRecord) -> Element {
    let mut is_open = use_signal(|| false);
    let panel_id = use_id();
    let controls_id = panel_id.clone();
    let tokens = tokens_for(record.answer_id);
    let sources = cited_for(record.answer_id);
    let is_stopped = record.stage == AnswerStage::Stopped;
    let has_text = record.shown_tokens > 0;
    let summary = earlier_summary_of(is_stopped, sources.len());
    let open = is_open();
    let expanded = open.to_string();
    let chevron_turn = chevron_turn_of(open);
    let chevron = cn(&[EARLIER_CHEVRON, chevron_turn]);
    rsx! {
        div { class: "flex flex-col",
            button {
                r#type: "button",
                "aria-expanded": expanded,
                "aria-controls": controls_id,
                onclick: move |_| is_open.toggle(),
                class: EARLIER_BUTTON,
                span { class: "min-w-0 flex-1 truncate", "{record.question}" }
                span { class: "text-muted-foreground shrink-0 text-xs", "{summary}" }
                ChevronDownIcon { class: chevron }
            }
            Fold { open, id: panel_id,
                div { class: "flex flex-col gap-3 px-2 pt-2 pb-3",
                    QuestionBubble { question: record.question.clone() }
                    if has_text {
                        CitedAnswer {
                            tokens,
                            sources,
                            shown_tokens: record.shown_tokens,
                            is_streaming: false,
                        }
                    }
                    if !has_text {
                        p { class: "text-muted-foreground text-[13px]",
                            "Stopped before the answer started"
                        }
                    }
                }
            }
        }
    }
}

/// An earlier question, folding into the list above the current one.
#[component]
fn EarlierRow(record: TurnRecord, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            EarlierTurn { record }
        }
    }
}

/// The follow-up questions offered once the answer is done.
#[component]
fn FollowUpsRow(
    item: FollowUps,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_filling: bool,
    on_pick: EventHandler<&'static str>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let questions = questions_of(&item.ids);
    rsx! {
        div {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex flex-col gap-2",
                p { class: "text-muted-foreground text-xs", "Ask next" }
                ul { class: "flex flex-wrap gap-1.5",
                    for question in questions {
                        li { key: "{question}", class: "max-w-full",
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                disabled: is_filling,
                                onclick: move |_| on_pick.call(question),
                                class: "max-w-full",
                                span { class: "truncate", "{question}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The field for the next question, whose key stops the answer under way.
#[component]
fn Composer(
    draft: String,
    is_answering: bool,
    is_filling: bool,
    on_draft_change: EventHandler<String>,
    on_send: EventHandler<()>,
    on_stop: EventHandler<()>,
) -> Element {
    let has_text = !draft.trim().is_empty();
    let can_send = has_text && !is_filling;
    let can_press = is_answering || can_send;
    let is_disabled = !can_press;
    let key_label = composer_key_label_of(is_answering);
    let glyph_key = is_answering.to_string();
    let is_read_only = is_filling.then_some(true);
    let handle_keys = move |event: KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        if is_answering {
            return;
        }
        on_send.call(());
    };
    let press = move |_: MouseEvent| {
        if is_answering {
            on_stop.call(());
            return;
        }
        on_send.call(());
    };
    rsx! {
        div { class: COMPOSER,
            Textarea {
                rows: "1",
                value: draft,
                on_value_change: on_draft_change,
                onkeydown: handle_keys,
                readonly: is_read_only,
                aria_label: "Ask a follow-up",
                placeholder: "Ask a follow-up",
                class: COMPOSER_FIELD,
            }
            Button {
                size: ButtonSize::Icon,
                aria_label: key_label,
                disabled: is_disabled,
                onclick: press,
                Swap { swap_key: glyph_key,
                    if is_answering {
                        span {
                            "aria-hidden": "true",
                            class: "size-2.5 rounded-[2px] bg-current",
                        }
                    }
                    if !is_answering {
                        ArrowUpIcon {}
                    }
                }
            }
        }
    }
}

/// Follows whether a share of the piece shows, once its root carries the
/// mark its kept height gives it after mount.
#[component]
fn ViewWatch(selector: String, is_in_view: Signal<bool>) -> Element {
    let seen = use_in_view(selector, IN_VIEW_SHARE);
    let mut shown = is_in_view;
    use_effect(move || shown.set(seen()));
    rsx! {}
}

/// A search answer that streams with citations: it searches, reads and
/// writes in a line that unfolds into its steps, each mark opens its
/// source's card, and follow-up questions start a new turn while the
/// earlier ones fold above.
#[component]
pub fn Answer01() -> Element {
    let mut turn = use_signal(first_turn);
    let mut earlier = use_signal(Vec::<TurnRecord>::new);
    let mut asked = use_signal(|| vec![AnswerId::PalletFee]);
    let mut is_stopped = use_signal(|| false);
    let mut draft = use_signal(String::new);
    let mut is_filling = use_signal(|| false);
    let mut feedback = use_signal(|| None::<Feedback>);
    let mut notice = use_signal(String::new);
    let mut turn_count = use_signal(|| 1_usize);
    let is_in_view = use_signal(|| false);
    let kept = use_kept_height();
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let current = turn();
    let is_active = is_in_view() && !is_stopped();
    // One run per answer: each plays its own script, and only the current
    // turn's run plays.
    let runs = ANSWER_IDS.map(|id| {
        let is_current = current.answer_id == id;
        let options = RunScriptOptions {
            is_active: is_active && is_current,
            ..RunScriptOptions::new(idle_run())
        };
        use_run_script(script_of(id), options)
    });
    let restarts = runs.each_ref().map(|run| run.restart);
    let current_index = current.answer_id.index();
    let snapshot = runs[current_index].snapshot.clone();
    let stores = runs.map(|run| run.store);
    let stage = stage_of(&snapshot);
    let is_answering = !is_settled_stage(stage);
    let said = notice();
    let announcement = announcement_of(stage, &said);
    let ask_stores = stores.clone();
    let ask = use_callback(move |question: String| {
        let trimmed = question.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        let asked_ids = asked();
        let answer_id = answer_id_for_question(&trimmed, &asked_ids);
        let current_turn = turn();
        let current_index = current_turn.answer_id.index();
        let run = ask_stores[current_index].snapshot();
        let record = record_of(&current_turn, &run);
        earlier.write().push(record);
        let count = turn_count();
        let next_turn = Turn {
            id: format!("turn-{count}"),
            question: trimmed,
            answer_id,
        };
        turn.set(next_turn);
        turn_count.set(count + 1);
        asked.write().push(answer_id);
        draft.set(String::new());
        is_stopped.set(false);
        feedback.set(None);
        notice.set(String::new());
        let index = answer_id.index();
        restarts[index].call(());
    });
    let fill_and_ask = move |question: &'static str| {
        if is_filling() {
            return;
        }
        timeouts.clear_all();
        let words = words_of(question);
        let word_count = words.len() as u64;
        is_filling.set(true);
        draft.set(String::new());
        for (index, word) in words.into_iter().enumerate() {
            let place = index as u64 + 1;
            let delay = place * FILL_WORD_MS;
            let type_word = move || {
                let typed = draft();
                let next = append_word(&typed, &word);
                draft.set(next);
            };
            timeouts.schedule(type_word, delay);
        }
        let typing_time = (word_count + 1) * FILL_WORD_MS;
        let send_at = typing_time + SEND_PAUSE_MS;
        let send = move || {
            is_filling.set(false);
            ask.call(question.to_string());
        };
        timeouts.schedule(send, send_at);
    };
    let send = move |()| {
        if is_answering {
            return;
        }
        let question = draft();
        ask.call(question);
    };
    let stop = move |()| {
        let current_turn = turn();
        let index = current_turn.answer_id.index();
        let store = &stores[index];
        let run = store.snapshot();
        let running = run
            .plan
            .iter()
            .find(|step| step.status == StepStatus::Running);
        if let Some(step) = running {
            store.dispatch(step_event(&step.id, StepStatus::Skipped));
        }
        store.dispatch(RunEvent::RunFinished(RunOutcome::Cancelled));
        is_stopped.set(true);
    };
    let regenerate = move |()| {
        is_stopped.set(false);
        feedback.set(None);
        notice.set(String::new());
        let current_turn = turn();
        let index = current_turn.answer_id.index();
        restarts[index].call(());
    };
    let change_feedback = move |next: Option<Feedback>| {
        feedback.set(next);
        let said = feedback_notice_of(next);
        notice.set(said.to_string());
    };
    let copied = move |()| notice.set("Answer copied".to_string());
    let change_draft = move |text: String| draft.set(text);

    let earlier_records = earlier();
    let has_earlier = !earlier_records.is_empty();
    let earlier_list = use_presence_list(&earlier_records, record_key_of, PresenceMode::Sync);
    let earlier_rows = earlier_list.rows();
    let turn_item = TurnItem {
        turn: current.clone(),
        run: snapshot,
        feedback: feedback(),
    };
    let turn_list = use_swap(&turn_item, turn_key_of);
    let turn_rows = turn_list.rows();
    let is_done = stage == AnswerStage::Done;
    let asked_ids = asked();
    let follow_up_ids = follow_up_ids_of(current.answer_id, &asked_ids);
    let has_follow_ups = !follow_up_ids.is_empty();
    let shows_follow_ups = is_done && has_follow_ups;
    let follow_up_key = format!("follow-ups-{}", current.id);
    let follow_up_items = follow_up_items_of(shows_follow_ups, follow_up_key, follow_up_ids);
    let follow_up_list = use_presence_list(&follow_up_items, follow_ups_key_of, PresenceMode::Sync);
    let follow_up_rows = follow_up_list.rows();
    let filling = is_filling();
    let draft_text = draft();
    let watched = kept.mark().map(kept_selector_of);

    rsx! {
        div {
            class: ROOT,
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| kept.on_mounted(event),
            if has_earlier {
                ul {
                    "aria-label": "Earlier questions",
                    class: "-mx-2 flex flex-col",
                    for row in earlier_rows {
                        EarlierRow {
                            key: "{row.key}",
                            record: row.item,
                            presence: row.presence,
                            motion,
                        }
                    }
                }
            }
            div { class: "relative",
                for row in turn_rows {
                    TurnRow {
                        key: "{row.key}",
                        item: row.item,
                        presence: row.presence,
                        on_feedback: change_feedback,
                        on_regenerate: regenerate,
                        on_copied: copied,
                    }
                }
            }
            for row in follow_up_rows {
                FollowUpsRow {
                    key: "{row.key}",
                    item: row.item,
                    presence: row.presence,
                    motion,
                    is_filling: filling,
                    on_pick: fill_and_ask,
                }
            }
            Composer {
                draft: draft_text,
                is_answering,
                is_filling: filling,
                on_draft_change: change_draft,
                on_send: send,
                on_stop: stop,
            }
            LiveRegion { message: announcement }
            if let Some(selector) = watched {
                ViewWatch { selector, is_in_view }
            }
        }
    }
}
