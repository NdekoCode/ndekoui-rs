use gpui::{Bounds, Empty, KeyDownEvent, Pixels, Rems, Role, Size, canvas};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ArrowUpIcon, CheckIcon, RotateCcwIcon, XIcon};
use ndekoui_gpui::motion::{
    EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopValue, PresenceMode, PresenceMotion, PresenceRow,
    Target, Transition, use_entering_presence_list, use_entrance, use_keyframe_loop,
    use_moving_value, use_presence, use_row_presence,
};
use ndekoui_gpui::page::TextTint;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_loader::{LoaderSize, TextLoader};
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;

const QUICK_ASKS: [&str; 3] = ["Shorter", "Friendlier", "More direct"];

const ACCEPT_KEY: &str = "accept";

const START_OVER_KEY: &str = "start-over";

fn phrase_tint_color() -> Hsla {
    if theme().is_dark {
        return theme().primary.opacity(0.25);
    }
    theme().primary.opacity(0.15)
}

fn text_line_look() -> Look {
    Look::new().text_sm().line_height(LINE_HEIGHT)
}

fn field_look() -> Look {
    Look::new()
        .px_1()
        .py_0p5()
        .relative()
        .block()
        .w_full()
        .overflow_hidden()
        .rounded(theme().radius_md)
        .bg(transparent_black())
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn removed_word_look() -> Look {
    Look::new()
        .text_color(theme().destructive_ink.opacity(0.6))
        .text_decoration_color(theme().destructive_ink.opacity(0.6))
        .line_through()
        .transition(Moves::COLORS, 300, Curve::Default)
        .starting(|look| {
            look.text_color(theme().foreground)
                .text_decoration_color(transparent_black())
        })
}

fn added_word_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .underline()
        .text_decoration_color(theme().primary_ink.opacity(0.5))
}

fn settled_words_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .underline()
        .text_decoration_color(transparent_black())
        .transition(Moves::COLORS, 700, Curve::OutStrong)
        .starting(|look| {
            look.text_color(theme().primary_ink)
                .text_decoration_color(theme().primary_ink.opacity(0.5))
        })
}

fn bar_look() -> Look {
    Look::new()
        .surface_raised()
        .absolute()
        .z(20)
        .w(rems(19.0))
        .max_w_full()
        .rounded(theme().radius_xl)
        .p_1p5()
}

const ACCEPT_FADE_MS: u64 = 160;

const SETTLE_MS: u64 = 700;

const WORD_STAGGER_S: f64 = 0.06;

const THINKING_MS: u64 = 900;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const WORD_ARRIVAL: Transition = Transition::tween(0.22, EASE_OUT_STRONG);

const BAR_RISE: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const BAR_LEAVE: Transition = Transition::tween(0.1, EASE_IN_OUT);

const BAR_FADE_IN: Transition = Transition::tween(0.15, EASE_IN_OUT);

const TINT_GROWTH: Transition = Transition::tween(0.3, EASE_OUT_STRONG);

const LINE_HEIGHT: Rems = Rems(1.5);

/// As wide as a space: the one that ends a line never sends its word to the next line.
const SPACE: Pixels = px(4.0);

const BAR_GAP: Pixels = px(8.0);

const FIELD: &str = "[data-rewrite-field]";

const BAR: &str = "[data-rewrite-bar]";

const ACCEPT_BUTTON: &str = "[data-rewrite-accept]";

const ASK_ID: &str = "rewrite-ask";

const SWEEP_DELAY_S: f64 = 0.24;

const PULSE_TIMING: LoopTiming = LoopTiming {
    duration: 1.2,
    ease: EASE_IN_OUT,
    delay: 0.0,
};

const LETTER: &str = "Hi Dana,\n\nI just wanted to reach out because we were wondering if it might be possible to get a credit for the October order, since a few of the lines seem to have been billed above the price we agreed on. Please let us know at your earliest convenience.";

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

#[derive(Clone, Copy, PartialEq)]
struct RewriteReview {
    start: usize,
    end: usize,
    instruction: &'static str,
    proposal: &'static str,
}

#[derive(Clone)]
struct RewriteRequest {
    phrase: String,
    instruction: String,
    attempt: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Pieces {
    before: String,
    phrase: String,
    after: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct BarPlace {
    left: Pixels,
    top: Pixels,
}

fn byte_at(text: &str, index: usize) -> usize {
    let found = text.char_indices().nth(index);
    found.map_or(text.len(), |(byte, _)| byte)
}

fn slice_chars(text: &str, start: usize, end: usize) -> &str {
    let from = byte_at(text, start);
    let to = byte_at(text, end);
    let slice = text.get(from..to);
    slice.unwrap_or_default()
}

fn bytes_of(text: &str, range: Range) -> std::ops::Range<usize> {
    byte_at(text, range.start)..byte_at(text, range.end)
}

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

fn arrival_delay_of(parts: &[DiffPart], index: usize) -> f64 {
    let earlier = parts.iter().take(index);
    let added = earlier.filter(|part| part.kind == DiffKind::Added).count();
    added as f64 * WORD_STAGGER_S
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

fn removed_style_of(is_accepting: bool) -> Look {
    if !is_accepting {
        return Look::new().opacity(1.0);
    }
    Look::new()
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::InOut)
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

fn bar_style_of(look: Look, place: Option<BarPlace>) -> Look {
    let Some(place) = place else {
        return look;
    };
    cn([look, Look::new().left(place.left).top(place.top)])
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

#[derive(Clone)]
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

fn focus_target_of(is_same: bool) -> &'static str {
    if is_same {
        return BAR;
    }
    ACCEPT_BUTTON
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

fn slots_of(parts: &[DiffPart]) -> Vec<(String, usize, DiffPart, f64)> {
    let numbered = parts.iter().enumerate();
    let slots = numbered.map(|(index, part)| {
        let key = slot_key_of(index, part.kind);
        let delay = arrival_delay_of(parts, index);
        (key, index, part.clone(), delay)
    });
    slots.collect()
}

#[derive(Clone, Copy)]
struct Rewriter {
    value: CopyValue<String>,
    on_value_change: CopyValue<EventHandler<String>>,
    selection: Signal<Option<Range>>,
    mode: Signal<Mode>,
    instruction: Signal<String>,
    last_instruction: Signal<String>,
    proposal: Signal<String>,
    attempt: Signal<usize>,
    settled_range: Signal<Option<Range>>,
    is_on_accept: Signal<bool>,
    timeouts: Timeouts,
    press: CopyValue<Callback<&'static str>>,
    request: CopyValue<u64>,
    is_demonstrated: CopyValue<bool>,
}

impl Rewriter {
    fn can_move_focus(self) -> bool {
        let is_demonstrated = *self.is_demonstrated.peek();
        !is_demonstrated
    }

    fn abort(self) {
        let request = self.request;
        let next = *request.peek() + 1;
        request.set(next);
    }

    fn set_mode(self, next: Mode) {
        let mode = self.mode;
        mode.set(next);
    }

    fn set_selection(self, next: Option<Range>) {
        let selection = self.selection;
        selection.set(next);
    }

    fn set_proposal(self, next: String) {
        let proposal = self.proposal;
        proposal.set(next);
    }

    fn clear_instruction(self) {
        let instruction = self.instruction;
        instruction.set(String::new());
    }

    fn leave_accept(self) {
        let is_on_accept = self.is_on_accept;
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
        let caret = end.min(text.chars().count());
        page::select_range_on(FIELD, caret, caret);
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
        let last_instruction = self.last_instruction;
        last_instruction.set(trimmed.to_string());
        let attempt = self.attempt;
        attempt.set(take);
        self.set_mode(Mode::Rewriting);
        let can_move_focus = self.can_move_focus();
        if can_move_focus {
            page::focus_on(BAR);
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
                page::focus_on(focus_target_of(is_same));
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
        page::focus_id(ASK_ID);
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
                let on_value_change = self.on_value_change.cloned();
                on_value_change.call(next_value);
                let settled_range = self.settled_range;
                settled_range.set(Some(Range { start, end }));
                self.set_mode(Mode::Settling);
            },
            ACCEPT_FADE_MS,
        );
        self.timeouts.schedule(
            move || {
                let settled_range = self.settled_range;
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
        let last_instruction = self.last_instruction;
        last_instruction.set(review.instruction.to_string());
        self.set_proposal(review.proposal.to_string());
        self.clear_instruction();
        let attempt = self.attempt;
        attempt.set(1);
        let settled_range = self.settled_range;
        settled_range.set(None);
        self.set_mode(Mode::Review);
    }

    fn handle_keys(self, event: &KeyDownEvent) {
        let key = html::key_of(event);
        let is_escape = key == WebKey::Escape;
        let is_tab = key == WebKey::Tab;
        let is_plain_tab = is_tab && !event.keystroke.modifiers.shift;
        let is_on_accept = *self.is_on_accept.peek();
        let is_accept_key = is_plain_tab && is_on_accept;
        let current = *self.mode.peek();
        let is_reviewing = current == Mode::Review;
        let is_rewriting = current == Mode::Rewriting;
        let has_selection = self.selection.peek().is_some();
        if is_reviewing && is_escape {
            prevent_default();
            self.discard();
            return;
        }
        if is_reviewing && is_accept_key {
            prevent_default();
            self.accept();
            return;
        }
        if is_rewriting && is_escape {
            prevent_default();
            self.discard();
            return;
        }
        if has_selection && is_escape {
            prevent_default();
            self.close_bar();
        }
    }
}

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

#[track_caller]
fn use_rewrite_handle(window: &mut Window, cx: &mut App) -> RewriteHandle {
    let rewriter = use_hook(window, cx, || CopyValue::new(None));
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

struct ArrivingWord {
    key: Key,
    presence: PresenceRow,
    word: String,
    delay: f64,
}

component!(ArrivingWord);

impl ArrivingWord {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            presence,
            word: String::new(),
            delay: 0.0,
        }
    }

    pub fn word(mut self, word: impl Into<String>) -> Self {
        self.word = word.into();
        self
    }

    pub fn delay(mut self, delay: f64) -> Self {
        self.delay = delay;
        self
    }
}

impl RenderOnce for ArrivingWord {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            word,
            delay,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = arrival_motion_of(should_reduce_motion(), delay);
        let arrival = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([
                Look::new().underline(),
                added_word_look(),
                arrival.look(),
            ]))
            .child(word)
            .carried(arrival)
    }
}

struct AddedWord {
    key: Key,
    word: String,
    delay: f64,
}

roots!(AddedWord);

impl AddedWord {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            word: String::new(),
            delay: 0.0,
        }
    }

    pub fn word(mut self, word: impl Into<String>) -> Self {
        self.word = word.into();
        self
    }

    pub fn delay(mut self, delay: f64) -> Self {
        self.delay = delay;
        self
    }
}

impl RenderRoots for AddedWord {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { word, delay, .. } = self;

        let list =
            use_entering_presence_list(window, cx, &[()], |_: &()| "word", PresenceMode::Sync);
        let rows = list.rows();
        Roots::new().children(rows.into_iter().map(|row| {
            ArrivingWord::new(row.presence)
                .key(row.key)
                .word(word.clone())
                .delay(delay)
        }))
    }
}

#[derive(Clone, Copy, PartialEq)]
enum WordStyle {
    Plain,
    /// A word of the phrase that stays as it was.
    Kept,
    Removed,
    Added {
        delay: f64,
    },
    Settled,
}

#[derive(Clone)]
struct TextPiece {
    key: String,
    text: String,
    style: WordStyle,
}

fn piece_of(key: impl Into<String>, text: impl Into<String>, style: WordStyle) -> TextPiece {
    TextPiece {
        key: key.into(),
        text: text.into(),
        style,
    }
}

fn change_pieces_of(before: String, parts: &[DiffPart], after: String) -> Vec<TextPiece> {
    let mut pieces = vec![piece_of("before", before, WordStyle::Plain)];
    for (key, index, part, delay) in slots_of(parts) {
        if index > 0 {
            let space_key = format!("space-{index}");
            pieces.push(piece_of(space_key, " ", WordStyle::Kept));
        }
        let style = match part.kind {
            DiffKind::Same => WordStyle::Kept,
            DiffKind::Removed => WordStyle::Removed,
            DiffKind::Added => WordStyle::Added { delay },
        };
        pieces.push(piece_of(key, part.word, style));
    }
    pieces.push(piece_of("after", after, WordStyle::Plain));
    pieces
}

fn settled_pieces_of(value: &str, range: Option<Range>) -> Vec<TextPiece> {
    let Pieces {
        before,
        phrase,
        after,
    } = pieces_of(value, range);
    vec![
        piece_of("before", before, WordStyle::Plain),
        piece_of("accepted", phrase, WordStyle::Settled),
        piece_of("after", after, WordStyle::Plain),
    ]
}

/// What stays together on a line: a word, with its marks and the space after it.
type Word = Vec<TextPiece>;

fn lines_of(pieces: Vec<TextPiece>) -> Vec<Vec<Word>> {
    let mut lines: Vec<Vec<Word>> = Vec::new();
    let mut line: Vec<Word> = Vec::new();
    let mut word: Word = Vec::new();
    for piece in pieces {
        let chunks = piece.text.split_inclusive([' ', '\n']);
        for (index, chunk) in chunks.enumerate() {
            let text = chunk.trim_end_matches('\n');
            if !text.is_empty() {
                let key = format!("{}-{index}", piece.key);
                word.push(piece_of(key, text, piece.style));
            }
            let ends_word = chunk.ends_with([' ', '\n']);
            if ends_word {
                line.push(std::mem::take(&mut word));
            }
            if chunk.ends_with('\n') {
                lines.push(std::mem::take(&mut line));
            }
        }
    }
    line.push(word);
    lines.push(line);
    lines
}

/// Where the words of the phrase are drawn. The bar stands next to them.
type PhraseBoxes = CopyValue<Vec<Bounds<Pixels>>>;

fn note_box(boxes: PhraseBoxes) -> impl IntoElement {
    let note = move |bounds: Bounds<Pixels>, _: &mut Window, _: &mut App| {
        boxes.with_mut(|boxes| boxes.push(bounds));
    };
    canvas(note, |_, _, _, _| {}).absolute().inset_0()
}

struct TextWord {
    key: Key,
    piece: TextPiece,
    is_accepting: bool,
    phrase_boxes: PhraseBoxes,
}

component!(TextWord);

impl RenderOnce for TextWord {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            piece,
            is_accepting,
            phrase_boxes,
            ..
        } = self;

        let is_in_phrase = !matches!(piece.style, WordStyle::Plain | WordStyle::Settled);
        let look = match piece.style {
            WordStyle::Settled => settled_words_look(),
            WordStyle::Removed => cn([removed_word_look(), removed_style_of(is_accepting)]),
            WordStyle::Plain | WordStyle::Kept | WordStyle::Added { .. } => Look::new(),
        };
        let word = match piece.style {
            WordStyle::Added { delay } => AddedWord::new()
                .word(piece.text)
                .delay(delay)
                .into_any_element(),
            _ => piece.text.into_any_element(),
        };
        div()
            .look(look)
            .child(word)
            .when(is_in_phrase, |parent| parent.child(note_box(phrase_boxes)))
    }
}

/// The text while its words change. It breaks its lines where the field breaks them.
fn still_text(
    pieces: Vec<TextPiece>,
    is_accepting: bool,
    phrase_boxes: PhraseBoxes,
) -> impl IntoElement {
    let lines = lines_of(pieces).into_iter().map(move |line| {
        let words = line.into_iter().map(move |word| {
            div()
                .look(Look::new().flex().whitespace_nowrap())
                .children(word.into_iter().map(move |piece| {
                    let key = piece.key.clone();
                    let word = TextWord {
                        key: Key::here(),
                        piece,
                        is_accepting,
                        phrase_boxes,
                    };
                    word.key(key)
                }))
        });
        div()
            .look(Look::new().flex().flex_wrap().min_h(LINE_HEIGHT).mr(-SPACE))
            .children(words)
    });
    div()
        .look(cn([Look::new().px_1().py_0p5(), text_line_look()]))
        .children(lines)
}

/// The colour under the phrase that is being asked about.
struct PhraseTint {
    key: Key,
    range: std::ops::Range<usize>,
}

component!(PhraseTint);

impl RenderOnce for PhraseTint {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let has_entered = use_entrance(window, cx);
        let is_grown = should_reduce_motion() || has_entered();
        let mut target = 0.0;
        if is_grown {
            target = 1.0;
        }
        let share = use_moving_value(window, cx, target, &TINT_GROWTH, 0.0);
        let tint = TextTint {
            range: self.range,
            color: phrase_tint_color(),
            radius: px(3.0),
            share: share as f32,
        };
        page::tint_text(FIELD, vec![tint])
    }
}

/// Over the first line of the phrase, or under the phrase when there is no room over it.
fn bar_place_of(
    frame: Bounds<Pixels>,
    phrase: &[Bounds<Pixels>],
    bar: Size<Pixels>,
) -> Option<BarPlace> {
    let first = phrase.first()?;
    let is_on_first_line = |line: &&Bounds<Pixels>| line.top() < first.center().y;
    let first_line = phrase.iter().filter(is_on_first_line);
    let line_right = first_line.fold(first.right(), |right, line| right.max(line.right()));
    let bottoms = phrase.iter().map(|line| line.bottom());
    let phrase_bottom = bottoms.fold(first.bottom(), Pixels::max);
    let centre = (first.left() + line_right) / 2.0 - frame.left();
    let wanted_left = centre - bar.width / 2.0;
    let max_left = (frame.size.width - bar.width).max(px(0.0));
    let left = wanted_left.clamp(px(0.0), max_left);
    let above = first.top() - frame.top() - bar.height - BAR_GAP;
    let mut top = phrase_bottom - frame.top() + BAR_GAP;
    let has_room_above = above >= px(0.0);
    if has_room_above {
        top = above;
    }
    Some(BarPlace { left, top })
}

/// Keeps the bar next to the phrase. It is drawn last, once both have their place.
fn follow_phrase(
    in_field: Option<std::ops::Range<usize>>,
    phrase_boxes: PhraseBoxes,
    place: Signal<Option<BarPlace>>,
) -> impl IntoElement {
    let follow = move |frame: Bounds<Pixels>, (), _: &mut Window, cx: &mut App| {
        let mut phrase = phrase_boxes.cloned();
        if let Some(range) = in_field {
            phrase = page::text_boxes_on(FIELD, range, cx);
        }
        let Some(bar) = page::place_of(BAR) else {
            return;
        };
        let Some(next) = bar_place_of(frame, &phrase, bar.size) else {
            return;
        };
        let is_known = *place.peek() == Some(next);
        if !is_known {
            place.set(Some(next));
        }
    };
    canvas(|_, _, _| (), follow).absolute().inset_0()
}

fn review_actions(
    rewriter: Rewriter,
    is_unchanged: bool,
    pressed: Option<&'static str>,
) -> AnyElement {
    let is_accept_pressed = pressed == Some(ACCEPT_KEY);
    let accept_look = cn([Look::new().ml_auto(), pressed_solid_of(is_accept_pressed)]);
    let is_on_accept = rewriter.is_on_accept;
    div()
        .look(Look::new().flex().flex_wrap().items_center().gap_1())
        .when(is_unchanged, |parent| {
            parent.child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_full()
                            .px_1p5()
                            .pb_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("This already reads well"),
            )
        })
        .child(
            Button::new()
                .look(Look::new().text_color(theme().muted_foreground))
                .r#type("button")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(move |_| rewriter.discard())
                .aria_keyshortcuts("Escape")
                .child(XIcon::new())
                .child("Discard"),
        )
        .child(
            Button::new()
                .look(Look::new().text_color(theme().muted_foreground))
                .r#type("button")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(move |_| rewriter.try_again())
                .child(RotateCcwIcon::new())
                .child("Try again"),
        )
        .when(!is_unchanged, |parent| {
            parent.child(
                Button::new()
                    .look(accept_look)
                    .r#type("button")
                    .data("rewrite-accept", true)
                    .size(ButtonSize::Sm)
                    .on_click(move |_| rewriter.accept())
                    .on_focus(move |_| is_on_accept.set(true))
                    .on_blur(move |_| is_on_accept.set(false))
                    .aria_keyshortcuts("Tab")
                    .child(CheckIcon::new())
                    .child("Accept")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().primary_foreground.opacity(0.7))
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::NORMAL),
                            )
                            .child("Tab"),
                    ),
            )
        })
        .into_any_element()
}

fn ask_form(rewriter: Rewriter, pressed: Option<&'static str>, typed: String) -> AnyElement {
    let instruction = rewriter.instruction;
    let cannot_send = typed.trim().is_empty();
    let submit = {
        move |_: FormEvent| {
            prevent_default();
            rewriter.submit_field();
        }
    };
    div()
        .look(Look::new().flex().flex_col().gap_1p5())
        .child(div().look(Look::new().flex().flex_wrap().gap_1()).children(
            QUICK_ASKS.into_iter().map(|ask| {
                Button::new()
                    .key(ask)
                    .look(pressed_quiet_of(pressed == Some(ask)))
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(move |_| rewriter.ask_for(ask, 1))
                    .child(ask)
            }),
        ))
        .child(control::form(
            submit,
            div()
                .look(Look::new().relative())
                .child(
                    Input::new()
                        .id(ASK_ID)
                        .look(Look::new().pr_9())
                        .value(typed)
                        .on_value_change(move |next: String| instruction.set(next))
                        .aria_label("How should it read?")
                        .placeholder("How should it read?"),
                )
                .child(
                    Button::new()
                        .look(
                            Look::new()
                                .absolute()
                                .right_0p5()
                                .top_1_2()
                                .size_7()
                                .translate_y(relative(-0.5)),
                        )
                        .r#type("submit")
                        .size(ButtonSize::IconSm)
                        .aria_label("Rewrite")
                        .disabled(cannot_send)
                        .child(ArrowUpIcon::new()),
                ),
        ))
        .into_any_element()
}

fn bar_content_of(
    mode: Mode,
    rewriter: Rewriter,
    is_unchanged: bool,
    pressed: Option<&'static str>,
    is_demonstrated: bool,
) -> AnyElement {
    match mode {
        Mode::Review => review_actions(rewriter, is_unchanged, pressed),
        Mode::Accepting => div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .h_7()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                CheckIcon::new().look(
                    Look::new()
                        .text_color(theme().success_foreground)
                        .size_3p5(),
                ),
            )
            .child("Accepted")
            .into_any_element(),
        Mode::Rewriting => div()
            .look(Look::new().flex().h_7().items_center().px_2())
            .data("aria-hidden", is_demonstrated)
            .child(TextLoader::new().text("Rewriting").size(LoaderSize::Sm))
            .into_any_element(),
        Mode::Idle => {
            let typed = rewriter.instruction.cloned();
            ask_form(rewriter, pressed, typed)
        }
        Mode::Settling => Empty.into_any_element(),
    }
}

struct RewriteInPlace {
    key: Key,
    value: String,
    on_value_change: EventHandler<String>,
    label: &'static str,
    default_review: RewriteReview,
    handle: RewriteHandle,
    is_demonstrated: bool,
}

component!(RewriteInPlace);

impl RewriteInPlace {
    #[track_caller]
    pub fn new(default_review: RewriteReview, handle: RewriteHandle) -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
            on_value_change: Callback::new(|_| {}),
            label: "",
            default_review,
            handle,
            is_demonstrated: false,
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn is_demonstrated(mut self, is_demonstrated: bool) -> Self {
        self.is_demonstrated = is_demonstrated;
        self
    }
}

impl RenderOnce for RewriteInPlace {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            on_value_change,
            label,
            default_review,
            handle,
            is_demonstrated,
            ..
        } = self;

        let (pressed, press) = use_press::<&'static str>(window, cx);
        let selection = use_signal(window, cx, || {
            Some(Range {
                start: default_review.start,
                end: default_review.end,
            })
        });
        let mode = use_signal(window, cx, || Mode::Review);
        let instruction = use_signal(window, cx, String::new);
        let last_instruction = use_signal(window, cx, || default_review.instruction.to_string());
        let proposal = use_signal(window, cx, || default_review.proposal.to_string());
        let attempt = use_signal(window, cx, || 1usize);
        let settled_range = use_signal(window, cx, || None::<Range>);
        let place = use_signal(window, cx, || None::<BarPlace>);
        let is_on_accept = use_signal(window, cx, || false);
        let timeouts = use_timeouts(window, cx);
        let request = use_hook(window, cx, || CopyValue::new(0u64));
        let latest_value = use_hook(window, cx, || CopyValue::new(value.clone()));
        latest_value.set(value.clone());
        let latest_demonstrated = use_hook(window, cx, || CopyValue::new(is_demonstrated));
        latest_demonstrated.set(is_demonstrated);
        let latest_change = use_hook(window, cx, || CopyValue::new(on_value_change.clone()));
        latest_change.set(on_value_change);
        let latest_press = use_hook(window, cx, || CopyValue::new(press.clone()));
        latest_press.set(press);
        let rewriter = Rewriter {
            value: latest_value,
            on_value_change: latest_change,
            selection,
            mode,
            instruction,
            last_instruction,
            proposal,
            attempt,
            settled_range,
            is_on_accept,
            timeouts,
            press: latest_press,
            request,
            is_demonstrated: latest_demonstrated,
        };
        let kept = handle.rewriter;
        kept.set(Some(rewriter));
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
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
        let looped = use_keyframe_loop(window, cx, &pulse_of(is_rewriting));
        let bar_motion = bar_motion_of(should_reduce_motion(), is_demonstrated);
        let bar = use_presence(window, cx, shows_bar, bar_motion);
        let shown_mode = use_hook(window, cx, || CopyValue::new(current_mode));
        if shows_bar {
            shown_mode.set(current_mode);
        }
        let bar_mode = *shown_mode.peek();
        let phrase_boxes = use_hook(window, cx, || CopyValue::new(Vec::new()));
        phrase_boxes.set(Vec::new());
        let mut phrase_in_field = None;
        if shows_textarea {
            phrase_in_field = current_selection.map(|range| bytes_of(&value, range));
        }
        let bar_style = bar_style_of(bar.look(), place());
        let bar_content =
            bar_content_of(bar_mode, rewriter, is_unchanged, pressed(), is_demonstrated);
        let content = if shows_textarea {
            div()
                .look(Look::new().relative())
                .when_some(phrase_in_field.clone(), |parent, range| {
                    let tint = PhraseTint {
                        key: Key::here(),
                        range,
                    };
                    parent.child(
                        div()
                            .look(Look::new().absolute().inset_0())
                            .child(tint)
                            .carried(looped),
                    )
                })
                .child(
                    html::textarea()
                        .look(cn([field_look(), text_line_look()]))
                        .value(value)
                        .aria_label(label)
                        .readonly(true)
                        .data("rewrite-field", true)
                        .grows_to(1000.0)
                        .on_select(move |()| {
                            page::with_selection_on(FIELD, move |start, end| {
                                rewriter.select_phrase(start, end);
                            });
                        }),
                )
                .into_any_element()
        } else {
            let mut pieces = settled_pieces_of(&value, settled_range());
            if shows_change {
                pieces = change_pieces_of(before, &parts, after);
            }
            still_text(pieces, is_accepting, phrase_boxes).into_any_element()
        };

        html::tag()
            .look(Look::new().relative().mx_neg_1())
            .on_key_down(move |event: KeyDownEvent| rewriter.handle_keys(&event))
            .child(AnimatedSize::new().child(content))
            .when(bar.is_mounted(), |parent| {
                parent.child(
                    html::tag()
                        .look(cn([bar_look(), bar_style]))
                        .data("rewrite-bar", true)
                        .tabindex(-1)
                        .role(Role::Group)
                        .aria_label("Rewrite the selected phrase")
                        .child(AnimatedSize::new().child(bar_content))
                        .carried(bar),
                )
            })
            .when(shows_bar, |parent| {
                parent.child(follow_phrase(phrase_in_field.clone(), phrase_boxes, place))
            })
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child(
                        "Select a phrase with the mouse or with Shift and the arrow keys, then press Tab to reach the rewrite bar.",
                    ),
            )
            .child(LiveRegion::new().message(spoken))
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

const NEXT_REWRITES: [(&str, &str); 2] = [
    (REASON.phrase, "More direct"),
    (CLOSING.phrase, "Friendlier"),
];

fn steps_of_round(
    round: usize,
    letter: Signal<String>,
    rewriter: RewriteHandle,
    press: Callback<&'static str>,
) -> Vec<AutoplayStep> {
    let (phrase, ask) = NEXT_REWRITES[round % NEXT_REWRITES.len()];
    let thinking = (THINKING_MS + 2600) as f64;
    vec![
        AutoplayStep::new(2200.0, move || {
            rewriter.act(|actions| actions.press.cloned().call(ACCEPT_KEY));
        }),
        AutoplayStep::new(PRESS_LEAD, move || rewriter.act(Rewriter::accept)),
        AutoplayStep::new(2000.0, move || select_next(letter, rewriter, phrase)),
        AutoplayStep::new(1300.0, move || {
            rewriter.act(|actions| actions.press.cloned().call(ask));
        }),
        AutoplayStep::new(PRESS_LEAD, move || {
            rewriter.act(|actions| actions.ask_for(ask, 1));
        }),
        AutoplayStep::new(thinking, move || {
            rewriter.act(|actions| actions.press.cloned().call(ACCEPT_KEY));
        }),
        AutoplayStep::new(PRESS_LEAD, move || rewriter.act(Rewriter::accept)),
        AutoplayStep::new(2000.0, move || press.call(START_OVER_KEY)),
        AutoplayStep::new(PRESS_LEAD, move || letter.set(LETTER.to_string())),
        AutoplayStep::new(300.0, hold),
    ]
}

pub struct Prompt06 {
    key: Key,
}

component!(Prompt06);
ndekoui_gpui::default_new!(Prompt06);

#[allow(dead_code)]
impl Prompt06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Prompt06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let letter = use_signal(window, cx, || LETTER.to_string());
        let round = use_signal(window, cx, || 0usize);
        let rewriter = use_rewrite_handle(window, cx);
        let (pressed, press) = use_press::<&'static str>(window, cx);
        let steps = steps_of_round(round(), letter, rewriter, press);
        let options = AutoplayOptions::new().loop_after(2200.0).on_reset(move || {
            letter.set(LETTER.to_string());
            rewriter.act(|actions| actions.show_review(first_review()));
            round.with_mut(|current| *current += 1);
        });
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let text = letter();
        let is_edited = text != LETTER;
        let is_start_over_pressed = pressed() == Some(START_OVER_KEY);
        let start_over_look = cn([
            Look::new().text_color(theme().muted_foreground),
            pressed_quiet_of(is_start_over_pressed),
        ]);

        div()
            .look(cn([
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(30.0))
                    .flex_col()
                    .gap_3(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .flex_col()
                            .gap_3()
                            .rounded(theme().radius_xl)
                            .p_4()
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))]),
                    )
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
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Credit request to Brightmoor"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Draft"),
                            ),
                    )
                    .child(
                        RewriteInPlace::new(first_review(), rewriter)
                            .value(text)
                            .on_value_change(move |next: String| letter.set(next))
                            .label("Credit request to Brightmoor")
                            .is_demonstrated(autoplay.is_autoplaying()),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_7()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Select a phrase, or use Shift and the arrows"),
                    )
                    .when(is_edited, |parent| {
                        parent.child(
                            Button::new()
                                .look(start_over_look)
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| letter.set(LETTER.to_string()))
                                .child(RotateCcwIcon::new())
                                .child("Start over"),
                        )
                    }),
            )
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
