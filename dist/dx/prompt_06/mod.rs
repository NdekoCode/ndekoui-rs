use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowUpIcon, CheckIcon, RotateCcwIcon, XIcon};
use ndekoui_dioxus::motion::{
    EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopValue, PresenceMode, PresenceMotion, PresenceRow,
    Target, Transition, use_entering_presence_list, use_keyframe_loop, use_presence,
    use_row_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use self::parts::use_autosize::use_autosize;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::use_timeouts::{Timeouts, use_timeouts};
use crate::components::demonstration::{
    PRESS_LEAD_MS, hidden_if, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::motion_presets::EASE_OUT_STRONG;
use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_loader::{LoaderSize, TextLoader};
use crate::components::input::Input;
use crate::components::live_region::LiveRegion;

const QUICK_ASKS: [&str; 3] = ["Shorter", "Friendlier", "More direct"];

const ACCEPT_KEY: &str = "accept";

const START_OVER_KEY: &str = "start-over";

/// The tint is one flat colour drawn as an image, so it can grow over the
/// phrase from its first letter to its last, line after line.
const PHRASE_TINT: &str = "rounded-[3px] bg-no-repeat [background-image:linear-gradient(var(--tint),var(--tint))] [--tint:color-mix(in_oklab,var(--primary)_15%,transparent)] dark:[--tint:color-mix(in_oklab,var(--primary)_25%,transparent)] bg-[length:100%_100%] transition-[background-size] duration-300 ease-(--ease-out-strong) starting:bg-[length:0%_100%]";

/// The paragraph and its mirror share these metrics, so the phrase is
/// measured where it is drawn.
const MIRROR: &str = "px-1 py-0.5 text-sm leading-6 pointer-events-none absolute inset-0 break-words whitespace-pre-wrap text-transparent";

const FIELD: &str = "px-1 py-0.5 text-sm leading-6 focus-visible:ring-ring/25 relative block w-full resize-none overflow-hidden rounded-md bg-transparent outline-none focus-visible:ring-[3px]";

const STILL_TEXT: &str = "px-1 py-0.5 text-sm leading-6 break-words whitespace-pre-wrap";

const REMOVED_WORD: &str = "text-destructive-ink/60 decoration-destructive-ink/60 line-through transition-[color,text-decoration-color] duration-300 starting:text-foreground starting:decoration-transparent";

const ADDED_WORD: &str =
    "inline-block text-primary-ink decoration-primary-ink/50 underline underline-offset-[3px]";

const SETTLED_WORDS: &str = "text-foreground starting:text-primary-ink starting:decoration-primary-ink/50 underline decoration-transparent underline-offset-[3px] transition-[color,text-decoration-color] duration-700 ease-(--ease-out-strong)";

const BAR: &str = "surface-raised absolute z-20 w-[19rem] max-w-full rounded-xl p-1.5 outline-none";

const ACCEPT_FADE_MS: u64 = 160;

const SETTLE_MS: u64 = 700;

const WORD_STAGGER_S: f64 = 0.06;

const THINKING_MS: u64 = 900;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const WORD_ARRIVAL: Transition = Transition::tween(0.22, EASE_OUT_STRONG);

const BAR_RISE: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

/// A tween given only its length takes motion's default ease.
const BAR_LEAVE: Transition = Transition::tween(0.1, EASE_IN_OUT);

const BAR_FADE_IN: Transition = Transition::tween(0.15, EASE_IN_OUT);

const REMOVED_FADE: Transition = Transition::tween(0.15, EASE_IN_OUT);

/// In a demonstration the bar waits for the tint to cross the phrase, so
/// the two read as one after the other.
const SWEEP_DELAY_S: f64 = 0.24;

const PULSE_TIMING: LoopTiming = LoopTiming {
    duration: 1.2,
    ease: EASE_IN_OUT,
    delay: 0.0,
};

const LETTER: &str = "Hi Dana,\n\nI just wanted to reach out because we were wondering if it might be possible to get a credit for the October order, since a few of the lines seem to have been billed above the price we agreed on. Please let us know at your earliest convenience.";

/// A stretch of the text, in characters.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Range {
    start: usize,
    end: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Idle,
    Rewriting,
    Review,
    Accepting,
    Settling,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum DiffKind {
    Same,
    Removed,
    Added,
}

#[derive(Clone, Debug, PartialEq)]
struct DiffPart {
    kind: DiffKind,
    word: String,
}

/// A suggestion already on screen: the phrase, how it was asked and what
/// came back.
#[derive(Clone, Copy, PartialEq)]
struct RewriteReview {
    start: usize,
    end: usize,
    instruction: &'static str,
    proposal: &'static str,
}

struct RewriteRequest {
    phrase: String,
    instruction: String,
    /// 1 for the first take, then one more for each Try again.
    attempt: usize,
}

/// The text around the selection, and the selection itself.
#[derive(Clone, Debug, Default, PartialEq)]
struct Pieces {
    before: String,
    phrase: String,
    after: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct BarPlace {
    left: f64,
    top: f64,
}

/// The byte where the character numbered `index` starts, or the end.
fn byte_at(text: &str, index: usize) -> usize {
    let found = text.char_indices().nth(index);
    found.map_or(text.len(), |(byte, _)| byte)
}

/// The characters from `start` to `end`, or nothing when they cross.
fn slice_chars(text: &str, start: usize, end: usize) -> &str {
    let from = byte_at(text, start);
    let to = byte_at(text, end);
    let slice = text.get(from..to);
    slice.unwrap_or_default()
}

/// The character a textarea's offset, counted in UTF-16 units, lands on.
fn char_index_of(text: &str, offset: u32) -> usize {
    let wanted = offset as usize;
    let mut units = 0;
    for (index, character) in text.chars().enumerate() {
        if units >= wanted {
            return index;
        }
        units += character.len_utf16();
    }
    text.chars().count()
}

/// The UTF-16 offset of the character numbered `index`, as a textarea
/// counts it.
fn offset_of(text: &str, index: usize) -> u32 {
    let before = text.chars().take(index);
    let units: usize = before.map(char::len_utf16).sum();
    u32::try_from(units).unwrap_or(u32::MAX)
}

/// The character where `part` first starts in `text`.
fn char_start_of(text: &str, part: &str) -> Option<usize> {
    let byte = text.find(part)?;
    let head = text.get(..byte)?;
    let start = head.chars().count();
    Some(start)
}

fn is_word_character(character: char) -> bool {
    let is_letter = character.is_alphabetic();
    let is_number = character.is_numeric();
    let is_joiner = matches!(character, '\'' | '’' | '-');
    is_letter || is_number || is_joiner
}

fn is_space_at(characters: &[char], index: usize) -> bool {
    let character = characters.get(index);
    character.is_some_and(|found| found.is_whitespace())
}

fn is_word_at(characters: &[char], index: usize) -> bool {
    let character = characters.get(index);
    character.is_some_and(|found| is_word_character(*found))
}

/// A selection grown to whole words and trimmed of spaces, so a rewrite
/// never cuts a word in half.
fn phrase_range_of(text: &str, start: usize, end: usize) -> Option<Range> {
    let characters: Vec<char> = text.chars().collect();
    let length = characters.len();
    let mut from = start.min(length);
    let mut to = end.min(length);
    while from < to && is_space_at(&characters, from) {
        from += 1;
    }
    while to > from && is_space_at(&characters, to - 1) {
        to -= 1;
    }
    if from >= to {
        return None;
    }
    while from > 0 && is_word_at(&characters, from - 1) {
        from -= 1;
    }
    while to < length && is_word_at(&characters, to) {
        to += 1;
    }
    Some(Range {
        start: from,
        end: to,
    })
}

fn pieces_of(text: &str, range: Option<Range>) -> Pieces {
    let Some(range) = range else {
        return Pieces {
            before: text.to_string(),
            ..Pieces::default()
        };
    };
    let before = slice_chars(text, 0, range.start);
    let phrase = slice_chars(text, range.start, range.end);
    let after = slice_chars(text, range.end, usize::MAX);
    Pieces {
        before: before.to_string(),
        phrase: phrase.to_string(),
        after: after.to_string(),
    }
}

fn words_in(text: &str) -> Vec<&str> {
    text.split_whitespace().collect()
}

fn lcs_table(old_words: &[&str], new_words: &[&str]) -> Vec<Vec<usize>> {
    let row_count = old_words.len() + 1;
    let column_count = new_words.len() + 1;
    let mut table = vec![vec![0; column_count]; row_count];
    for row in (0..old_words.len()).rev() {
        for column in (0..new_words.len()).rev() {
            let is_same = old_words[row] == new_words[column];
            if is_same {
                table[row][column] = table[row + 1][column + 1] + 1;
                continue;
            }
            let skip_old = table[row + 1][column];
            let skip_new = table[row][column + 1];
            table[row][column] = skip_old.max(skip_new);
        }
    }
    table
}

fn part_of(kind: DiffKind, word: &str) -> DiffPart {
    DiffPart {
        kind,
        word: word.to_string(),
    }
}

/// Word by word: what stays, what goes and what arrives, removals before
/// their replacement.
fn diff_words(old_text: &str, new_text: &str) -> Vec<DiffPart> {
    let old_words = words_in(old_text);
    let new_words = words_in(new_text);
    let table = lcs_table(&old_words, &new_words);
    let mut parts = Vec::new();
    let mut row = 0;
    let mut column = 0;
    while row < old_words.len() && column < new_words.len() {
        let is_same = old_words[row] == new_words[column];
        if is_same {
            parts.push(part_of(DiffKind::Same, old_words[row]));
            row += 1;
            column += 1;
            continue;
        }
        let keeps_more_by_skipping_old = table[row + 1][column] >= table[row][column + 1];
        if keeps_more_by_skipping_old {
            parts.push(part_of(DiffKind::Removed, old_words[row]));
            row += 1;
            continue;
        }
        parts.push(part_of(DiffKind::Added, new_words[column]));
        column += 1;
    }
    for word in &old_words[row..] {
        parts.push(part_of(DiffKind::Removed, word));
    }
    for word in &new_words[column..] {
        parts.push(part_of(DiffKind::Added, word));
    }
    parts
}

/// How long an added word waits: one stagger for each word added before
/// it.
fn arrival_delay_of(parts: &[DiffPart], index: usize) -> f64 {
    let earlier = parts.iter().take(index);
    let added = earlier.filter(|part| part.kind == DiffKind::Added).count();
    added as f64 * WORD_STAGGER_S
}

fn space_before(index: usize) -> Option<&'static str> {
    if index == 0 {
        return None;
    }
    Some(" ")
}

fn rise_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 0.0;
    }
    3.0
}

fn arrival_motion_of(should_reduce_motion: bool, delay: f64) -> PresenceMotion {
    let initial = Target {
        opacity: Some(0.0),
        y: Some(rise_of(should_reduce_motion)),
        ..Target::NONE
    };
    PresenceMotion {
        initial,
        animate: Target {
            opacity: Some(1.0),
            y: Some(0.0),
            ..Target::NONE
        },
        exit: initial,
        transition: WORD_ARRIVAL,
        delay,
        exit_transition: WORD_ARRIVAL,
        exit_delay: 0.0,
    }
}

/// A removed word fades out while the change is accepted.
fn removed_style_of(is_accepting: bool) -> String {
    if !is_accepting {
        return "opacity:1".to_string();
    }
    let timing = REMOVED_FADE.css_timing();
    let fade = timing.transition("opacity");
    format!("opacity:0;transition:{fade}")
}

fn bar_motion_of(should_reduce_motion: bool, is_demonstrated: bool) -> PresenceMotion {
    if should_reduce_motion {
        return PresenceMotion {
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
            transition: BAR_FADE_IN,
            delay: 0.0,
            exit_transition: BAR_LEAVE,
            exit_delay: 0.0,
        };
    }
    PresenceMotion {
        initial: Target {
            opacity: Some(0.0),
            y: Some(6.0),
            scale: Some(0.97),
            ..Target::NONE
        },
        animate: Target {
            opacity: Some(1.0),
            y: Some(0.0),
            scale: Some(1.0),
            ..Target::NONE
        },
        exit: Target {
            opacity: Some(0.0),
            scale: Some(0.97),
            ..Target::NONE
        },
        transition: BAR_RISE,
        delay: sweep_delay_of(is_demonstrated),
        exit_transition: BAR_LEAVE,
        exit_delay: 0.0,
    }
}

fn sweep_delay_of(is_demonstrated: bool) -> f64 {
    if is_demonstrated {
        return SWEEP_DELAY_S;
    }
    0.0
}

/// The bar's look, then the place it takes over the phrase once measured.
fn bar_style_of(look: String, place: Option<BarPlace>) -> String {
    let Some(place) = place else {
        return look;
    };
    let left = place.left;
    let top = place.top;
    format!("{look};left:{left}px;top:{top}px")
}

fn pulse_of(is_rewriting: bool) -> KeyframeLoop {
    if !is_rewriting {
        return KeyframeLoop::still();
    }
    let opacity = LoopValue::Opacity(vec![1.0, 0.45, 1.0]);
    KeyframeLoop::new(&[opacity], PULSE_TIMING)
}

fn announcement_of(mode: Mode, proposal: &str, is_unchanged: bool) -> String {
    match mode {
        Mode::Rewriting => "Rewriting the phrase".to_string(),
        Mode::Review => review_announcement_of(proposal, is_unchanged),
        Mode::Settling => "Rewrite accepted".to_string(),
        Mode::Idle | Mode::Accepting => String::new(),
    }
}

fn review_announcement_of(proposal: &str, is_unchanged: bool) -> String {
    if is_unchanged {
        return "No change suggested. Try again or discard".to_string();
    }
    format!("Suggested: {proposal}. Tab accepts, Escape discards")
}

/// `aria-hidden` as React writes it: `"true"`, or no attribute.
fn hidden_text_of(is_demonstrated: bool) -> Option<String> {
    let is_hidden = hidden_if(is_demonstrated);
    is_hidden.map(|hidden| hidden.to_string())
}

fn shows_change_in(mode: Mode) -> bool {
    matches!(mode, Mode::Review | Mode::Accepting)
}

fn shows_textarea_in(mode: Mode) -> bool {
    let shows_change = shows_change_in(mode);
    let is_settling = mode == Mode::Settling;
    !shows_change && !is_settling
}

#[derive(Clone, Copy, PartialEq)]
enum RewriteKind {
    Shorter,
    Friendlier,
    Direct,
    Formal,
}

struct KindWords {
    kind: RewriteKind,
    words: &'static [&'static str],
}

const KIND_WORDS: [KindWords; 4] = [
    KindWords {
        kind: RewriteKind::Shorter,
        words: &["short", "brief", "concise", "trim", "tight"],
    },
    KindWords {
        kind: RewriteKind::Friendlier,
        words: &["friend", "warm", "kind", "polite", "soft", "nice"],
    },
    KindWords {
        kind: RewriteKind::Formal,
        words: &["formal", "professional"],
    },
    KindWords {
        kind: RewriteKind::Direct,
        words: &["direct", "clear", "firm", "plain", "assertive", "blunt"],
    },
];

fn mentions_any(text: &str, words: &[&str]) -> bool {
    words.iter().any(|word| text.contains(word))
}

fn kind_of(instruction: &str) -> RewriteKind {
    let lowered = instruction.to_lowercase();
    let found = KIND_WORDS
        .iter()
        .find(|entry| mentions_any(&lowered, entry.words));
    found.map_or(RewriteKind::Direct, |entry| entry.kind)
}

/// Hand-written takes for the phrases of the demo letter; any other phrase
/// falls back on the rules below.
struct PreparedRewrite {
    phrase: &'static str,
    shorter: [&'static str; 2],
    friendlier: [&'static str; 2],
    direct: [&'static str; 2],
    formal: [&'static str; 2],
}

const OPENING: PreparedRewrite = PreparedRewrite {
    phrase: "I just wanted to reach out because we were wondering if it might be possible to get a credit for the October order",
    shorter: [
        "Could we get a credit for the October order",
        "We would like a credit for the October order",
    ],
    friendlier: [
        "I hope you are well. We would love to ask whether a credit for the October order is possible",
        "Hope all is well. Would a credit for the October order be possible",
    ],
    direct: [
        "Please issue a credit for the October order",
        "We need a credit for the October order",
    ],
    formal: [
        "We are writing to request a credit for the October order",
        "We kindly request a credit for the October order",
    ],
};

const REASON: PreparedRewrite = PreparedRewrite {
    phrase: "since a few of the lines seem to have been billed above the price we agreed on",
    shorter: [
        "since some lines were billed above our agreed price",
        "as some lines exceed the agreed price",
    ],
    friendlier: [
        "since a few lines look like they were billed a little above the price we agreed on",
        "because a few lines seem to have slipped above our agreed price",
    ],
    direct: [
        "because several lines were billed above the agreed price",
        "because lines 4, 7 and 9 exceed the agreed price",
    ],
    formal: [
        "as several lines were invoiced above the agreed price",
        "given that several lines exceed the contracted price",
    ],
};

const CLOSING: PreparedRewrite = PreparedRewrite {
    phrase: "Please let us know at your earliest convenience",
    shorter: ["Please reply soon", "Let us know soon"],
    friendlier: [
        "Let us know whenever you get a chance, thank you",
        "Thanks so much for looking into it",
    ],
    direct: [
        "Please reply by Friday",
        "Please confirm the credit by Friday",
    ],
    formal: [
        "We look forward to your reply",
        "We would appreciate your prompt reply",
    ],
};

const PREPARED: [&PreparedRewrite; 3] = [&OPENING, &REASON, &CLOSING];

fn takes_of(entry: &PreparedRewrite, kind: RewriteKind) -> [&'static str; 2] {
    match kind {
        RewriteKind::Shorter => entry.shorter,
        RewriteKind::Friendlier => entry.friendlier,
        RewriteKind::Direct => entry.direct,
        RewriteKind::Formal => entry.formal,
    }
}

/// What may follow the words of a rule: a word boundary, one space, or any
/// run of spaces.
#[derive(Clone, Copy)]
enum Tail {
    Boundary,
    Space,
    Spaces,
}

#[derive(Clone, Copy)]
enum Case {
    Exact,
    Any,
}

/// A rule of the fallback rewrite, as a RegExp that starts on a word
/// boundary: the first of `options` found there, then its tail, becomes
/// `replacement`, everywhere in the text.
#[derive(Clone, Copy)]
struct Rule {
    options: &'static [&'static str],
    tail: Tail,
    case: Case,
    replacement: &'static str,
}

const fn rule(
    options: &'static [&'static str],
    tail: Tail,
    case: Case,
    replacement: &'static str,
) -> Rule {
    Rule {
        options,
        tail,
        case,
        replacement,
    }
}

const SHORTER_RULES: [Rule; 7] = [
    rule(
        &["I just wanted to reach out because"],
        Tail::Spaces,
        Case::Any,
        "",
    ),
    rule(
        &["we were wondering if it might be possible to"],
        Tail::Boundary,
        Case::Any,
        "could we",
    ),
    rule(
        &["at your earliest convenience"],
        Tail::Boundary,
        Case::Any,
        "soon",
    ),
    rule(&["seem to have been"], Tail::Boundary, Case::Any, "were"),
    rule(&["a few of the"], Tail::Boundary, Case::Any, "some"),
    rule(&["in order to"], Tail::Boundary, Case::Any, "to"),
    rule(
        &["just", "really", "very", "actually", "basically", "quite"],
        Tail::Space,
        Case::Any,
        "",
    ),
];

const FRIENDLIER_RULES: [Rule; 4] = [
    rule(
        &["Please let us know"],
        Tail::Boundary,
        Case::Exact,
        "Could you let us know",
    ),
    rule(
        &["at your earliest convenience"],
        Tail::Boundary,
        Case::Any,
        "whenever you get a chance",
    ),
    rule(
        &["we were wondering if"],
        Tail::Boundary,
        Case::Any,
        "we would love to know if",
    ),
    rule(
        &["billed above"],
        Tail::Boundary,
        Case::Any,
        "billed a little above",
    ),
];

const DIRECT_RULES: [Rule; 6] = [
    rule(
        &["I just wanted to reach out because"],
        Tail::Spaces,
        Case::Any,
        "",
    ),
    rule(
        &["we were wondering if it might be possible to get"],
        Tail::Boundary,
        Case::Any,
        "please issue",
    ),
    rule(&["seem to have been"], Tail::Boundary, Case::Any, "were"),
    rule(&["I think", "perhaps", "maybe"], Tail::Space, Case::Any, ""),
    rule(&["might"], Tail::Boundary, Case::Any, "will"),
    rule(
        &["at your earliest convenience"],
        Tail::Boundary,
        Case::Any,
        "by Friday",
    ),
];

const FORMAL_RULES: [Rule; 4] = [
    rule(&["Hi"], Tail::Boundary, Case::Exact, "Dear"),
    rule(&["let us know"], Tail::Boundary, Case::Any, "advise us"),
    rule(&["get"], Tail::Boundary, Case::Any, "obtain"),
    rule(&["since"], Tail::Boundary, Case::Any, "as"),
];

const SHORTER_SECOND_TAKE: [Rule; 1] = [rule(&["that"], Tail::Space, Case::Any, "")];

const FRIENDLIER_SECOND_TAKE: [Rule; 1] = [rule(&["please"], Tail::Boundary, Case::Any, "kindly")];

const DIRECT_SECOND_TAKE: [Rule; 1] = [rule(&["could"], Tail::Boundary, Case::Any, "please")];

const FORMAL_SECOND_TAKE: [Rule; 1] = [rule(&["we"], Tail::Boundary, Case::Exact, "our team")];

fn rules_of(kind: RewriteKind) -> &'static [Rule] {
    match kind {
        RewriteKind::Shorter => &SHORTER_RULES,
        RewriteKind::Friendlier => &FRIENDLIER_RULES,
        RewriteKind::Direct => &DIRECT_RULES,
        RewriteKind::Formal => &FORMAL_RULES,
    }
}

fn second_take_rules_of(kind: RewriteKind) -> &'static [Rule] {
    match kind {
        RewriteKind::Shorter => &SHORTER_SECOND_TAKE,
        RewriteKind::Friendlier => &FRIENDLIER_SECOND_TAKE,
        RewriteKind::Direct => &DIRECT_SECOND_TAKE,
        RewriteKind::Formal => &FORMAL_SECOND_TAKE,
    }
}

/// A word character as RegExp's `\b` reads it.
fn is_regex_word(character: char) -> bool {
    let is_alphanumeric = character.is_ascii_alphanumeric();
    let is_underscore = character == '_';
    is_alphanumeric || is_underscore
}

fn is_same_text(head: &str, option: &str, case: Case) -> bool {
    match case {
        Case::Exact => head == option,
        Case::Any => head.eq_ignore_ascii_case(option),
    }
}

/// How many bytes of `after` the rule's tail takes, or `None` when the
/// tail does not match.
fn tail_length(after: &str, tail: Tail) -> Option<usize> {
    match tail {
        Tail::Boundary => {
            let next = after.chars().next();
            let continues_word = next.is_some_and(is_regex_word);
            if continues_word {
                return None;
            }
            Some(0)
        }
        Tail::Space => {
            let has_space = after.starts_with(' ');
            if !has_space {
                return None;
            }
            Some(1)
        }
        Tail::Spaces => {
            let trimmed = after.trim_start();
            Some(after.len() - trimmed.len())
        }
    }
}

fn option_length(rest: &str, option: &str, rule: &Rule) -> Option<usize> {
    let head = rest.get(..option.len())?;
    let is_same = is_same_text(head, option, rule.case);
    if !is_same {
        return None;
    }
    let after = rest.get(option.len()..)?;
    let tail = tail_length(after, rule.tail)?;
    Some(option.len() + tail)
}

/// The length in bytes of the rule's match at byte `at`, if any.
fn match_length_at(text: &str, at: usize, rule: &Rule) -> Option<usize> {
    let rest = text.get(at..)?;
    let head = text.get(..at)?;
    let previous = head.chars().next_back();
    let follows_word = previous.is_some_and(is_regex_word);
    if follows_word {
        return None;
    }
    let mut options = rule.options.iter();
    options.find_map(|option| option_length(rest, option, rule))
}

fn replaced(text: &str, rule: &Rule) -> String {
    let mut result = String::new();
    let mut at = 0;
    while let Some(character) = text.get(at..).and_then(|rest| rest.chars().next()) {
        let found = match_length_at(text, at, rule);
        if let Some(length) = found {
            result.push_str(rule.replacement);
            at += length;
            continue;
        }
        result.push(character);
        at += character.len_utf8();
    }
    result
}

fn apply_rules(text: &str, rules: &[Rule]) -> String {
    let mut next = text.to_string();
    for rule in rules {
        next = replaced(&next, rule);
    }
    next
}

/// A run of spaces as `\s{2,}` reads it: two or more become one space.
fn run_of(run: &str) -> &str {
    let count = run.chars().count();
    if count >= 2 {
        return " ";
    }
    run
}

fn collapsed(text: &str) -> String {
    let mut result = String::new();
    let mut run = String::new();
    for character in text.chars() {
        if character.is_whitespace() {
            run.push(character);
            continue;
        }
        result.push_str(run_of(&run));
        run.clear();
        result.push(character);
    }
    result.push_str(run_of(&run));
    result
}

fn is_trailing_mark(character: char) -> bool {
    matches!(character, '.' | ',' | ';' | ':' | '!' | '?')
}

/// The trimmed text without its closing marks, and the marks.
fn split_marks(text: &str) -> (&str, &str) {
    let trimmed = text.trim();
    let core = trimmed.trim_end_matches(is_trailing_mark);
    let marks = trimmed.get(core.len()..);
    (core, marks.unwrap_or_default())
}

fn normalized(text: &str) -> String {
    let (core, _) = split_marks(text);
    core.to_lowercase()
}

fn capitalized_like(original: &str, next: &str) -> String {
    let first = original.trim().chars().next();
    let starts_upper = first.is_some_and(char::is_uppercase);
    if !starts_upper {
        return next.to_string();
    }
    let mut characters = next.chars();
    let Some(first_letter) = characters.next() else {
        return String::new();
    };
    let upper: String = first_letter.to_uppercase().collect();
    let rest = characters.as_str();
    format!("{upper}{rest}")
}

fn rule_take(phrase: &str, kind: RewriteKind, attempt: usize) -> String {
    let (core, marks) = split_marks(phrase);
    let first_take = apply_rules(core, rules_of(kind));
    let is_second_take = attempt > 1;
    let mut take = first_take;
    if is_second_take {
        take = apply_rules(&take, second_take_rules_of(kind));
    }
    let tidy = collapsed(&take);
    let cased = capitalized_like(core, tidy.trim());
    format!("{cased}{marks}")
}

fn prepared_take(phrase: &str, kind: RewriteKind, attempt: usize) -> Option<String> {
    let key = normalized(phrase);
    let mut matching = PREPARED
        .iter()
        .filter(|candidate| normalized(candidate.phrase) == key);
    let entry = matching.next()?;
    let takes = takes_of(entry, kind);
    let index = attempt.saturating_sub(1) % takes.len();
    let (_, marks) = split_marks(phrase);
    let take = takes[index];
    Some(format!("{take}{marks}"))
}

/// The piece opens on its best picture: the first sentence already
/// rewritten, waiting for an answer.
fn first_review() -> RewriteReview {
    let found = char_start_of(LETTER, OPENING.phrase);
    let start = found.unwrap_or_default();
    let length = OPENING.phrase.chars().count();
    RewriteReview {
        start,
        end: start + length,
        instruction: "Shorter",
        proposal: OPENING.shorter[0],
    }
}

const ID_SLOT: &str = "__ID__";

/// Runs beside the piece found from its hint: sends each selection of the
/// textarea, refuses edits, places the bar over the phrase each time the
/// piece or the bar changes size, and moves focus once the page has drawn.
const PIECE_SCRIPT: &str = r#"
const hint = document.getElementById("__ID__");
if (!hint) {
  return;
}
const container = hint.parentElement;
const GAP = 8;
const EVENTS = ['select', 'keyup', 'mouseup'];
function barOf() {
  return container.querySelector(':scope > [role="group"]');
}
function phraseOf() {
  const sized = container.firstElementChild;
  if (!sized) {
    return null;
  }
  return sized.querySelector('[aria-hidden="true"] > span, .whitespace-pre-wrap > span:not([class])');
}
function place() {
  const bar = barOf();
  const phrase = phraseOf();
  if (!bar || !phrase) {
    return;
  }
  const box = container.getBoundingClientRect();
  const whole = phrase.getBoundingClientRect();
  const lines = phrase.getClientRects();
  const firstLine = lines[0] ?? whole;
  const lineCentre = (firstLine.left + firstLine.right) / 2;
  const centre = lineCentre - box.left;
  const wantedLeft = centre - bar.offsetWidth / 2;
  const maxLeft = Math.max(0, box.width - bar.offsetWidth);
  const flooredLeft = Math.max(0, wantedLeft);
  const left = Math.min(flooredLeft, maxLeft);
  const firstLineTop = firstLine.top - box.top;
  const above = firstLineTop - bar.offsetHeight - GAP;
  const below = whole.bottom - box.top + GAP;
  let top = below;
  if (above >= 0) {
    top = above;
  }
  bar.style.left = `${left}px`;
  bar.style.top = `${top}px`;
  dioxus.send(['place', left, top]);
}
function remember(event) {
  const field = event.target;
  if (field.tagName !== 'TEXTAREA') {
    return;
  }
  dioxus.send(['select', field.selectionStart, field.selectionEnd]);
}
function refuse(event) {
  const isField = event.target.tagName === 'TEXTAREA';
  if (isField) {
    event.preventDefault();
  }
}
for (const name of EVENTS) {
  container.addEventListener(name, remember, true);
}
container.addEventListener('beforeinput', refuse, true);
const watch = new ResizeObserver(place);
watch.observe(container);
let watchedBar = null;
function followBar() {
  const bar = barOf();
  if (bar === watchedBar) {
    return;
  }
  if (watchedBar) {
    watch.unobserve(watchedBar);
  }
  if (bar) {
    watch.observe(bar);
  }
  watchedBar = bar;
}
function focusIn(selector) {
  const bar = barOf();
  const target = bar?.querySelector(selector);
  target?.focus();
}
function placeCaret(offset) {
  const textarea = container.querySelector('textarea');
  if (!textarea) {
    return;
  }
  textarea.focus();
  textarea.setSelectionRange(offset, offset);
}
while (true) {
  const [kind, value] = await dioxus.recv();
  if (kind === 'close') {
    for (const name of EVENTS) {
      container.removeEventListener(name, remember, true);
    }
    container.removeEventListener('beforeinput', refuse, true);
    watch.disconnect();
    return;
  }
  if (kind === 'place') {
    followBar();
    place();
  }
  if (kind === 'bar') {
    requestAnimationFrame(() => barOf()?.focus());
  }
  if (kind === 'accept') {
    requestAnimationFrame(() => focusIn('[aria-keyshortcuts="Tab"]'));
  }
  if (kind === 'field') {
    requestAnimationFrame(() => focusIn('input'));
  }
  if (kind === 'caret') {
    requestAnimationFrame(() => placeCaret(value));
  }
}
"#;

fn focus_target_of(is_same: bool) -> &'static str {
    if is_same {
        return "bar";
    }
    "accept"
}

fn kind_name_of(kind: DiffKind) -> &'static str {
    match kind {
        DiffKind::Same => "same",
        DiffKind::Removed => "removed",
        DiffKind::Added => "added",
    }
}

fn slot_key_of(index: usize, kind: DiffKind) -> String {
    let name = kind_name_of(kind);
    format!("{name}-{index}")
}

/// Each word of the change with its key, its place and the wait before it
/// arrives.
fn slots_of(parts: &[DiffPart]) -> Vec<(String, usize, DiffPart, f64)> {
    let numbered = parts.iter().enumerate();
    let slots = numbered.map(|(index, part)| {
        let key = slot_key_of(index, part.kind);
        let delay = arrival_delay_of(parts, index);
        (key, index, part.clone(), delay)
    });
    slots.collect()
}

async fn listen(rewriter: Rewriter, mut script: Eval) {
    loop {
        let received = script.recv::<(String, f64, f64)>().await;
        match received {
            Ok((kind, first, second)) => rewriter.receive(&kind, first, second),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// The piece's state and what changes it, as React's `RewriteInPlace`
/// keeps it.
#[derive(Clone, Copy)]
struct Rewriter {
    /// The text as the last render gave it.
    value: CopyValue<String>,
    on_value_change: EventHandler<String>,
    selection: Signal<Option<Range>>,
    mode: Signal<Mode>,
    instruction: Signal<String>,
    last_instruction: Signal<String>,
    proposal: Signal<String>,
    attempt: Signal<usize>,
    settled_range: Signal<Option<Range>>,
    place: Signal<Option<BarPlace>>,
    /// Whether the Accept button holds the focus, for Tab.
    is_on_accept: Signal<bool>,
    timeouts: Timeouts,
    press: Callback<&'static str>,
    /// The number of the rewrite under way: a new ask or a discard moves
    /// it on, which drops the answer of the earlier one.
    request: CopyValue<u64>,
    is_demonstrated: CopyValue<bool>,
    script: CopyValue<Option<Eval>>,
}

impl Rewriter {
    fn send(self, kind: &str, value: usize) {
        let script = *self.script.peek();
        let Some(script) = script else {
            return;
        };
        let _ = script.send((kind, value));
    }

    /// Starts the piece's script once, for the hint `hint_id` names.
    fn start(self, hint_id: &str) {
        let is_running = self.script.peek().is_some();
        if is_running {
            return;
        }
        let source = PIECE_SCRIPT.replace(ID_SLOT, hint_id);
        let script = document::eval(&source);
        let mut kept = self.script;
        kept.set(Some(script));
        spawn(listen(self, script));
    }

    fn receive(self, kind: &str, first: f64, second: f64) {
        if kind == "place" {
            let mut place = self.place;
            place.set(Some(BarPlace {
                left: first,
                top: second,
            }));
            return;
        }
        let is_selection = kind == "select";
        if !is_selection {
            return;
        }
        let text = self.value.cloned();
        let from = char_index_of(&text, first as u32);
        let to = char_index_of(&text, second as u32);
        self.select_phrase(from, to);
    }

    fn can_move_focus(self) -> bool {
        let is_demonstrated = *self.is_demonstrated.peek();
        !is_demonstrated
    }

    fn abort(self) {
        let mut request = self.request;
        let next = *request.peek() + 1;
        request.set(next);
    }

    fn set_mode(self, next: Mode) {
        let mut mode = self.mode;
        mode.set(next);
    }

    fn set_selection(self, next: Option<Range>) {
        let mut selection = self.selection;
        selection.set(next);
    }

    fn set_proposal(self, next: String) {
        let mut proposal = self.proposal;
        proposal.set(next);
    }

    fn clear_instruction(self) {
        let mut instruction = self.instruction;
        instruction.set(String::new());
    }

    fn leave_accept(self) {
        let mut is_on_accept = self.is_on_accept;
        is_on_accept.set(false);
    }

    fn is_unchanged(self) -> bool {
        let range = *self.selection.peek();
        let text = self.value.cloned();
        let phrase = pieces_of(&text, range).phrase;
        let proposal = self.proposal.cloned();
        proposal.trim() == phrase.trim()
    }

    fn place_caret(self, end: usize) {
        let text = self.value.cloned();
        let offset = offset_of(&text, end);
        self.send("caret", offset as usize);
    }

    fn ask_for(self, text: &str, take: usize) {
        let Some(range) = *self.selection.peek() else {
            return;
        };
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return;
        }
        self.abort();
        self.leave_accept();
        let token = *self.request.peek();
        let value = self.value.cloned();
        let phrase = slice_chars(&value, range.start, range.end).to_string();
        let asked = phrase.clone();
        let mut last_instruction = self.last_instruction;
        last_instruction.set(trimmed.to_string());
        let mut attempt = self.attempt;
        attempt.set(take);
        self.set_mode(Mode::Rewriting);
        let can_move_focus = self.can_move_focus();
        if can_move_focus {
            self.send("bar", 0);
        }
        let request = RewriteRequest {
            phrase,
            instruction: trimmed.to_string(),
            attempt: take,
        };
        self.timeouts.schedule(
            move || {
                let current = self.request.try_peek();
                let is_current = current.is_ok_and(|number| *number == token);
                if !is_current {
                    return;
                }
                let next = demo_take(&request);
                let is_same = next.trim() == asked.trim();
                self.set_proposal(next);
                self.set_mode(Mode::Review);
                if !can_move_focus {
                    return;
                }
                self.send(focus_target_of(is_same), 0);
            },
            THINKING_MS,
        );
    }

    fn submit_field(self) {
        let instruction = self.instruction.cloned();
        self.ask_for(&instruction, 1);
    }

    fn try_again(self) {
        let next_attempt = *self.attempt.peek() + 1;
        let instruction = self.last_instruction.cloned();
        self.ask_for(&instruction, next_attempt);
    }

    fn close_bar(self) {
        self.abort();
        self.timeouts.clear_all();
        let range = *self.selection.peek();
        let end = range.map_or(0, |current| current.end);
        self.set_selection(None);
        self.set_mode(Mode::Idle);
        self.set_proposal(String::new());
        self.clear_instruction();
        if !self.can_move_focus() {
            return;
        }
        self.place_caret(end);
    }

    fn discard(self) {
        self.abort();
        self.set_mode(Mode::Idle);
        self.set_proposal(String::new());
        if !self.can_move_focus() {
            return;
        }
        self.send("field", 0);
    }

    fn accept(self) {
        let is_reviewing = *self.mode.peek() == Mode::Review;
        let is_unchanged = self.is_unchanged();
        let can_accept = is_reviewing && !is_unchanged;
        if !can_accept {
            return;
        }
        let Some(range) = *self.selection.peek() else {
            return;
        };
        let text = self.value.cloned();
        let pieces = pieces_of(&text, Some(range));
        let proposal = self.proposal.cloned();
        let start = range.start;
        let end = start + proposal.chars().count();
        let next_value = format!("{}{proposal}{}", pieces.before, pieces.after);
        let can_move_focus = self.can_move_focus();
        self.set_mode(Mode::Accepting);
        self.timeouts.schedule(
            move || {
                self.on_value_change.call(next_value);
                let mut settled_range = self.settled_range;
                settled_range.set(Some(Range { start, end }));
                self.set_mode(Mode::Settling);
            },
            ACCEPT_FADE_MS,
        );
        self.timeouts.schedule(
            move || {
                let mut settled_range = self.settled_range;
                settled_range.set(None);
                self.set_selection(None);
                self.set_proposal(String::new());
                self.clear_instruction();
                self.set_mode(Mode::Idle);
                if !can_move_focus {
                    return;
                }
                self.place_caret(end);
            },
            ACCEPT_FADE_MS + SETTLE_MS,
        );
    }

    fn select_phrase(self, start: usize, end: usize) {
        let is_idle = *self.mode.peek() == Mode::Idle;
        if !is_idle {
            return;
        }
        let text = self.value.cloned();
        let range = phrase_range_of(&text, start, end);
        let current = *self.selection.peek();
        if range == current {
            return;
        }
        self.set_selection(range);
    }

    fn show_review(self, review: RewriteReview) {
        self.abort();
        self.timeouts.clear_all();
        self.leave_accept();
        self.set_selection(Some(Range {
            start: review.start,
            end: review.end,
        }));
        let mut last_instruction = self.last_instruction;
        last_instruction.set(review.instruction.to_string());
        self.set_proposal(review.proposal.to_string());
        self.clear_instruction();
        let mut attempt = self.attempt;
        attempt.set(1);
        let mut settled_range = self.settled_range;
        settled_range.set(None);
        self.set_mode(Mode::Review);
    }

    fn handle_keys(self, event: &KeyboardEvent) {
        let key = event.key();
        let is_escape = key == Key::Escape;
        let is_tab = key == Key::Tab;
        let is_plain_tab = is_tab && !event.modifiers().shift();
        let is_on_accept = *self.is_on_accept.peek();
        let is_accept_key = is_plain_tab && is_on_accept;
        let current = *self.mode.peek();
        let is_reviewing = current == Mode::Review;
        let is_rewriting = current == Mode::Rewriting;
        let has_selection = self.selection.peek().is_some();
        if is_reviewing && is_escape {
            event.prevent_default();
            self.discard();
            return;
        }
        if is_reviewing && is_accept_key {
            event.prevent_default();
            self.accept();
            return;
        }
        if is_rewriting && is_escape {
            event.prevent_default();
            self.discard();
            return;
        }
        if has_selection && is_escape {
            event.prevent_default();
            self.close_bar();
        }
    }
}

/// Runs what the pointer and the bar do, for the demonstration.
#[derive(Clone, Copy, PartialEq)]
struct RewriteHandle {
    rewriter: CopyValue<Option<Rewriter>>,
}

impl RewriteHandle {
    fn act(&self, run: impl FnOnce(Rewriter)) {
        let Some(rewriter) = *self.rewriter.peek() else {
            return;
        };
        run(rewriter);
    }
}

fn use_rewrite_handle() -> RewriteHandle {
    let rewriter = use_hook(|| CopyValue::new(None));
    RewriteHandle { rewriter }
}

fn demo_take(request: &RewriteRequest) -> String {
    let kind = kind_of(&request.instruction);
    let prepared = prepared_take(&request.phrase, kind, request.attempt);
    if let Some(prepared) = prepared {
        return prepared;
    }
    rule_take(&request.phrase, kind, request.attempt)
}

/// An added word, which rises in once, after the words added before it.
#[component]
fn ArrivingWord(presence: PresenceRow, word: String, delay: f64) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = arrival_motion_of(should_reduce_motion(), delay);
    let arrival = use_row_presence(presence, motion);
    rsx! {
        ins {
            class: ADDED_WORD,
            style: arrival.style(),
            "data-ndekoui-presence": arrival.mark(),
            onmounted: move |event| arrival.on_mounted(event),
            "{word}"
        }
    }
}

/// An added word, which enters as it mounts.
#[component]
fn AddedWord(word: String, delay: f64) -> Element {
    let list = use_entering_presence_list(&[()], |_: &()| "word", PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        for row in rows {
            ArrivingWord {
                key: "{row.key}",
                presence: row.presence,
                word: word.clone(),
                delay,
            }
        }
    }
}

/// One word of the change, with the space before it.
#[component]
fn TrackedWord(index: usize, part: DiffPart, delay: f64, is_accepting: bool) -> Element {
    let space = space_before(index);
    let word = part.word;
    match part.kind {
        DiffKind::Removed => rsx! {
            span {
                {space}
                del {
                    class: REMOVED_WORD,
                    style: removed_style_of(is_accepting),
                    "{word}"
                }
            }
        },
        DiffKind::Added => rsx! {
            span {
                {space}
                AddedWord { word, delay }
            }
        },
        DiffKind::Same => rsx! {
            span {
                {space}
                "{word}"
            }
        },
    }
}

/// The phrase as a tracked change: removed words struck through, added
/// words underlined and arriving one after the other.
#[component]
fn TrackedChange(parts: Vec<DiffPart>, is_accepting: bool) -> Element {
    let slots = slots_of(&parts);
    rsx! {
        span {
            for (key, index, part, delay) in slots {
                TrackedWord {
                    key: "{key}",
                    index,
                    part,
                    delay,
                    is_accepting,
                }
            }
        }
    }
}

/// The text once a rewrite lands, the new words fading from the change's
/// colour to the text's.
#[component]
fn SettledText(value: String, range: Option<Range>) -> Element {
    let Some(range) = range else {
        return rsx! { "{value}" };
    };
    let before = slice_chars(&value, 0, range.start);
    let accepted = slice_chars(&value, range.start, range.end);
    let after = slice_chars(&value, range.end, usize::MAX);
    rsx! {
        "{before}"
        span { class: SETTLED_WORDS, "{accepted}" }
        "{after}"
    }
}

/// The answer to look over: discard, try again, or accept.
fn review_actions(
    rewriter: Rewriter,
    is_unchanged: bool,
    pressed: Option<&'static str>,
) -> Element {
    let is_accept_pressed = pressed == Some(ACCEPT_KEY);
    let accept_class = cn(&["ms-auto", pressed_solid_of(is_accept_pressed)]);
    let mut is_on_accept = rewriter.is_on_accept;
    rsx! {
        div { class: "flex flex-wrap items-center gap-1",
            if is_unchanged {
                p { class: "text-muted-foreground w-full px-1.5 pb-1 text-xs",
                    "This already reads well"
                }
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: move |_| rewriter.discard(),
                aria_keyshortcuts: "Escape",
                class: "text-muted-foreground",
                XIcon {}
                "Discard"
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: move |_| rewriter.try_again(),
                class: "text-muted-foreground",
                RotateCcwIcon {}
                "Try again"
            }
            if !is_unchanged {
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    onclick: move |_| rewriter.accept(),
                    onfocus: move |_| is_on_accept.set(true),
                    onblur: move |_| is_on_accept.set(false),
                    aria_keyshortcuts: "Tab",
                    class: accept_class,
                    CheckIcon {}
                    "Accept"
                    span { class: "text-primary-foreground/70 text-[11px] font-normal",
                        "Tab"
                    }
                }
            }
        }
    }
}

/// The quick asks and the field for any other ask.
fn ask_form(rewriter: Rewriter, pressed: Option<&'static str>, typed: String) -> Element {
    let mut instruction = rewriter.instruction;
    let cannot_send = typed.trim().is_empty();
    let submit = move |event: FormEvent| {
        event.prevent_default();
        rewriter.submit_field();
    };
    rsx! {
        div { class: "flex flex-col gap-1.5",
            div { class: "flex flex-wrap gap-1",
                for ask in QUICK_ASKS {
                    Button {
                        key: "{ask}",
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| rewriter.ask_for(ask, 1),
                        class: pressed_quiet_of(pressed == Some(ask)),
                        "{ask}"
                    }
                }
            }
            form { onsubmit: submit, class: "relative",
                Input {
                    value: typed,
                    on_value_change: move |next: String| instruction.set(next),
                    aria_label: "How should it read?",
                    placeholder: "How should it read?",
                    class: "pe-9",
                }
                Button {
                    r#type: "submit",
                    size: ButtonSize::IconSm,
                    aria_label: "Rewrite",
                    disabled: cannot_send,
                    class: "absolute end-0.5 top-1/2 size-7 -translate-y-1/2",
                    ArrowUpIcon {}
                }
            }
        }
    }
}

fn bar_content_of(
    mode: Mode,
    rewriter: Rewriter,
    is_unchanged: bool,
    pressed: Option<&'static str>,
    is_demonstrated: bool,
) -> Element {
    match mode {
        Mode::Review => review_actions(rewriter, is_unchanged, pressed),
        Mode::Accepting => rsx! {
            p { class: "text-muted-foreground flex h-7 items-center gap-2 px-2 text-xs",
                CheckIcon { class: "text-success-foreground size-3.5" }
                "Accepted"
            }
        },
        Mode::Rewriting => rsx! {
            p {
                "aria-hidden": hidden_text_of(is_demonstrated),
                class: "flex h-7 items-center px-2",
                TextLoader { text: "Rewriting", size: LoaderSize::Sm }
            }
        },
        Mode::Idle => {
            let typed = rewriter.instruction.cloned();
            ask_form(rewriter, pressed, typed)
        }
        Mode::Settling => rsx! {},
    }
}

/// Rewrites a phrase in place: the selection gets a tint and a bar of
/// quick asks, the answer shows as a tracked change, and accepting it
/// writes it into the text.
#[component]
fn RewriteInPlace(
    value: String,
    on_value_change: EventHandler<String>,
    label: &'static str,
    default_review: RewriteReview,
    handle: RewriteHandle,
    is_demonstrated: bool,
) -> Element {
    let (pressed, press) = use_press::<&'static str>();
    let selection = use_signal(|| {
        Some(Range {
            start: default_review.start,
            end: default_review.end,
        })
    });
    let mode = use_signal(|| Mode::Review);
    let instruction = use_signal(String::new);
    let last_instruction = use_signal(|| default_review.instruction.to_string());
    let proposal = use_signal(|| default_review.proposal.to_string());
    let attempt = use_signal(|| 1usize);
    let settled_range = use_signal(|| None::<Range>);
    let place = use_signal(|| None::<BarPlace>);
    let is_on_accept = use_signal(|| false);
    let timeouts = use_timeouts();
    let request = use_hook(|| CopyValue::new(0u64));
    let mut latest_value = use_hook(|| CopyValue::new(value.clone()));
    latest_value.set(value.clone());
    let mut latest_demonstrated = use_hook(|| CopyValue::new(is_demonstrated));
    latest_demonstrated.set(is_demonstrated);
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    let rewriter = Rewriter {
        value: latest_value,
        on_value_change,
        selection,
        mode,
        instruction,
        last_instruction,
        proposal,
        attempt,
        settled_range,
        place,
        is_on_accept,
        timeouts,
        press,
        request,
        is_demonstrated: latest_demonstrated,
        script,
    };
    let mut kept = handle.rewriter;
    kept.set(Some(rewriter));
    let hint_id = use_id();
    let started_id = hint_id.clone();
    let described_by = hint_id.clone();
    use_effect(move || rewriter.start(&started_id));
    use_drop(move || rewriter.send("close", 0));
    let should_reduce_motion = use_prefers_reduced_motion();
    let current_mode = mode();
    let current_selection = selection();
    let current_proposal = proposal();
    let Pieces {
        before,
        phrase,
        after,
    } = pieces_of(&value, current_selection);
    let parts = diff_words(&phrase, &current_proposal);
    let is_unchanged = current_proposal.trim() == phrase.trim();
    let is_accepting = current_mode == Mode::Accepting;
    let is_settling = current_mode == Mode::Settling;
    let shows_change = shows_change_in(current_mode);
    let shows_textarea = shows_textarea_in(current_mode);
    let has_selection = current_selection.is_some();
    let shows_bar = has_selection && !is_settling;
    let announcement = announcement_of(current_mode, &current_proposal, is_unchanged);
    let spoken = spoken_unless(is_demonstrated, &announcement).to_string();
    let is_rewriting = current_mode == Mode::Rewriting;
    let looped = use_keyframe_loop(&pulse_of(is_rewriting));
    let bar_motion = bar_motion_of(should_reduce_motion(), is_demonstrated);
    let bar = use_presence(shows_bar, bar_motion);
    // A leaving bar keeps showing what it showed.
    let mut shown_mode = use_hook(|| CopyValue::new(current_mode));
    if shows_bar {
        shown_mode.set(current_mode);
    }
    let bar_mode = *shown_mode.peek();
    let autosize = use_autosize(&value, 1000.0);
    let is_bar_mounted = bar.is_mounted();
    use_effect(use_reactive(
        (
            &value,
            &current_selection,
            &current_mode,
            &current_proposal,
            &is_bar_mounted,
        ),
        move |_| rewriter.send("place", 0),
    ));
    let bar_style = bar_style_of(bar.style(), place());
    let bar_content = bar_content_of(bar_mode, rewriter, is_unchanged, pressed(), is_demonstrated);
    let shown_value = value.clone();
    let settled = settled_range();

    rsx! {
        div {
            class: "relative -mx-1",
            onkeydown: move |event: KeyboardEvent| rewriter.handle_keys(&event),
            AnimatedSize {
                if shows_textarea {
                    div { class: "relative",
                        div { aria_hidden: "true", class: MIRROR,
                            "{before}"
                            if has_selection {
                                span {
                                    class: PHRASE_TINT,
                                    "data-ndekoui-loop": looped.mark(),
                                    onmounted: move |event| looped.on_mounted(event),
                                    "{phrase}"
                                }
                            }
                            "{after}"
                        }
                        textarea {
                            aria_readonly: "true",
                            "inputmode": "none",
                            value: "{value}",
                            aria_label: label,
                            aria_describedby: described_by,
                            class: FIELD,
                            "data-ndekoui-autosize": autosize.mark(),
                            onmounted: move |_| autosize.on_mounted(),
                        }
                    }
                } else {
                    div { class: STILL_TEXT,
                        if shows_change {
                            "{before}"
                            TrackedChange { parts, is_accepting }
                            "{after}"
                        }
                        if is_settling {
                            SettledText { value: shown_value, range: settled }
                        }
                    }
                }
            }
            if bar.is_mounted() {
                div {
                    tabindex: "-1",
                    role: "group",
                    aria_label: "Rewrite the selected phrase",
                    class: BAR,
                    style: bar_style,
                    "data-ndekoui-presence": bar.mark(),
                    onmounted: move |event| bar.on_mounted(event),
                    AnimatedSize { {bar_content} }
                }
            }
            p { id: hint_id, class: "sr-only",
                "Select a phrase with the mouse or with Shift and the arrow keys, then press Tab to reach the rewrite bar."
            }
            LiveRegion { message: spoken }
        }
    }
}

fn select_next(letter: Signal<String>, rewriter: RewriteHandle, phrase: &'static str) {
    let text = letter.peek().clone();
    let Some(start) = char_start_of(&text, phrase) else {
        return;
    };
    let end = start + phrase.chars().count();
    rewriter.act(|actions| actions.select_phrase(start, end));
}

/// After the first sentence, a round rewrites one of these, a different
/// one each time.
const NEXT_REWRITES: [(&str, &str); 2] = [
    (REASON.phrase, "More direct"),
    (CLOSING.phrase, "Friendlier"),
];

fn steps_of_round(
    round: usize,
    mut letter: Signal<String>,
    rewriter: RewriteHandle,
    press: Callback<&'static str>,
) -> Vec<AutoplayStep> {
    let (phrase, ask) = NEXT_REWRITES[round % NEXT_REWRITES.len()];
    let thinking = (THINKING_MS + 2600) as f64;
    vec![
        AutoplayStep::new(2200.0, move || {
            rewriter.act(|actions| actions.press.call(ACCEPT_KEY));
        }),
        AutoplayStep::new(PRESS_LEAD, move || rewriter.act(Rewriter::accept)),
        AutoplayStep::new(2000.0, move || select_next(letter, rewriter, phrase)),
        AutoplayStep::new(1300.0, move || {
            rewriter.act(|actions| actions.press.call(ask));
        }),
        AutoplayStep::new(PRESS_LEAD, move || {
            rewriter.act(|actions| actions.ask_for(ask, 1));
        }),
        AutoplayStep::new(thinking, move || {
            rewriter.act(|actions| actions.press.call(ACCEPT_KEY));
        }),
        AutoplayStep::new(PRESS_LEAD, move || rewriter.act(Rewriter::accept)),
        AutoplayStep::new(2000.0, move || press.call(START_OVER_KEY)),
        AutoplayStep::new(PRESS_LEAD, move || letter.set(LETTER.to_string())),
        AutoplayStep::new(300.0, hold),
    ]
}

/// A letter whose phrases are rewritten in place: select a phrase, pick a
/// quick ask, then accept the tracked change.
#[component]
pub fn Prompt06() -> Element {
    let mut letter = use_signal(|| LETTER.to_string());
    let mut round = use_signal(|| 0usize);
    let rewriter = use_rewrite_handle();
    let (pressed, press) = use_press::<&'static str>();
    let steps = steps_of_round(round(), letter, rewriter, press);
    let options = AutoplayOptions::new().loop_after(2200.0).on_reset(move || {
        letter.set(LETTER.to_string());
        rewriter.act(|actions| actions.show_review(first_review()));
        round.with_mut(|current| *current += 1);
    });
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    let text = letter();
    let is_edited = text != LETTER;
    let is_start_over_pressed = pressed() == Some(START_OVER_KEY);
    let start_over_class = cn(&[
        "text-muted-foreground",
        pressed_quiet_of(is_start_over_pressed),
    ]);

    rsx! {
        div {
            class: "flex w-full max-w-[30rem] flex-col gap-3",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event: MountedEvent| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            div { class: "bg-card hairline-ring ring-border flex flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                div { class: "flex items-baseline justify-between gap-3",
                    p { class: "text-sm font-medium", "Credit request to Brightmoor" }
                    p { class: "text-muted-foreground text-xs", "Draft" }
                }
                RewriteInPlace {
                    value: text,
                    on_value_change: move |next: String| letter.set(next),
                    label: "Credit request to Brightmoor",
                    default_review: first_review(),
                    handle: rewriter,
                    is_demonstrated: autoplay.is_autoplaying(),
                }
            }
            div { class: "flex min-h-7 items-center justify-between gap-3 px-1",
                p { class: "text-muted-foreground text-xs",
                    "Select a phrase, or use Shift and the arrows"
                }
                if is_edited {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| letter.set(LETTER.to_string()),
                        class: start_over_class,
                        RotateCcwIcon {}
                        "Start over"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
