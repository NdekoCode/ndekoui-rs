use std::sync::LazyLock;

use gpui::{ClickEvent, Empty, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    ArrowUpIcon, ChevronDownIcon, CircleDashedIcon, RefreshCwIcon, ThumbsDownIcon, ThumbsUpIcon,
};
use ndekoui_gpui::motion::{
    EASE_IN_OUT, InViewOptions, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_in_view_within, use_presence, use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::preview_card::{
    Align, PreviewCardHandle, PreviewCardPayload, PreviewCardPopup, PreviewCardPortal,
    PreviewCardPositioner, PreviewCardRoot, PreviewCardStore, PreviewCardTrigger, Side,
    use_preview_card_handle,
};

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
use crate::components::lib::recipes::popup_transition;
use crate::components::lib::words::{append_word, leading_space_of, noun_of, words_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_message::MessageActions;
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::textarea::Textarea;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::parts::copy_action::CopyAction;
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

fn root_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .max_w(rems(36.0))
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn citation_mark_look() -> Look {
    Look::new()
        .keycap_3d()
        .relative()
        .ml_0p5()
        .flex()
        .h_4()
        .min_w_4()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .px_1()
        .text_size(px(10.0))
        .line_height(relative(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .text_decoration_none()
        .transition(
            Moves::COLORS | Moves::OPACITY | Moves::MOVE,
            200,
            Curve::OutStrong,
        )
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .starting(|look| look.scale(0.75).opacity(0.0))
}

fn citation_overlay_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.15))
        .pointer_events_none()
        .absolute()
        .inset_0()
        .rounded_inherit()
        .transition(Moves::OPACITY, 150, Curve::Default)
}

fn popup_look() -> Look {
    Look::new()
        .surface_raised()
        .w_72()
        .max_w(vw(100.0) + px(-32.0))
        .rounded(theme().radius_xl)
        .p_3()
}

fn pill_link_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .relative()
        .flex()
        .h_6()
        .max_w(rems(13.0))
        .items_center()
        .gap_1p5()
        .overflow_hidden()
        .rounded_full()
        .pl_1()
        .pr_1()
        .text_xs()
        .line_height(rems(1.0))
        .text_decoration_none()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn pill_overlay_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.12))
        .pointer_events_none()
        .absolute()
        .inset_0()
        .transition(Moves::OPACITY, 150, Curve::Default)
}

fn pill_site_look() -> Look {
    Look::new()
        .relative()
        .min_w_0()
        .truncate()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn pill_number_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .relative()
        .flex()
        .h_4()
        .min_w_4()
        .items_center()
        .justify_center()
        .rounded_full()
        .px_1()
        .text_size(px(10.0))
        .tabular()
}

fn word_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY, 300, Curve::OutStrong)
        .starting(|look| look.opacity(0.0))
}

fn caret_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.5))
        .ml_1()
        .using(|look, vars| look.h(vars.em(1.0)).w(px(2.0)))
        .animate(Animation::Pulse)
        .rounded_full()
}

fn steps_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .ml_neg_1()
        .flex()
        .h_7()
        .w_fit()
        .max_w_full()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_md)
        .px_1()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn steps_chevron_look() -> Look {
    Look::new()
        .size_3p5()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn action_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .when_data("aria-pressed", |look| {
            look.bg(theme().foreground.opacity(0.07))
                .text_color(theme().primary_ink)
        })
}

fn composer_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .flex()
        .items_end()
        .gap_1p5()
        .rounded(theme().radius_xl)
        .p_1p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW, 150, Curve::Default)
        .focus_within(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| look.ring_color(theme().foreground.opacity(0.15)))
}

fn composer_field_look() -> Look {
    Look::new()
        .min_h_8()
        .border_0()
        .bg(transparent_black())
        .px_2()
        .py_1p5()
        .shadow_none()
        .ring_width(px(0.0))
        .focus_visible(|look| look.ring_width(px(0.0)))
        .dark(|look| look.bg(transparent_black()))
}

fn bubble_look() -> Look {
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

fn earlier_button_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn earlier_chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_3p5()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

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

#[derive(Clone, Debug, PartialEq)]
struct AnswerSource {
    id: &'static str,
    site: &'static str,
    title: &'static str,
    href: String,
    quote: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
enum AnswerToken {
    Word(String),
    Cite(usize),
    Break,
}

#[derive(Clone, Debug, PartialEq)]
struct PlacedToken {
    index: usize,
    position: usize,
    token: AnswerToken,
}

#[derive(Clone, Debug, PartialEq)]
struct CitationPayload {
    number: usize,
    source: AnswerSource,
}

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

#[derive(Clone)]
struct CannedAnswer {
    id: AnswerId,
    question: &'static str,
    query: &'static str,
    text: &'static str,
    found: Vec<AnswerSource>,
    cited: Vec<&'static str>,
    follow_ups: Vec<AnswerId>,
}

#[derive(Clone, Debug, PartialEq)]
struct Turn {
    id: String,
    question: String,
    answer_id: AnswerId,
}

#[derive(Clone, Debug, PartialEq)]
struct TurnRecord {
    id: String,
    question: String,
    answer_id: AnswerId,
    stage: AnswerStage,
    shown_tokens: usize,
}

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

fn lit_overlay_of(is_lit: bool) -> Look {
    if is_lit {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.0)
}

fn lit_text_of(is_lit: bool) -> Look {
    if is_lit {
        return Look::new().text_color(theme().primary_ink);
    }
    Look::new().text_color(theme().muted_foreground)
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

#[derive(Clone)]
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

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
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

#[derive(Clone, Debug, PartialEq)]
struct TurnItem {
    turn: Turn,
    run: RunSnapshot,
    feedback: Option<Feedback>,
}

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

fn cited_for(id: AnswerId) -> &'static [AnswerSource] {
    let index = id.index();
    &CITED[index]
}

fn count_word_of(count: usize, value: f64) -> WordRollWord {
    let text = count.to_string();
    let number = MotionNumber::new().value(value).into_any_element();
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

fn is_send_key(event: &KeyDownEvent) -> bool {
    let is_enter = html::key_of(&event) == WebKey::Enter;
    let is_new_line = event.keystroke.modifiers.shift;
    let is_composing = html::is_composing(&event);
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

fn first_turn() -> Turn {
    let first = answer_of(AnswerId::PalletFee);
    Turn {
        id: "turn-0".to_string(),
        question: first.question.to_string(),
        answer_id: first.id,
    }
}

struct CitationMark {
    key: Key,
    number: usize,
    source: AnswerSource,
    card: PreviewCardHandle<CitationPayload>,
    lit: Signal<Option<usize>>,
}

component!(CitationMark);

impl CitationMark {
    #[track_caller]
    pub fn new(
        source: AnswerSource,
        card: PreviewCardHandle<CitationPayload>,
        lit: Signal<Option<usize>>,
    ) -> Self {
        Self {
            key: Key::here(),
            number: 0,
            source,
            card,
            lit,
        }
    }

    pub fn number(mut self, number: usize) -> Self {
        self.number = number;
        self
    }
}

impl RenderOnce for CitationMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            number,
            source,
            card,
            lit,
            ..
        } = self;

        let is_lit = lit() == Some(number);
        let tone = lit_text_of(is_lit);
        let looks = cn([citation_mark_look(), tone]);
        let shade = lit_overlay_of(is_lit);
        let overlay = cn([citation_overlay_look(), shade]);
        let label = format!("Source {number}: {}, {}", source.title, source.site);
        let href = source.href.clone();
        let payload_value = CitationPayload { number, source };
        let payload = PreviewCardPayload::new(payload_value);
        let trigger = PreviewCardTrigger::new()
            .look(looks)
            .handle(PreviewCardStore::from(card))
            .payload(payload)
            .delay(CARD_OPEN_DELAY_MS)
            .close_delay(CARD_CLOSE_DELAY_MS)
            .on_focus(move |()| lit.set(Some(number)))
            .on_blur(move |()| lit.set(None))
            .href(href)
            .aria_label(label)
            .child(div().look(overlay).data("aria-hidden", true))
            .child(div().look(Look::new().relative()).child(number.to_string()));
        div()
            .look(Look::new().flex())
            .on_hover(move |is_over, _, _| {
                let lit_number = is_over.then_some(number);
                lit.set(lit_number);
            })
            .child(trigger)
    }
}

struct CitationBody {
    key: Key,
    payload: CitationPayload,
}

component!(CitationBody);

impl CitationBody {
    #[track_caller]
    pub fn new(payload: CitationPayload) -> Self {
        Self {
            key: Key::here(),
            payload,
        }
    }
}

impl RenderOnce for CitationBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { payload, .. } = self;

        let CitationPayload { number, source } = payload;
        let quote = format!("“{}”", source.quote);
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1p5())
                    .child(
                        CompanyMark::new()
                            .seed(source.site)
                            .size(CompanyMarkSize::Sm),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().primary_ink)
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(source.site),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format!("Source {number}")),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .balance(),
                    )
                    .child(source.title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .border_color(theme().foreground.opacity(0.1))
                            .text_color(theme().muted_foreground)
                            .border_l_2()
                            .pl_3()
                            .text_size(px(13.0))
                            .line_height(relative(1.625)),
                    )
                    .child(quote),
            )
    }
}

struct CitationPopup {
    key: Key,
    card: PreviewCardHandle<CitationPayload>,
}

component!(CitationPopup);

impl CitationPopup {
    #[track_caller]
    pub fn new(card: PreviewCardHandle<CitationPayload>) -> Self {
        Self {
            key: Key::here(),
            card,
        }
    }
}

impl RenderOnce for CitationPopup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { card, .. } = self;

        let positioner_look = Look::new().z(50);
        let own_popup_look = cn([popup_look(), popup_transition()]);
        let payload = card.payload();
        PreviewCardRoot::new()
            .handle(PreviewCardStore::from(card))
            .child(
                PreviewCardPortal::new().child(
                    PreviewCardPositioner::new()
                        .look(positioner_look)
                        .side(Side::Top)
                        .side_offset(8.0)
                        .align(Align::Center)
                        .child(PreviewCardPopup::new().look(own_popup_look).child(
                            AnimatedSize::new().when_some(payload, |parent, payload| {
                                parent.child(CitationBody::new(payload))
                            }),
                        )),
                ),
            )
    }
}

struct PillRow {
    key: Key,
    pill: Pill,
    presence: PresenceRow,
    motion: PresenceMotion,
    lit: Signal<Option<usize>>,
}

component!(PillRow);

impl PillRow {
    #[track_caller]
    pub fn new(
        pill: Pill,
        presence: PresenceRow,
        motion: PresenceMotion,
        lit: Signal<Option<usize>>,
    ) -> Self {
        Self {
            key: Key::here(),
            pill,
            presence,
            motion,
            lit,
        }
    }
}

impl RenderOnce for PillRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            pill,
            presence,
            motion,
            lit,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let lit = lit;
        let Pill { number, source } = pill;
        let is_lit = lit() == Some(number);
        let shade = lit_overlay_of(is_lit);
        let overlay = cn([pill_overlay_look(), shade]);
        let tone = lit_text_of(is_lit);
        let site_look = cn([pill_site_look(), tone]);
        div()
            .look(presence.look())
            .child(
                html::anchor()
                    .look(pill_link_look())
                    .href(source.href.clone())
                    .on_pointer_enter({
                        let lit = lit.clone();
                        let number = number.clone();
                        move |_| lit.set(Some(number))
                    })
                    .on_pointer_leave({
                        let lit = lit.clone();
                        move |_| lit.set(None)
                    })
                    .on_focus({
                        let lit = lit.clone();
                        let number = number.clone();
                        move |_| lit.set(Some(number))
                    })
                    .on_blur(move |_| lit.set(None))
                    .child(div().look(overlay).data("aria-hidden", true))
                    .child(
                        CompanyMark::new()
                            .look(Look::new().relative().rounded_full())
                            .seed(source.site)
                            .size(CompanyMarkSize::Sm),
                    )
                    .child(div().look(site_look).child(source.site))
                    .child(div().look(pill_number_look()).child(number.to_string())),
            )
            .carried(presence)
    }
}

struct SourcePills {
    key: Key,
    sources: &'static [AnswerSource],
    shown_numbers: Vec<usize>,
    lit: Signal<Option<usize>>,
}

component!(SourcePills);

impl SourcePills {
    #[track_caller]
    pub fn new(
        sources: &'static [AnswerSource],
        shown_numbers: Vec<usize>,
        lit: Signal<Option<usize>>,
    ) -> Self {
        Self {
            key: Key::here(),
            sources,
            shown_numbers,
            lit,
        }
    }
}

impl RenderOnce for SourcePills {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            sources,
            shown_numbers,
            lit,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = pill_motion_of(should_reduce_motion());
        let pills = pills_of(sources, &shown_numbers);
        let list = use_presence_list(
            window,
            cx,
            &pills,
            |pill: &Pill| pill.source.id,
            PresenceMode::PopLayout,
        );
        let rows = list.rows();
        div()
            .look(Look::new().flex().flex_wrap().gap_1p5())
            .role(Role::List)
            .aria_label("Sources")
            .children(
                rows.into_iter()
                    .map(|row| PillRow::new(row.item, row.presence, motion, lit).key(row.key)),
            )
    }
}

struct TokenView {
    key: Key,
    placed: PlacedToken,
    sources: &'static [AnswerSource],
    card: PreviewCardHandle<CitationPayload>,
    lit: Signal<Option<usize>>,
}

component!(TokenView);

impl TokenView {
    #[track_caller]
    pub fn new(
        placed: PlacedToken,
        sources: &'static [AnswerSource],
        card: PreviewCardHandle<CitationPayload>,
        lit: Signal<Option<usize>>,
    ) -> Self {
        Self {
            key: Key::here(),
            placed,
            sources,
            card,
            lit,
        }
    }
}

impl RenderOnce for TokenView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            placed,
            sources,
            card,
            lit,
            ..
        } = self;

        match placed.token {
            AnswerToken::Word(text) => {
                let space = leading_space_of(placed.position);
                div()
                    .look(word_look())
                    .child(format!("{space}{text}"))
                    .into_any_element()
            }
            AnswerToken::Cite(number) => {
                let Some(place) = number.checked_sub(1) else {
                    return Empty.into_any_element();
                };
                let Some(source) = sources.get(place) else {
                    return Empty.into_any_element();
                };
                CitationMark::new(source.clone(), card, lit)
                    .number(number)
                    .into_any_element()
            }
            AnswerToken::Break => Empty.into_any_element(),
        }
    }
}

struct AnswerParagraph {
    key: Key,
    tokens: Vec<PlacedToken>,
    sources: &'static [AnswerSource],
    card: PreviewCardHandle<CitationPayload>,
    lit: Signal<Option<usize>>,
    shows_caret: bool,
}

component!(AnswerParagraph);

impl AnswerParagraph {
    #[track_caller]
    pub fn new(
        tokens: Vec<PlacedToken>,
        sources: &'static [AnswerSource],
        card: PreviewCardHandle<CitationPayload>,
        lit: Signal<Option<usize>>,
    ) -> Self {
        Self {
            key: Key::here(),
            tokens,
            sources,
            card,
            lit,
            shows_caret: false,
        }
    }

    pub fn shows_caret(mut self, shows_caret: bool) -> Self {
        self.shows_caret = shows_caret;
        self
    }
}

impl RenderOnce for AnswerParagraph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tokens,
            sources,
            card,
            lit,
            shows_caret,
            ..
        } = self;

        html::inline()
            .children(
                tokens.into_iter().map(|placed| {
                    TokenView::new(placed.clone(), sources, card, lit).key(placed.index)
                }),
            )
            .when(shows_caret, |parent| {
                parent.child(div().look(caret_look()).data("aria-hidden", true))
            })
    }
}

struct CitedAnswer {
    key: Key,
    tokens: &'static [AnswerToken],
    sources: &'static [AnswerSource],
    shown_tokens: usize,
    is_streaming: bool,
}

component!(CitedAnswer);

impl CitedAnswer {
    #[track_caller]
    pub fn new(tokens: &'static [AnswerToken], sources: &'static [AnswerSource]) -> Self {
        Self {
            key: Key::here(),
            tokens,
            sources,
            shown_tokens: 0,
            is_streaming: false,
        }
    }

    pub fn shown_tokens(mut self, shown_tokens: usize) -> Self {
        self.shown_tokens = shown_tokens;
        self
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }
}

impl RenderOnce for CitedAnswer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            tokens,
            sources,
            shown_tokens,
            is_streaming,
            ..
        } = self;

        let lit = use_signal(window, cx, || None::<usize>);
        let card = use_preview_card_handle::<CitationPayload>(window, cx);
        let paragraphs = paragraph_views_of(tokens, shown_tokens, is_streaming);
        let shown_numbers = cited_numbers_of(tokens, shown_tokens);
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .flex()
                            .flex_col()
                            .gap_2p5()
                            .text_sm()
                            .line_height(relative(1.625)),
                    )
                    .children(paragraphs.into_iter().map(|paragraph| {
                        AnswerParagraph::new(paragraph.tokens, sources, card, lit)
                            .key(paragraph.start)
                            .shows_caret(paragraph.shows_caret)
                    })),
            )
            .child(SourcePills::new(sources, shown_numbers, lit))
            .child(CitationPopup::new(card))
    }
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
                .child(div().look(Look::new().sr_only()).child("Stopped"))
                .into_any_element();
        }
        let call_status = call_status_of(status);
        CallStatusMark::new().status(call_status).into_any_element()
    }
}

struct FoundRow {
    key: Key,
    source: AnswerSource,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(FoundRow);

impl FoundRow {
    #[track_caller]
    pub fn new(source: AnswerSource, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            source,
            presence,
            motion,
        }
    }
}

impl RenderOnce for FoundRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            source,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_6()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        CompanyMark::new()
                            .seed(source.site)
                            .size(CompanyMarkSize::Sm),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().truncate())
                            .child(source.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .hidden()
                                    .flex_shrink_0()
                                    .at_container(px(384.0), |look| look),
                            )
                            .child(source.site),
                    ),
            )
            .carried(presence)
    }
}

struct FoundList {
    key: Key,
    found: Vec<AnswerSource>,
    motion: PresenceMotion,
}

component!(FoundList);

impl FoundList {
    #[track_caller]
    pub fn new(found: Vec<AnswerSource>, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            found,
            motion,
        }
    }
}

impl RenderOnce for FoundList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { found, motion, .. } = self;

        let list = use_presence_list(
            window,
            cx,
            &found,
            |source: &AnswerSource| source.id,
            PresenceMode::Sync,
        );
        let rows = list.rows();
        div()
            .look(Look::new().flex().flex_col())
            .role(Role::List)
            .aria_label("Sources found")
            .children(
                rows.into_iter()
                    .map(|row| FoundRow::new(row.item, row.presence, motion).key(row.key)),
            )
    }
}

struct StepRow {
    key: Key,
    id: String,
    status: StepStatus,
    query: &'static str,
    found: Vec<AnswerSource>,
    cite_count: usize,
    motion: PresenceMotion,
}

component!(StepRow);

impl StepRow {
    #[track_caller]
    pub fn new(status: StepStatus, found: Vec<AnswerSource>, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            status,
            query: "",
            found,
            cite_count: 0,
            motion,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn query(mut self, query: &'static str) -> Self {
        self.query = query;
        self
    }

    pub fn cite_count(mut self, cite_count: usize) -> Self {
        self.cite_count = cite_count;
        self
    }
}

impl RenderOnce for StepRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id,
            status,
            query,
            found,
            cite_count,
            motion,
            ..
        } = self;

        let found_count = found.len();
        let label = step_label_of(&id, status, found_count, cite_count);
        let is_search = id == "search";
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
                            .swap_key(status.name())
                            .content(move || StepGlyph::new(status)),
                    )
                    .child(div().look(Look::new().min_w_0().truncate()).child(label)),
            )
            .when(is_search, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1().pl_6())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .truncate()
                                        .font_family(MONO)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(query),
                        )
                        .child(FoundList::new(found, motion)),
                )
            })
    }
}

struct AnswerSteps {
    key: Key,
    plan: Vec<PlanStep>,
    query: &'static str,
    found: Vec<AnswerSource>,
    cite_count: usize,
    stage: AnswerStage,
}

component!(AnswerSteps);

impl AnswerSteps {
    #[track_caller]
    pub fn new(plan: Vec<PlanStep>, found: Vec<AnswerSource>, stage: AnswerStage) -> Self {
        Self {
            key: Key::here(),
            plan,
            query: "",
            found,
            cite_count: 0,
            stage,
        }
    }

    pub fn query(mut self, query: &'static str) -> Self {
        self.query = query;
        self
    }

    pub fn cite_count(mut self, cite_count: usize) -> Self {
        self.cite_count = cite_count;
        self
    }
}

impl RenderOnce for AnswerSteps {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            plan,
            query,
            found,
            cite_count,
            stage,
            ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let panel_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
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
        let chevron = cn([steps_chevron_look(), chevron_turn]);
        div()
            .look(Look::new().container().flex().flex_col())
            .child(
                html::button()
                    .look(steps_button_look())
                    .aria_expanded(expanded == "true")
                    .on_click(move |_| is_open.toggle())
                    .child(
                        div()
                            .look(Look::new().min_w_0().truncate())
                            .child(WordRoll::new().words(words)),
                    )
                    .when(shows_clock, |parent| {
                        parent.child(
                            LiveDuration::new()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground.opacity(0.8))
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .item(span)
                                .is_running(is_looking),
                        )
                    })
                    .child(ChevronDownIcon::new().look(chevron)),
            )
            .child(
                Fold::new().open(open).id(panel_id).child(
                    div()
                        .look(Look::new().flex().flex_col().gap_2().pt_2().pb_1())
                        .role(Role::List)
                        .children(plan.iter().map(|step| {
                            StepRow::new(step.status, found.clone(), motion)
                                .key(step.id.clone())
                                .id(step.id.clone())
                                .query(query)
                                .cite_count(cite_count)
                        })),
                ),
            )
    }
}

struct ActionButton {
    key: Key,
    tooltip: &'static str,
    label: &'static str,
    pressed: Option<bool>,
    on_press: EventHandler<()>,
    children: Vec<AnyElement>,
}

component!(ActionButton);

impl ActionButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            tooltip: "",
            label: "",
            pressed: None,
            on_press: Callback::new(|_| {}),
            children: Vec::new(),
        }
    }

    pub fn tooltip(mut self, tooltip: &'static str) -> Self {
        self.tooltip = tooltip;
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_press(mut self, on_press: impl Fn(()) + 'static) -> Self {
        self.on_press = Callback::new(on_press);
        self
    }
}

impl ParentElement for ActionButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ActionButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tooltip,
            label,
            pressed,
            on_press,
            children,
            ..
        } = self;

        let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let looks = cn([look, action_button_look()]);
        let is_pressed = pressed.map(|is_pressed| is_pressed.to_string());
        Tooltip::new()
            .child(
                TooltipTrigger::new()
                    .look(looks)
                    .on_click(move |_| on_press.call(()))
                    .aria_label(label)
                    .aria_pressed(is_pressed.as_deref() == Some("true"))
                    .children(children),
            )
            .child(TooltipContent::new().child(tooltip))
    }
}

struct AnswerActions {
    key: Key,
    copy_text: String,
    feedback: Option<Feedback>,
    on_feedback: EventHandler<Option<Feedback>>,
    on_regenerate: EventHandler<()>,
    on_copied: EventHandler<()>,
}

component!(AnswerActions);

impl AnswerActions {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            copy_text: String::new(),
            feedback: None,
            on_feedback: Callback::new(|_| {}),
            on_regenerate: Callback::new(|_| {}),
            on_copied: Callback::new(|_| {}),
        }
    }

    pub fn copy_text(mut self, copy_text: impl Into<String>) -> Self {
        self.copy_text = copy_text.into();
        self
    }

    pub fn feedback(mut self, feedback: Feedback) -> Self {
        self.feedback = Some(feedback);
        self
    }

    pub fn on_feedback(mut self, on_feedback: impl Fn(Option<Feedback>) + 'static) -> Self {
        self.on_feedback = Callback::new(on_feedback);
        self
    }

    pub fn on_regenerate(mut self, on_regenerate: impl Fn(()) + 'static) -> Self {
        self.on_regenerate = Callback::new(on_regenerate);
        self
    }

    pub fn on_copied(mut self, on_copied: impl Fn(()) + 'static) -> Self {
        self.on_copied = Callback::new(on_copied);
        self
    }
}

impl RenderOnce for AnswerActions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            copy_text,
            feedback,
            on_feedback,
            on_regenerate,
            on_copied,
            ..
        } = self;

        let is_good = feedback == Some(Feedback::Good);
        let is_bad = feedback == Some(Feedback::Bad);
        let next_good = toggled_feedback(feedback, Feedback::Good);
        let next_bad = toggled_feedback(feedback, Feedback::Bad);
        MessageActions::new()
            .look(Look::new().ml_neg_1p5())
            .child(
                CopyAction::new()
                    .text(copy_text)
                    .label("Copy the answer")
                    .tooltip("Copy")
                    .on_copied(move |event| on_copied.call(event)),
            )
            .child(
                ActionButton::new()
                    .tooltip("Regenerate")
                    .label("Regenerate the answer")
                    .on_press(move |event| on_regenerate.call(event))
                    .child(RefreshCwIcon::new().look(Look::new().size_3p5())),
            )
            .child(
                ActionButton::new()
                    .tooltip("Good answer")
                    .label("Good answer")
                    .pressed(is_good)
                    .on_press({
                        let on_feedback = on_feedback.clone();
                        move |()| on_feedback.call(next_good)
                    })
                    .child(ThumbsUpIcon::new().look(Look::new().size_3p5())),
            )
            .child(
                ActionButton::new()
                    .tooltip("Bad answer")
                    .label("Bad answer")
                    .pressed(is_bad)
                    .on_press(move |()| on_feedback.call(next_bad))
                    .child(ThumbsDownIcon::new().look(Look::new().size_3p5())),
            )
    }
}

struct QuestionBubble {
    key: Key,
    question: String,
}

component!(QuestionBubble);

impl QuestionBubble {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            question: String::new(),
        }
    }

    pub fn question(mut self, question: impl Into<String>) -> Self {
        self.question = question.into();
        self
    }
}

impl RenderOnce for QuestionBubble {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { question, .. } = self;

        div()
            .look(Look::new().flex().justify_end())
            .child(div().look(bubble_look()).child(question))
    }
}

struct TurnBody {
    key: Key,
    turn: Turn,
    run: RunSnapshot,
    feedback: Option<Feedback>,
    on_feedback: EventHandler<Option<Feedback>>,
    on_regenerate: EventHandler<()>,
    on_copied: EventHandler<()>,
}

roots!(TurnBody);

impl TurnBody {
    #[track_caller]
    pub fn new(turn: Turn, run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            turn,
            run,
            feedback: None,
            on_feedback: Callback::new(|_| {}),
            on_regenerate: Callback::new(|_| {}),
            on_copied: Callback::new(|_| {}),
        }
    }

    pub fn feedback(mut self, feedback: Feedback) -> Self {
        self.feedback = Some(feedback);
        self
    }

    pub fn on_feedback(mut self, on_feedback: impl Fn(Option<Feedback>) + 'static) -> Self {
        self.on_feedback = Callback::new(on_feedback);
        self
    }

    pub fn on_regenerate(mut self, on_regenerate: impl Fn(()) + 'static) -> Self {
        self.on_regenerate = Callback::new(on_regenerate);
        self
    }

    pub fn on_copied(mut self, on_copied: impl Fn(()) + 'static) -> Self {
        self.on_copied = Callback::new(on_copied);
        self
    }
}

impl RenderRoots for TurnBody {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            turn,
            run,
            feedback,
            on_feedback,
            on_regenerate,
            on_copied,
            ..
        } = self;

        let answer = answer_of(turn.answer_id);
        let tokens = tokens_for(turn.answer_id);
        let cited = cited_for(turn.answer_id);
        let cite_count = cited.len();
        let copy_text = copy_text_of(tokens, cited);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let stage = stage_of(&run);
        let found = found_of(answer, run.calls.len());
        let is_done = stage == AnswerStage::Done;
        let shown_tokens = finished_count_of(is_done, tokens.len(), &run);
        let has_answer_text = shown_tokens > 0;
        let is_writing = stage == AnswerStage::Writing;
        let is_settled = is_settled_stage(stage);
        let actions = use_presence(window, cx, is_settled, motion);
        Roots::new()
            .child(QuestionBubble::new().question(turn.question.clone()))
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2p5())
                    .child(LabTile::new(LabId::Anthropic).look(Look::new().mt_1()))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_2())
                            .child(
                                AnswerSteps::new(run.plan, found, stage)
                                    .query(answer.query)
                                    .cite_count(cite_count),
                            )
                            .child(AnimatedSize::new().when(has_answer_text, |parent| {
                                parent.child(
                                    CitedAnswer::new(tokens, cited)
                                        .shown_tokens(shown_tokens)
                                        .is_streaming(is_writing),
                                )
                            }))
                            .when(actions.is_mounted(), |parent| {
                                parent.child(
                                    div()
                                        .look(cn([Look::new().overflow_hidden(), actions.look()]))
                                        .child(
                                            AnswerActions::new()
                                                .copy_text(copy_text)
                                                .when_some(feedback, |parent, feedback| {
                                                    parent.feedback(feedback)
                                                })
                                                .on_feedback(move |event| on_feedback.call(event))
                                                .on_regenerate(move |event| {
                                                    on_regenerate.call(event)
                                                })
                                                .on_copied(move |event| on_copied.call(event)),
                                        )
                                        .carried(actions),
                                )
                            }),
                    ),
            )
    }
}

struct TurnRow {
    key: Key,
    item: TurnItem,
    presence: PresenceRow,
    on_feedback: EventHandler<Option<Feedback>>,
    on_regenerate: EventHandler<()>,
    on_copied: EventHandler<()>,
}

component!(TurnRow);

impl TurnRow {
    #[track_caller]
    pub fn new(item: TurnItem, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            item,
            presence,
            on_feedback: Callback::new(|_| {}),
            on_regenerate: Callback::new(|_| {}),
            on_copied: Callback::new(|_| {}),
        }
    }

    pub fn on_feedback(mut self, on_feedback: impl Fn(Option<Feedback>) + 'static) -> Self {
        self.on_feedback = Callback::new(on_feedback);
        self
    }

    pub fn on_regenerate(mut self, on_regenerate: impl Fn(()) + 'static) -> Self {
        self.on_regenerate = Callback::new(on_regenerate);
        self
    }

    pub fn on_copied(mut self, on_copied: impl Fn(()) + 'static) -> Self {
        self.on_copied = Callback::new(on_copied);
        self
    }
}

impl RenderOnce for TurnRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            presence,
            on_feedback,
            on_regenerate,
            on_copied,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, TURN_FADE);
        let TurnItem {
            turn,
            run,
            feedback,
        } = item;
        div()
            .look(cn([Look::new().flex().flex_col().gap_3(), presence.look()]))
            .children(
                TurnBody::new(turn, run)
                    .when_some(feedback, |parent, feedback| parent.feedback(feedback))
                    .on_feedback(move |event| on_feedback.call(event))
                    .on_regenerate(move |event| on_regenerate.call(event))
                    .on_copied(move |event| on_copied.call(event))
                    .roots(window, cx),
            )
            .carried(presence)
    }
}

struct EarlierTurn {
    key: Key,
    record: TurnRecord,
}

component!(EarlierTurn);

impl EarlierTurn {
    #[track_caller]
    pub fn new(record: TurnRecord) -> Self {
        Self {
            key: Key::here(),
            record,
        }
    }
}

impl RenderOnce for EarlierTurn {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { record, .. } = self;

        let is_open = use_signal(window, cx, || false);
        let panel_id = use_id(window, cx);
        let tokens = tokens_for(record.answer_id);
        let sources = cited_for(record.answer_id);
        let is_stopped = record.stage == AnswerStage::Stopped;
        let has_text = record.shown_tokens > 0;
        let summary = earlier_summary_of(is_stopped, sources.len());
        let open = is_open();
        let expanded = open.to_string();
        let chevron_turn = chevron_turn_of(open);
        let chevron = cn([earlier_chevron_look(), chevron_turn]);
        div()
            .look(Look::new().flex().flex_col())
            .child(
                html::button()
                    .look(earlier_button_look())
                    .aria_expanded(expanded == "true")
                    .on_click(move |_| is_open.toggle())
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child(record.question.clone()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(summary),
                    )
                    .child(ChevronDownIcon::new().look(chevron)),
            )
            .child(
                Fold::new().open(open).id(panel_id).child(
                    div()
                        .look(Look::new().flex().flex_col().gap_3().px_2().pt_2().pb_3())
                        .child(QuestionBubble::new().question(record.question.clone()))
                        .when(has_text, |parent| {
                            parent.child(
                                CitedAnswer::new(tokens, sources)
                                    .shown_tokens(record.shown_tokens)
                                    .is_streaming(false),
                            )
                        })
                        .when(!has_text, |parent| {
                            parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child("Stopped before the answer started"),
                            )
                        }),
                ),
            )
    }
}

struct EarlierRow {
    key: Key,
    record: TurnRecord,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(EarlierRow);

impl EarlierRow {
    #[track_caller]
    pub fn new(record: TurnRecord, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            record,
            presence,
            motion,
        }
    }
}

impl RenderOnce for EarlierRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            record,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(EarlierTurn::new(record))
            .carried(presence)
    }
}

struct FollowUpsRow {
    key: Key,
    item: FollowUps,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_filling: bool,
    on_pick: EventHandler<&'static str>,
}

component!(FollowUpsRow);

impl FollowUpsRow {
    #[track_caller]
    pub fn new(item: FollowUps, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            item,
            presence,
            motion,
            is_filling: false,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn is_filling(mut self, is_filling: bool) -> Self {
        self.is_filling = is_filling;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(&'static str) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for FollowUpsRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            presence,
            motion,
            is_filling,
            on_pick,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let questions = questions_of(&item.ids);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Ask next"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().gap_1p5())
                            .role(Role::List)
                            .children(questions.into_iter().map(|question| {
                                div().id(question).look(Look::new().max_w_full()).child(
                                    Button::new()
                                        .look(Look::new().max_w_full())
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .disabled(is_filling)
                                        .on_click({
                                            let on_pick = on_pick.clone();
                                            let question = question;
                                            move |_| on_pick.call(question)
                                        })
                                        .child(div().look(Look::new().truncate()).child(question)),
                                )
                            })),
                    ),
            )
            .carried(presence)
    }
}

struct Composer {
    key: Key,
    draft: String,
    is_answering: bool,
    is_filling: bool,
    on_draft_change: EventHandler<String>,
    on_send: EventHandler<()>,
    on_stop: EventHandler<()>,
}

component!(Composer);

impl Composer {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            draft: String::new(),
            is_answering: false,
            is_filling: false,
            on_draft_change: Callback::new(|_| {}),
            on_send: Callback::new(|_| {}),
            on_stop: Callback::new(|_| {}),
        }
    }

    pub fn draft(mut self, draft: impl Into<String>) -> Self {
        self.draft = draft.into();
        self
    }

    pub fn is_answering(mut self, is_answering: bool) -> Self {
        self.is_answering = is_answering;
        self
    }

    pub fn is_filling(mut self, is_filling: bool) -> Self {
        self.is_filling = is_filling;
        self
    }

    pub fn on_draft_change(mut self, on_draft_change: impl Fn(String) + 'static) -> Self {
        self.on_draft_change = Callback::new(on_draft_change);
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(()) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }

    pub fn on_stop(mut self, on_stop: impl Fn(()) + 'static) -> Self {
        self.on_stop = Callback::new(on_stop);
        self
    }
}

impl RenderOnce for Composer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            draft,
            is_answering,
            is_filling,
            on_draft_change,
            on_send,
            on_stop,
            ..
        } = self;

        let has_text = !draft.trim().is_empty();
        let can_send = has_text && !is_filling;
        let can_press = is_answering || can_send;
        let is_disabled = !can_press;
        let key_label = composer_key_label_of(is_answering);
        let glyph_key = is_answering.to_string();
        let is_read_only = is_filling.then_some(true);
        let handle_keys = {
            let is_answering = is_answering.clone();
            let on_send = on_send.clone();
            move |event: KeyDownEvent| {
                if !is_send_key(&event) {
                    return;
                }
                prevent_default();
                if is_answering {
                    return;
                }
                on_send.call(());
            }
        };
        let press = {
            let is_answering = is_answering.clone();
            move |_: ClickEvent| {
                if is_answering {
                    on_stop.call(());
                    return;
                }
                on_send.call(());
            }
        };
        div()
            .look(composer_look())
            .child(
                Textarea::new()
                    .look(composer_field_look())
                    .rows(1)
                    .value(draft)
                    .on_value_change(move |event| on_draft_change.call(event))
                    .on_key_down(handle_keys)
                    .readonly(is_read_only.is_some())
                    .aria_label("Ask a follow-up")
                    .placeholder("Ask a follow-up"),
            )
            .child(
                Button::new()
                    .size(ButtonSize::Icon)
                    .aria_label(key_label)
                    .disabled(is_disabled)
                    .on_click(press)
                    .child(Swap::new().swap_key(glyph_key).content(move || {
                        Roots::new()
                            .when(is_answering, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .size_2p5()
                                                .rounded(px(2.0))
                                                .using(|look, vars| look.bg(vars.current())),
                                        )
                                        .data("aria-hidden", true),
                                )
                            })
                            .when(!is_answering, |parent| parent.child(ArrowUpIcon::new()))
                    })),
            )
    }
}

pub struct Answer01 {
    key: Key,
}

component!(Answer01);
ndekoui_gpui::default_new!(Answer01);

#[allow(dead_code)]
impl Answer01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Answer01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let turn = use_signal(window, cx, first_turn);
        let earlier = use_signal(window, cx, Vec::<TurnRecord>::new);
        let asked = use_signal(window, cx, || vec![AnswerId::PalletFee]);
        let is_stopped = use_signal(window, cx, || false);
        let draft = use_signal(window, cx, String::new);
        let is_filling = use_signal(window, cx, || false);
        let feedback = use_signal(window, cx, || None::<Feedback>);
        let notice = use_signal(window, cx, String::new);
        let turn_count = use_signal(window, cx, || 1_usize);
        let view_options = InViewOptions {
            amount: IN_VIEW_SHARE,
            ..InViewOptions::default()
        };
        let view = use_in_view_within(window, cx, view_options);
        let kept = use_kept_height(window, cx);
        let timeouts = use_timeouts(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let current = turn();
        let is_active = view.is_in_view() && !is_stopped();
        let runs = ANSWER_IDS.map(|id| {
            let is_current = current.answer_id == id;
            let options = RunScriptOptions {
                is_active: is_active && is_current,
                ..RunScriptOptions::new(idle_run())
            };
            use_run_script(window, cx, script_of(id), options)
        });
        let restarts = runs.each_ref().map(|run| run.restart.clone());
        let current_index = current.answer_id.index();
        let snapshot = runs[current_index].snapshot.clone();
        let stores = runs.map(|run| run.store);
        let stage = stage_of(&snapshot);
        let is_answering = !is_settled_stage(stage);
        let said = notice();
        let announcement = announcement_of(stage, &said);
        let ask_stores = stores.clone();
        let ask = use_callback(window, cx, {
            let asked = asked.clone();
            let draft = draft.clone();
            let earlier = earlier.clone();
            let feedback = feedback.clone();
            let is_stopped = is_stopped.clone();
            let notice = notice.clone();
            let restarts = restarts.clone();
            let turn = turn.clone();
            move |question: String| {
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
            }
        });
        let fill_and_ask = {
            let ask = ask.clone();
            let draft = draft.clone();
            let is_filling = is_filling.clone();
            move |question: &'static str| {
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
                    let type_word = {
                        let draft = draft.clone();
                        move || {
                            let typed = draft();
                            let next = append_word(&typed, &word);
                            draft.set(next);
                        }
                    };
                    timeouts.schedule(type_word, delay);
                }
                let typing_time = (word_count + 1) * FILL_WORD_MS;
                let send_at = typing_time + SEND_PAUSE_MS;
                let send = {
                    let ask = ask.clone();
                    let is_filling = is_filling.clone();
                    move || {
                        is_filling.set(false);
                        ask.call(question.to_string());
                    }
                };
                timeouts.schedule(send, send_at);
            }
        };
        let send = {
            let draft = draft.clone();
            let is_answering = is_answering.clone();
            move |()| {
                if is_answering {
                    return;
                }
                let question = draft();
                ask.call(question);
            }
        };
        let stop = {
            let is_stopped = is_stopped.clone();
            let turn = turn.clone();
            move |()| {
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
            }
        };
        let regenerate = {
            let feedback = feedback.clone();
            let notice = notice.clone();
            move |()| {
                is_stopped.set(false);
                feedback.set(None);
                notice.set(String::new());
                let current_turn = turn();
                let index = current_turn.answer_id.index();
                restarts[index].call(());
            }
        };
        let change_feedback = {
            let feedback = feedback.clone();
            let notice = notice.clone();
            move |next: Option<Feedback>| {
                feedback.set(next);
                let said = feedback_notice_of(next);
                notice.set(said.to_string());
            }
        };
        let copied = move |()| notice.set("Answer copied".to_string());
        let change_draft = {
            let draft = draft.clone();
            move |text: String| draft.set(text)
        };

        let earlier_records = earlier();
        let has_earlier = !earlier_records.is_empty();
        let earlier_list = use_presence_list(
            window,
            cx,
            &earlier_records,
            record_key_of,
            PresenceMode::Sync,
        );
        let earlier_rows = earlier_list.rows();
        let turn_item = TurnItem {
            turn: current.clone(),
            run: snapshot,
            feedback: feedback(),
        };
        let turn_list = use_swap(window, cx, &turn_item, turn_key_of);
        let turn_rows = turn_list.rows();
        let is_done = stage == AnswerStage::Done;
        let asked_ids = asked();
        let follow_up_ids = follow_up_ids_of(current.answer_id, &asked_ids);
        let has_follow_ups = !follow_up_ids.is_empty();
        let shows_follow_ups = is_done && has_follow_ups;
        let follow_up_key = format!("follow-ups-{}", current.id);
        let follow_up_items = follow_up_items_of(shows_follow_ups, follow_up_key, follow_up_ids);
        let follow_up_list = use_presence_list(
            window,
            cx,
            &follow_up_items,
            follow_ups_key_of,
            PresenceMode::Sync,
        );
        let follow_up_rows = follow_up_list.rows();
        let filling = is_filling();
        let draft_text = draft();

        div()
            .look(cn([root_look(), Look::new().min_h(kept.min_height())]))
            .when(has_earlier, |parent| {
                parent.child(
                    div()
                        .look(Look::new().mx_neg_2().flex().flex_col())
                        .role(Role::List)
                        .aria_label("Earlier questions")
                        .children(earlier_rows.into_iter().map(|row| {
                            EarlierRow::new(row.item, row.presence, motion).key(row.key.clone())
                        })),
                )
            })
            .child(
                div()
                    .look(Look::new().relative())
                    .children(turn_rows.into_iter().map(|row| {
                        TurnRow::new(row.item, row.presence)
                            .key(row.key.clone())
                            .on_feedback(change_feedback)
                            .on_regenerate(regenerate.clone())
                            .on_copied(copied)
                    })),
            )
            .children(follow_up_rows.into_iter().map(|row| {
                FollowUpsRow::new(row.item, row.presence, motion)
                    .key(row.key.clone())
                    .is_filling(filling)
                    .on_pick(fill_and_ask.clone())
            }))
            .child(
                Composer::new()
                    .draft(draft_text)
                    .is_answering(is_answering)
                    .is_filling(filling)
                    .on_draft_change(change_draft)
                    .on_send(send)
                    .on_stop(stop),
            )
            .child(LiveRegion::new().message(announcement))
            .child(view.probe())
            .child(kept.probe())
    }
}
