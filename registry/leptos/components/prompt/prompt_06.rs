use leptos::ev;
use leptos::html::{Div, Span, Textarea};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::{Element, HtmlElement, ResizeObserver};
use ndekoui_leptos::icons::{ArrowUpIcon, CheckIcon, RotateCcwIcon, XIcon};
use ndekoui_leptos::motion::{
    BothNodes, EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopValue, PresenceMode, PresenceMotion,
    PresenceRow, Target, Transition, use_entering_presence_list, use_keyframe_loop, use_presence,
    use_row_presence,
};
use ndekoui_leptos::time::wait_ms;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use super::parts::use_autosize::use_autosize;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hidden_if, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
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

/// The Accept button, the only control of the bar with this shortcut.
const ACCEPT_SELECTOR: &str = "[aria-keyshortcuts=\"Tab\"]";

const BAR_GAP: f64 = 8.0;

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
#[derive(Clone, Copy)]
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

fn word_at(parts: &[DiffPart], index: usize) -> String {
    let part = parts.get(index);
    part.map(|found| found.word.clone()).unwrap_or_default()
}

fn slots_of(parts: &[DiffPart]) -> Vec<(usize, DiffKind)> {
    let numbered = parts.iter().enumerate();
    numbered.map(|(index, part)| (index, part.kind)).collect()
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

fn top_of(above: f64, below: f64) -> f64 {
    if above >= 0.0 {
        return above;
    }
    below
}

/// Centred over the first line of the phrase, above it when there is room
/// and below it otherwise, kept inside the piece.
fn place_of(container: &Element, bar: &HtmlElement, phrase: &Element) -> BarPlace {
    let frame = container.get_bounding_client_rect();
    let whole = phrase.get_bounding_client_rect();
    let lines = phrase.get_client_rects();
    let first_line = lines.get(0).unwrap_or_else(|| whole.clone());
    let line_centre = (first_line.left() + first_line.right()) / 2.0;
    let centre = line_centre - frame.left();
    let bar_width = f64::from(bar.offset_width());
    let bar_height = f64::from(bar.offset_height());
    let wanted_left = centre - bar_width / 2.0;
    let room = frame.width() - bar_width;
    let max_left = room.max(0.0);
    let floored_left = wanted_left.max(0.0);
    let left = floored_left.min(max_left);
    let first_line_top = first_line.top() - frame.top();
    let above = first_line_top - bar_height - BAR_GAP;
    let below = whole.bottom() - frame.top() + BAR_GAP;
    let top = top_of(above, below);
    BarPlace { left, top }
}

/// Places the bar when the three elements are still in the page. The place
/// is also written on the element itself, since the presence rewrites its
/// whole style while it enters or leaves.
fn place_bar(
    container: &Element,
    bar: &HtmlElement,
    phrase: &Element,
    place: RwSignal<Option<BarPlace>>,
) {
    let has_container = container.is_connected();
    let has_bar = bar.is_connected();
    let has_phrase = phrase.is_connected();
    let is_in_page = has_container && has_bar && has_phrase;
    if !is_in_page {
        return;
    }
    let next = place_of(container, bar, phrase);
    let style = HtmlElement::style(bar);
    let left = format!("{}px", next.left);
    let top = format!("{}px", next.top);
    let _ = style.set_property("left", &left);
    let _ = style.set_property("top", &top);
    let _ = place.try_set(Some(next));
}

/// Places the bar again when the piece or the bar changes size. Dropping
/// it stops watching.
struct BarWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn Fn()>,
}

impl BarWatch {
    fn start(
        container: Element,
        bar: HtmlElement,
        phrase: Element,
        place: RwSignal<Option<BarPlace>>,
    ) -> Option<Self> {
        let watched_container = container.clone();
        let watched_bar = bar.clone();
        let on_resize = Closure::<dyn Fn()>::new(move || {
            place_bar(&watched_container, &watched_bar, &phrase, place);
        });
        let callback = on_resize.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(callback).ok()?;
        observer.observe(&container);
        observer.observe(&bar);
        let watch = Self {
            observer,
            _on_resize: on_resize,
        };
        Some(watch)
    }
}

impl Drop for BarWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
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

/// A read-only textarea keeps no caret for Shift and the arrows, so the
/// text stays selectable and edits are refused instead.
fn refuse_edit(event: ev::InputEvent) {
    event.prevent_default();
}

fn is_accept_target(event: &ev::KeyboardEvent) -> bool {
    let Some(target) = event.target() else {
        return false;
    };
    let Ok(element) = target.dyn_into::<Element>() else {
        return false;
    };
    let shortcut = element.get_attribute("aria-keyshortcuts");
    shortcut.as_deref() == Some("Tab")
}

/// The piece's state and what changes it, as React's `RewriteInPlace`
/// keeps it.
#[derive(Clone, Copy)]
struct Rewriter {
    value: Signal<String>,
    on_value_change: Callback<String>,
    selection: RwSignal<Option<Range>>,
    mode: RwSignal<Mode>,
    instruction: RwSignal<String>,
    last_instruction: RwSignal<String>,
    proposal: RwSignal<String>,
    attempt: RwSignal<usize>,
    settled_range: RwSignal<Option<Range>>,
    timeouts: Timeouts,
    press: Callback<&'static str>,
    /// The number of the rewrite under way: a new ask or a discard moves
    /// it on, which drops the answer of the earlier one.
    request: StoredValue<u64>,
    is_demonstrated: Signal<bool>,
    textarea_ref: NodeRef<Textarea>,
    bar_ref: NodeRef<Div>,
    field_ref: NodeRef<leptos::html::Input>,
}

impl Rewriter {
    fn can_move_focus(self) -> bool {
        let is_demonstrated = self.is_demonstrated.get_untracked();
        !is_demonstrated
    }

    fn abort(self) {
        self.request.update_value(|number| *number += 1);
    }

    fn phrase(self) -> String {
        let range = self.selection.get_untracked();
        let text = self.value.get_untracked();
        pieces_of(&text, range).phrase
    }

    fn is_unchanged(self) -> bool {
        let phrase = self.phrase();
        let proposal = self.proposal.get_untracked();
        proposal.trim() == phrase.trim()
    }

    fn focus_bar(self) {
        let Some(bar) = self.bar_ref.get_untracked() else {
            return;
        };
        let _ = bar.focus();
    }

    fn focus_accept(self) {
        let Some(bar) = self.bar_ref.get_untracked() else {
            return;
        };
        let found = bar.query_selector(ACCEPT_SELECTOR).ok().flatten();
        let Some(accept) = found else {
            return;
        };
        let Ok(accept) = accept.dyn_into::<HtmlElement>() else {
            return;
        };
        let _ = accept.focus();
    }

    fn focus_field(self) {
        let Some(field) = self.field_ref.get_untracked() else {
            return;
        };
        let _ = field.focus();
    }

    fn place_caret(self, end: usize) {
        let Some(textarea) = self.textarea_ref.get_untracked() else {
            return;
        };
        let text = self.value.get_untracked();
        let offset = offset_of(&text, end);
        let _ = textarea.focus();
        let _ = textarea.set_selection_range(offset, offset);
    }

    fn focus_review(self, next: &str, asked: &str) {
        let is_same = next.trim() == asked.trim();
        if is_same {
            self.focus_bar();
            return;
        }
        self.focus_accept();
    }

    fn ask_for(self, text: &str, take: usize) {
        let Some(range) = self.selection.get_untracked() else {
            return;
        };
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return;
        }
        self.abort();
        let token = self.request.get_value();
        let value = self.value.get_untracked();
        let phrase = slice_chars(&value, range.start, range.end).to_string();
        let asked = phrase.clone();
        self.last_instruction.set(trimmed.to_string());
        self.attempt.set(take);
        self.mode.set(Mode::Rewriting);
        let can_move_focus = self.can_move_focus();
        if can_move_focus {
            self.focus_bar();
        }
        let request = RewriteRequest {
            phrase,
            instruction: trimmed.to_string(),
            attempt: take,
        };
        spawn_local(async move {
            let next = demo_rewrite(request).await;
            let is_current = self.request.try_get_value() == Some(token);
            if !is_current {
                return;
            }
            self.proposal.set(next.clone());
            self.mode.set(Mode::Review);
            if can_move_focus {
                request_animation_frame(move || self.focus_review(&next, &asked));
            }
        });
    }

    fn submit_field(self) {
        let instruction = self.instruction.get_untracked();
        self.ask_for(&instruction, 1);
    }

    fn try_again(self) {
        let next_attempt = self.attempt.get_untracked() + 1;
        let instruction = self.last_instruction.get_untracked();
        self.ask_for(&instruction, next_attempt);
    }

    fn close_bar(self) {
        self.abort();
        self.timeouts.clear_all();
        let range = self.selection.get_untracked();
        let end = range.map_or(0, |current| current.end);
        self.selection.set(None);
        self.mode.set(Mode::Idle);
        self.proposal.set(String::new());
        self.instruction.set(String::new());
        if !self.can_move_focus() {
            return;
        }
        request_animation_frame(move || self.place_caret(end));
    }

    fn discard(self) {
        self.abort();
        self.mode.set(Mode::Idle);
        self.proposal.set(String::new());
        if !self.can_move_focus() {
            return;
        }
        request_animation_frame(move || self.focus_field());
    }

    fn accept(self) {
        let is_reviewing = self.mode.get_untracked() == Mode::Review;
        let is_unchanged = self.is_unchanged();
        let can_accept = is_reviewing && !is_unchanged;
        if !can_accept {
            return;
        }
        let Some(range) = self.selection.get_untracked() else {
            return;
        };
        let text = self.value.get_untracked();
        let pieces = pieces_of(&text, Some(range));
        let proposal = self.proposal.get_untracked();
        let start = range.start;
        let end = start + proposal.chars().count();
        let next_value = format!("{}{proposal}{}", pieces.before, pieces.after);
        let can_move_focus = self.can_move_focus();
        self.mode.set(Mode::Accepting);
        self.timeouts.schedule(
            move || {
                self.on_value_change.run(next_value);
                self.settled_range.set(Some(Range { start, end }));
                self.mode.set(Mode::Settling);
            },
            ACCEPT_FADE_MS,
        );
        self.timeouts.schedule(
            move || {
                self.settled_range.set(None);
                self.selection.set(None);
                self.proposal.set(String::new());
                self.instruction.set(String::new());
                self.mode.set(Mode::Idle);
                if !can_move_focus {
                    return;
                }
                request_animation_frame(move || self.place_caret(end));
            },
            ACCEPT_FADE_MS + SETTLE_MS,
        );
    }

    fn select_phrase(self, start: usize, end: usize) {
        let is_idle = self.mode.get_untracked() == Mode::Idle;
        if !is_idle {
            return;
        }
        let text = self.value.get_untracked();
        let range = phrase_range_of(&text, start, end);
        let current = self.selection.get_untracked();
        if range == current {
            return;
        }
        self.selection.set(range);
    }

    fn read_selection(self) {
        let Some(textarea) = self.textarea_ref.get_untracked() else {
            return;
        };
        let start = textarea.selection_start().ok().flatten().unwrap_or(0);
        let end = textarea.selection_end().ok().flatten().unwrap_or(0);
        let text = self.value.get_untracked();
        let from = char_index_of(&text, start);
        let to = char_index_of(&text, end);
        self.select_phrase(from, to);
    }

    fn show_review(self, review: RewriteReview) {
        self.abort();
        self.timeouts.clear_all();
        self.selection.set(Some(Range {
            start: review.start,
            end: review.end,
        }));
        self.last_instruction.set(review.instruction.to_string());
        self.proposal.set(review.proposal.to_string());
        self.instruction.set(String::new());
        self.attempt.set(1);
        self.settled_range.set(None);
        self.mode.set(Mode::Review);
    }

    fn handle_keys(self, event: &ev::KeyboardEvent) {
        let key = event.key();
        let is_escape = key == "Escape";
        let is_tab = key == "Tab";
        let is_plain_tab = is_tab && !event.shift_key();
        let is_on_accept = is_accept_target(event);
        let is_accept_key = is_plain_tab && is_on_accept;
        let current = self.mode.get_untracked();
        let is_reviewing = current == Mode::Review;
        let is_rewriting = current == Mode::Rewriting;
        let has_selection = self.selection.with_untracked(Option::is_some);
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
#[derive(Clone, Copy)]
struct RewriteHandle {
    rewriter: StoredValue<Option<Rewriter>>,
}

impl Default for RewriteHandle {
    fn default() -> Self {
        Self {
            rewriter: StoredValue::new(None),
        }
    }
}

impl RewriteHandle {
    fn act(&self, run: impl FnOnce(Rewriter)) {
        let Some(rewriter) = self.rewriter.get_value() else {
            return;
        };
        run(rewriter);
    }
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

async fn demo_rewrite(request: RewriteRequest) -> String {
    wait_ms(THINKING_MS).await;
    let kind = kind_of(&request.instruction);
    let prepared = prepared_take(&request.phrase, kind, request.attempt);
    if let Some(prepared) = prepared {
        return prepared;
    }
    rule_take(&request.phrase, kind, request.attempt)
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

/// An added word, which rises in once, after the words added before it.
#[component]
fn ArrivingWord(presence: PresenceRow, word: Signal<String>, delay: f64) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || arrival_motion_of(should_reduce_motion.get(), delay));
    let arrival = use_row_presence(presence, motion);
    view! {
        <ins node_ref=arrival.node() class=ADDED_WORD style=move || arrival.style()>
            {word}
        </ins>
    }
}

/// An added word, which enters as it mounts.
#[component]
fn AddedWord(word: Signal<String>, delay: f64) -> impl IntoView {
    let list = use_entering_presence_list(vec![()], |_: &()| (), PresenceMode::Sync);
    view! {
        <For each=move || list.rows() key=|row| row.key let:row>
            <ArrivingWord presence=row.presence word=word delay=delay />
        </For>
    }
}

/// One word of the change, with the space before it.
#[component]
fn TrackedWord(
    place: (usize, DiffKind),
    parts: Signal<Vec<DiffPart>>,
    is_accepting: Signal<bool>,
) -> impl IntoView {
    let (index, kind) = place;
    let word = Signal::derive(move || parts.with(|all| word_at(all, index)));
    let space = space_before(index);
    match kind {
        DiffKind::Removed => view! {
            <span>
                {space}
                <del class=REMOVED_WORD style=move || removed_style_of(is_accepting.get())>
                    {word}
                </del>
            </span>
        }
        .into_any(),
        DiffKind::Added => {
            let delay = parts.with_untracked(|all| arrival_delay_of(all, index));
            view! {
                <span>{space}<AddedWord word=word delay=delay /></span>
            }
            .into_any()
        }
        DiffKind::Same => view! { <span>{space}{word}</span> }.into_any(),
    }
}

/// The phrase as a tracked change: removed words struck through, added
/// words underlined and arriving one after the other.
#[component]
fn TrackedChange(
    parts: Signal<Vec<DiffPart>>,
    is_accepting: Signal<bool>,
    phrase_ref: NodeRef<Span>,
) -> impl IntoView {
    let slots = move || parts.with(|all| slots_of(all));
    view! {
        <span node_ref=phrase_ref>
            <For each=slots key=|place| *place let:place>
                <TrackedWord place=place parts=parts is_accepting=is_accepting />
            </For>
        </span>
    }
}

/// The text once a rewrite lands, the new words fading from the change's
/// colour to the text's.
#[component]
fn SettledText(value: Signal<String>, range: RwSignal<Option<Range>>) -> impl IntoView {
    move || {
        let text = value.get();
        let Some(range) = range.get() else {
            return text.into_any();
        };
        let before = slice_chars(&text, 0, range.start).to_string();
        let accepted = slice_chars(&text, range.start, range.end).to_string();
        let after = slice_chars(&text, range.end, usize::MAX).to_string();
        view! {
            {before}
            <span class=SETTLED_WORDS>{accepted}</span>
            {after}
        }
        .into_any()
    }
}

/// The answer to look over: discard, try again, or accept.
#[component]
fn ReviewActions(
    rewriter: Rewriter,
    is_unchanged: Signal<bool>,
    pressed: Signal<Option<&'static str>>,
) -> impl IntoView {
    let is_changed = move || !is_unchanged.get();
    let accept_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(ACCEPT_KEY);
        cn(&["ms-auto", pressed_solid_of(is_pressed)])
    });
    view! {
        <div class="flex flex-wrap items-center gap-1">
            <Show when=move || is_unchanged.get()>
                <p class="text-muted-foreground w-full px-1.5 pb-1 text-xs">
                    "This already reads well"
                </p>
            </Show>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                on_click=Callback::new(move |_| rewriter.discard())
                attr:aria-keyshortcuts="Escape"
                class="text-muted-foreground"
            >
                <XIcon />
                "Discard"
            </Button>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                on_click=Callback::new(move |_| rewriter.try_again())
                class="text-muted-foreground"
            >
                <RotateCcwIcon />
                "Try again"
            </Button>
            <Show when=is_changed>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    on_click=Callback::new(move |_| rewriter.accept())
                    attr:aria-keyshortcuts="Tab"
                    class=accept_class
                >
                    <CheckIcon />
                    "Accept"
                    <span class="text-primary-foreground/70 text-[11px] font-normal">"Tab"</span>
                </Button>
            </Show>
        </div>
    }
    .into_any()
}

/// The quick asks and the field for any other ask.
#[component]
fn AskForm(rewriter: Rewriter, pressed: Signal<Option<&'static str>>) -> impl IntoView {
    let instruction = rewriter.instruction;
    let typed = Signal::derive(move || instruction.get());
    let cannot_send = Signal::derive(move || instruction.with(|text| text.trim().is_empty()));
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        rewriter.submit_field();
    };
    view! {
        <div class="flex flex-col gap-1.5">
            <div class="flex flex-wrap gap-1">
                {QUICK_ASKS
                    .into_iter()
                    .map(|ask| {
                        let class = Signal::derive(move || {
                            let is_pressed = pressed.get() == Some(ask);
                            pressed_quiet_of(is_pressed).to_string()
                        });
                        view! {
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Sm
                                on_click=Callback::new(move |_| rewriter.ask_for(ask, 1))
                                class=class
                            >
                                {ask}
                            </Button>
                        }
                    })
                    .collect_view()}
            </div>
            <form on:submit=submit class="relative">
                <Input
                    node_ref=rewriter.field_ref
                    value=typed
                    on_value_change=Callback::new(move |next: String| instruction.set(next))
                    attr:aria-label="How should it read?"
                    attr:placeholder="How should it read?"
                    class="pe-9"
                />
                <Button
                    r#type="submit"
                    size=ButtonSize::IconSm
                    attr:aria-label="Rewrite"
                    disabled=cannot_send
                    class="absolute end-0.5 top-1/2 size-7 -translate-y-1/2"
                >
                    <ArrowUpIcon />
                </Button>
            </form>
        </div>
    }
    .into_any()
}

fn bar_content_of(
    mode: Mode,
    rewriter: Rewriter,
    is_unchanged: Signal<bool>,
    pressed: Signal<Option<&'static str>>,
) -> AnyView {
    let is_demonstrated = rewriter.is_demonstrated;
    match mode {
        Mode::Review => view! {
            <ReviewActions rewriter=rewriter is_unchanged=is_unchanged pressed=pressed />
        }
        .into_any(),
        Mode::Accepting => view! {
            <p class="text-muted-foreground flex h-7 items-center gap-2 px-2 text-xs">
                <CheckIcon class="text-success-foreground size-3.5" />
                "Accepted"
            </p>
        }
        .into_any(),
        Mode::Rewriting => view! {
            <p
                aria-hidden=move || hidden_text_of(is_demonstrated.get())
                class="flex h-7 items-center px-2"
            >
                <TextLoader text="Rewriting" size=LoaderSize::Sm />
            </p>
        }
        .into_any(),
        Mode::Idle => view! { <AskForm rewriter=rewriter pressed=pressed /> }.into_any(),
        Mode::Settling => ().into_any(),
    }
}

/// Rewrites a phrase in place: the selection gets a tint and a bar of
/// quick asks, the answer shows as a tracked change, and accepting it
/// writes it into the text.
#[component]
fn RewriteInPlace(
    #[prop(into)] value: Signal<String>,
    on_value_change: Callback<String>,
    label: &'static str,
    default_review: RewriteReview,
    handle: RewriteHandle,
    #[prop(into)] is_demonstrated: Signal<bool>,
) -> impl IntoView {
    let (pressed, press) = use_press::<&'static str>();
    let rewriter = Rewriter {
        value,
        on_value_change,
        selection: RwSignal::new(Some(Range {
            start: default_review.start,
            end: default_review.end,
        })),
        mode: RwSignal::new(Mode::Review),
        instruction: RwSignal::new(String::new()),
        last_instruction: RwSignal::new(default_review.instruction.to_string()),
        proposal: RwSignal::new(default_review.proposal.to_string()),
        attempt: RwSignal::new(1),
        settled_range: RwSignal::new(None),
        timeouts: use_timeouts(),
        press,
        request: StoredValue::new(0),
        is_demonstrated,
        textarea_ref: NodeRef::new(),
        bar_ref: NodeRef::new(),
        field_ref: NodeRef::new(),
    };
    handle.rewriter.set_value(Some(rewriter));
    let Rewriter {
        selection,
        mode,
        proposal,
        settled_range,
        textarea_ref,
        bar_ref,
        ..
    } = rewriter;
    let container_ref = NodeRef::<Div>::new();
    let phrase_ref = NodeRef::<Span>::new();
    let place = RwSignal::new(None::<BarPlace>);
    let hint_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_accepting = Signal::derive(move || mode.get() == Mode::Accepting);
    let is_settling = Signal::derive(move || mode.get() == Mode::Settling);
    let shows_change = Signal::derive(move || shows_change_in(mode.get()));
    let shows_textarea = Signal::derive(move || shows_textarea_in(mode.get()));
    let has_selection = Signal::derive(move || selection.with(Option::is_some));
    let shows_bar = Signal::derive(move || {
        let has_phrase = has_selection.get();
        let is_landing = is_settling.get();
        has_phrase && !is_landing
    });
    let pieces = Memo::new(move |_| {
        let range = selection.get();
        value.with(|text| pieces_of(text, range))
    });
    let parts = Memo::new(move |_| {
        let phrase = pieces.with(|current| current.phrase.clone());
        proposal.with(|proposed| diff_words(&phrase, proposed))
    });
    let parts = Signal::from(parts);
    let is_unchanged = Memo::new(move |_| {
        let phrase = pieces.with(|current| current.phrase.clone());
        proposal.with(|proposed| proposed.trim() == phrase.trim())
    });
    let is_unchanged = Signal::from(is_unchanged);
    let spoken = Signal::derive(move || {
        let announcement =
            proposal.with(|proposed| announcement_of(mode.get(), proposed, is_unchanged.get()));
        spoken_unless(is_demonstrated.get(), &announcement).to_string()
    });
    let pulse = Signal::derive(move || pulse_of(mode.get() == Mode::Rewriting));
    let looped = use_keyframe_loop(pulse);
    let bar_motion =
        Signal::derive(move || bar_motion_of(should_reduce_motion.get(), is_demonstrated.get()));
    let bar = use_presence(shows_bar, bar_motion);
    // A leaving bar keeps showing what it showed.
    let bar_mode = Memo::new(move |previous: Option<&Mode>| {
        let current = mode.get();
        let is_shown = shows_bar.get();
        let Some(previous) = previous.copied() else {
            return current;
        };
        if is_shown {
            return current;
        }
        previous
    });
    use_autosize(textarea_ref, value, 1000.0);

    // The bar sits over the phrase. Each presence state also runs it, a
    // frame later, since the presence writes the bare look as it moves.
    Effect::new(move |_| {
        selection.track();
        mode.track();
        proposal.track();
        value.track();
        let _ = bar.style();
        let Some(container) = container_ref.get() else {
            return;
        };
        let Some(bar_element) = bar_ref.get() else {
            return;
        };
        let Some(phrase) = phrase_ref.get() else {
            return;
        };
        let container: Element = container.into();
        let bar_element: HtmlElement = bar_element.into();
        let phrase: Element = phrase.into();
        let placed_container = container.clone();
        let placed_bar = bar_element.clone();
        let placed_phrase = phrase.clone();
        request_animation_frame(move || {
            place_bar(&placed_container, &placed_bar, &placed_phrase, place);
        });
        let watch = BarWatch::start(container, bar_element, phrase, place);
        // Owned by this run of the effect, so the watch is dropped, which
        // stops it, when the effect runs again or goes away.
        StoredValue::new_local(watch);
    });

    let described_by = hint_id.clone();
    let field = move || {
        let described_by = described_by.clone();
        view! {
            <div class="relative">
                <div aria-hidden="true" class=MIRROR>
                    {move || pieces.with(|current| current.before.clone())}
                    <Show when=move || has_selection.get()>
                        <span node_ref=BothNodes(phrase_ref, looped) class=PHRASE_TINT>
                            {move || pieces.with(|current| current.phrase.clone())}
                        </span>
                    </Show>
                    {move || pieces.with(|current| current.after.clone())}
                </div>
                <textarea
                    node_ref=textarea_ref
                    aria-readonly="true"
                    inputmode="none"
                    prop:value=move || value.get()
                    on:select=move |_| rewriter.read_selection()
                    on:keyup=move |_| rewriter.read_selection()
                    on:mouseup=move |_| rewriter.read_selection()
                    on:beforeinput=refuse_edit
                    aria-label=label
                    aria-describedby=described_by
                    class=FIELD
                ></textarea>
            </div>
        }
        .into_any()
    };
    let change = move || {
        view! {
            <div class=STILL_TEXT>
                <Show when=move || shows_change.get()>
                    {move || pieces.with(|current| current.before.clone())}
                    <TrackedChange parts=parts is_accepting=is_accepting phrase_ref=phrase_ref />
                    {move || pieces.with(|current| current.after.clone())}
                </Show>
                <Show when=move || is_settling.get()>
                    <SettledText value=value range=settled_range />
                </Show>
            </div>
        }
        .into_any()
    };
    let bar_content = move || {
        let current = bar_mode.get();
        bar_content_of(current, rewriter, is_unchanged, pressed)
    };
    let bar_style = move || bar_style_of(bar.style(), place.get());

    view! {
        <div
            node_ref=container_ref
            on:keydown=move |event| rewriter.handle_keys(&event)
            class="relative -mx-1"
        >
            <AnimatedSize>
                <Show when=move || shows_textarea.get() fallback=change>
                    {field()}
                </Show>
            </AnimatedSize>
            <Show when=move || bar.is_mounted()>
                <div
                    node_ref=BothNodes(bar_ref, bar.node())
                    tabindex="-1"
                    role="group"
                    aria-label="Rewrite the selected phrase"
                    class=BAR
                    style=bar_style
                >
                    <AnimatedSize>{bar_content}</AnimatedSize>
                </div>
            </Show>
            <p id=hint_id class="sr-only">
                "Select a phrase with the mouse or with Shift and the arrow keys, then press Tab to reach the rewrite bar."
            </p>
            <LiveRegion message=spoken />
        </div>
    }
    .into_any()
}

fn select_next(letter: RwSignal<String>, rewriter: RewriteHandle, phrase: &'static str) {
    let text = letter.get_untracked();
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
    letter: RwSignal<String>,
    rewriter: RewriteHandle,
    press: Callback<&'static str>,
) -> Vec<AutoplayStep> {
    let (phrase, ask) = NEXT_REWRITES[round % NEXT_REWRITES.len()];
    let thinking = (THINKING_MS + 2600) as f64;
    vec![
        AutoplayStep::new(2200.0, move || {
            rewriter.act(|actions| actions.press.run(ACCEPT_KEY));
        }),
        AutoplayStep::new(PRESS_LEAD, move || rewriter.act(Rewriter::accept)),
        AutoplayStep::new(2000.0, move || select_next(letter, rewriter, phrase)),
        AutoplayStep::new(1300.0, move || {
            rewriter.act(|actions| actions.press.run(ask));
        }),
        AutoplayStep::new(PRESS_LEAD, move || {
            rewriter.act(|actions| actions.ask_for(ask, 1));
        }),
        AutoplayStep::new(thinking, move || {
            rewriter.act(|actions| actions.press.run(ACCEPT_KEY));
        }),
        AutoplayStep::new(PRESS_LEAD, move || rewriter.act(Rewriter::accept)),
        AutoplayStep::new(2000.0, move || press.run(START_OVER_KEY)),
        AutoplayStep::new(PRESS_LEAD, move || letter.set(LETTER.to_string())),
        AutoplayStep::new(300.0, hold),
    ]
}

/// A letter whose phrases are rewritten in place: select a phrase, pick a
/// quick ask, then accept the tracked change.
#[component]
pub fn Prompt06() -> impl IntoView {
    let letter = RwSignal::new(LETTER.to_string());
    let round = RwSignal::new(0usize);
    let rewriter = RewriteHandle::default();
    let (pressed, press) = use_press::<&'static str>();
    let is_edited = move || letter.with(|text| text != LETTER);
    let reset_demo = move || {
        letter.set(LETTER.to_string());
        rewriter.act(|actions| actions.show_review(first_review()));
        round.update(|current| *current += 1);
    };
    let steps = Signal::derive(move || steps_of_round(round.get(), letter, rewriter, press));
    let options = AutoplayOptions::new()
        .loop_after(2200.0)
        .on_reset(reset_demo);
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    let change_letter = Callback::new(move |next: String| letter.set(next));
    let start_over_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(START_OVER_KEY);
        cn(&["text-muted-foreground", pressed_quiet_of(is_pressed)])
    });

    view! {
        <div node_ref=demo.node_ref class="flex w-full max-w-[30rem] flex-col gap-3">
            <div class="bg-card hairline-ring ring-border flex flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                <div class="flex items-baseline justify-between gap-3">
                    <p class="text-sm font-medium">"Credit request to Brightmoor"</p>
                    <p class="text-muted-foreground text-xs">"Draft"</p>
                </div>
                <RewriteInPlace
                    value=letter
                    on_value_change=change_letter
                    label="Credit request to Brightmoor"
                    default_review=first_review()
                    handle=rewriter
                    is_demonstrated=demo.is_autoplaying
                />
            </div>
            <div class="flex min-h-7 items-center justify-between gap-3 px-1">
                <p class="text-muted-foreground text-xs">
                    "Select a phrase, or use Shift and the arrows"
                </p>
                <Show when=is_edited>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=Callback::new(move |_| letter.set(LETTER.to_string()))
                        class=start_over_class
                    >
                        <RotateCcwIcon />
                        "Start over"
                    </Button>
                </Show>
            </div>
        </div>
    }
}
