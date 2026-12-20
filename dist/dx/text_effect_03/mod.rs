use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, ChevronUpIcon, SearchIcon, XIcon};
use ndekoui_dioxus::motion::{
    PresenceRow, Transition, TravelGroup, use_row_presence, use_swap, use_travel, use_travel_group,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use self::parts::use_hover::use_hover;
use crate::components::motion_number::MotionNumber;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_timeouts::{Timeouts, use_timeouts};
use crate::components::demonstration::{
    PRESS_LEAD_MS, key_delay_of, prefixes_of, pressed_quiet_of, use_press,
};
use crate::components::motion_presets::{fade_presence, spring_of};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;
use crate::components::kbd::{Kbd, KbdGroup};
use crate::components::live_region::LiveRegion;

/// A control of the find bar a demonstration can press.
#[derive(Clone, Copy, Debug, PartialEq)]
enum FindControl {
    Open,
    Previous,
    Next,
    Close,
}

/// Which way a step carries the plate: to the next match or to the one
/// before.
#[derive(Clone, Copy, Debug, PartialEq)]
enum StepDirection {
    Forward,
    Back,
}

#[derive(Clone, Debug, PartialEq)]
enum Piece {
    Text(String),
    Match { text: String, order: usize },
}

#[derive(Clone, Debug, Default, PartialEq)]
struct SentenceLayout {
    pieces: Vec<Piece>,
    has_match: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct ArticleLayout {
    title: Vec<SentenceLayout>,
    paragraphs: Vec<Vec<SentenceLayout>>,
    total: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Search {
    query: String,
    /// The match the plate is on, counted from 0 in the order of the page.
    active: usize,
}

/// Where the focus goes once the bar has changed, after a person opened or
/// closed it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum FocusAfter {
    Field,
    Opener,
}

/// A count is said once the person stops typing, not on every key.
const COUNT_SAID_AFTER_MS: u64 = 500;

const COMMAND: &str = "⌘";

const CONTROL: &str = "Ctrl";

const SENTENCE_STOPS: [char; 3] = ['.', '!', '?'];

/// A closing quote or bracket stays with the sentence it closes.
const SENTENCE_CLOSERS: [char; 4] = ['"', '\'', ')', ']'];

const FIND_CLOSED: &str = "Find closed";

const SENTENCE: &str =
    "transition-opacity duration-300 ease-(--ease-out-strong) data-[dimmed=true]:opacity-30";

const MARK: &str = "bg-primary/15 text-foreground relative isolate rounded-[3px]";

const PLATE: &str = "bg-primary/30 absolute -inset-x-[3px] -inset-y-px -z-10 rounded-[5px]";

const COUNT: &str =
    "text-muted-foreground flex w-[4.75rem] shrink-0 justify-center text-xs tabular-nums";

const FRAME: &str = "bg-foreground/[0.03] focus-visible:ring-ring/25 relative max-h-48 overflow-y-auto rounded-xl px-4 py-3 text-[13px] leading-relaxed outline-none focus-visible:ring-[3px]";

/// Whether the page runs on an Apple system.
const IS_APPLE: &str = r#"
return /Mac|iPhone|iPad|iPod/.test(navigator.userAgent);
"#;

/// Focuses the find field and selects its text. It takes the id of the
/// article's title: the article sits beside the bar in the piece.
const FOCUS_FIELD: &str = r#"
const titleId = await dioxus.recv();
requestAnimationFrame(() => {
  const title = document.getElementById(titleId);
  const piece = title?.parentElement?.parentElement;
  const field = piece?.querySelector("input");
  if (!field) {
    return;
  }
  field.focus();
  field.select();
});
"#;

/// Brings the match the plate is on into the frame, scrolling the frame
/// alone and never the page: a match closer than 24px to its edge is
/// scrolled into the middle. It takes the id of the article's title and
/// the scroll behavior.
const REVEAL_ACTIVE_MATCH: &str = r#"
const [titleId, behavior] = await dioxus.recv();
requestAnimationFrame(() => {
  const title = document.getElementById(titleId);
  const frame = title?.parentElement;
  const mark = frame?.querySelector("[data-active-match]");
  if (!mark) {
    return;
  }
  const top = mark.offsetTop;
  const bottom = top + mark.offsetHeight;
  const viewTop = frame.scrollTop + 24;
  const frameBottom = frame.scrollTop + frame.clientHeight;
  const viewBottom = frameBottom - 24;
  const isAbove = top < viewTop;
  const isBelow = bottom > viewBottom;
  const isHidden = isAbove || isBelow;
  if (!isHidden) {
    return;
  }
  const halfFrame = frame.clientHeight / 2;
  const halfMark = mark.offsetHeight / 2;
  const middle = top - halfFrame + halfMark;
  const clamped = Math.max(0, middle);
  frame.scrollTo({ top: clamped, behavior });
});
"#;

fn is_stop(letter: char) -> bool {
    SENTENCE_STOPS.contains(&letter)
}

fn is_body(letter: char) -> bool {
    !is_stop(letter)
}

fn is_closer(letter: char) -> bool {
    SENTENCE_CLOSERS.contains(&letter)
}

fn is_space(letter: char) -> bool {
    letter.is_whitespace()
}

/// Where the run of letters that `passes` takes, from `start`, ends.
fn run_end_of(letters: &[char], start: usize, passes: fn(char) -> bool) -> usize {
    let rest = letters.get(start..).unwrap_or_default();
    let length = rest.iter().take_while(|letter| passes(**letter)).count();
    start + length
}

/// Where the sentence that starts at `start` ends, as the pattern
/// `[^.!?]+[.!?]+["')\]]*\s*|[^.!?]+$` reads it: its stop, any closing
/// quote or bracket and the space after it. None when no sentence starts
/// there.
fn sentence_end_of(letters: &[char], start: usize) -> Option<usize> {
    let body_end = run_end_of(letters, start, is_body);
    if body_end == start {
        return None;
    }
    let stops_end = run_end_of(letters, body_end, is_stop);
    let closers_end = run_end_of(letters, stops_end, is_closer);
    let end = run_end_of(letters, closers_end, is_space);
    Some(end)
}

fn sentences_of(text: &str) -> Vec<String> {
    let letters: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let mut start = 0;
    while start < letters.len() {
        let Some(end) = sentence_end_of(&letters, start) else {
            start += 1;
            continue;
        };
        let sentence: String = letters[start..end].iter().collect();
        found.push(sentence);
        start = end;
    }
    if found.is_empty() {
        return vec![text.to_string()];
    }
    found
}

/// Whether lowering the sentence kept every letter in its place, so a
/// place found in the lowered text is the same place in the sentence.
fn keeps_indexes(sentence: &str, haystack: &str) -> bool {
    let is_same_length = sentence.len() == haystack.len();
    let sentence_starts = sentence.char_indices().map(|(at, _)| at);
    let haystack_starts = haystack.char_indices().map(|(at, _)| at);
    is_same_length && sentence_starts.eq(haystack_starts)
}

/// The sentence cut into plain text and matches, each match numbered in
/// the order of the page from `first_order`.
fn pieces_of(sentence: &str, needle: &str, first_order: usize) -> Vec<Piece> {
    let haystack = sentence.to_lowercase();
    let has_needle = !needle.is_empty();
    let can_match = has_needle && keeps_indexes(sentence, &haystack);
    if !can_match {
        return vec![Piece::Text(sentence.to_string())];
    }
    let mut pieces = Vec::new();
    let mut from = 0;
    let mut order = first_order;
    while let Some(found) = haystack[from..].find(needle) {
        let at = from + found;
        if at > from {
            let text = sentence[from..at].to_string();
            pieces.push(Piece::Text(text));
        }
        let end = at + needle.len();
        let text = sentence[at..end].to_string();
        pieces.push(Piece::Match { text, order });
        order += 1;
        from = end;
    }
    if from < sentence.len() {
        let text = sentence[from..].to_string();
        pieces.push(Piece::Text(text));
    }
    pieces
}

fn is_match(piece: &Piece) -> bool {
    matches!(piece, Piece::Match { .. })
}

fn match_count_of(pieces: &[Piece]) -> usize {
    pieces.iter().filter(|piece| is_match(piece)).count()
}

/// Lays out a block of text as sentences, numbering its matches from
/// `first_order`; hands back the next number too.
fn block_layout_of(text: &str, needle: &str, first_order: usize) -> (Vec<SentenceLayout>, usize) {
    let mut sentences = Vec::new();
    let mut order = first_order;
    for sentence in sentences_of(text) {
        let pieces = pieces_of(&sentence, needle, order);
        let count = match_count_of(&pieces);
        order += count;
        let has_match = count > 0;
        sentences.push(SentenceLayout { pieces, has_match });
    }
    (sentences, order)
}

fn article_layout_of(title: &str, paragraphs: &[&str], query: &str) -> ArticleLayout {
    let needle = query.to_lowercase();
    let (title_sentences, after_title) = block_layout_of(title, &needle, 0);
    let mut laid_paragraphs = Vec::new();
    let mut order = after_title;
    for paragraph in paragraphs {
        let (sentences, next_order) = block_layout_of(paragraph, &needle, order);
        laid_paragraphs.push(sentences);
        order = next_order;
    }
    ArticleLayout {
        title: title_sentences,
        paragraphs: laid_paragraphs,
        total: order,
    }
}

/// The match after `shown`, or the one before, going round the ends.
/// `total` is never 0 here.
fn stepped_of(shown: usize, direction: StepDirection, total: usize) -> usize {
    match direction {
        StepDirection::Forward => {
            let next = shown + 1;
            next % total
        }
        StepDirection::Back => {
            let before = shown + total - 1;
            before % total
        }
    }
}

fn active_of(search: &Search, total: usize) -> usize {
    if total == 0 {
        return 0;
    }
    let last = total - 1;
    search.active.min(last)
}

fn stepped_search_of(current: &Search, direction: StepDirection, total: usize) -> Search {
    if total == 0 {
        return current.clone();
    }
    let shown = active_of(current, total);
    let active = stepped_of(shown, direction, total);
    let query = current.query.clone();
    Search { query, active }
}

fn count_sentence_of(total: usize) -> String {
    if total == 0 {
        return "No matches".to_string();
    }
    if total == 1 {
        return "1 match".to_string();
    }
    format!("{total} matches")
}

fn scroll_behavior_of(is_still: bool) -> &'static str {
    if is_still {
        return "auto";
    }
    "smooth"
}

fn modifier_of(is_apple: bool) -> &'static str {
    if is_apple {
        return COMMAND;
    }
    CONTROL
}

fn direction_of_enter(is_shift: bool) -> StepDirection {
    if is_shift {
        return StepDirection::Back;
    }
    StepDirection::Forward
}

fn pressed_class_of(pressed: Option<FindControl>, control: FindControl) -> String {
    let is_pressed = pressed == Some(control);
    let classes = pressed_quiet_of(is_pressed);
    classes.to_string()
}

fn active_mark_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("true");
    }
    None
}

/// The plate drawn in a match: one key while the search is on it, so a
/// new search or a new match draws the plate again and it travels, as
/// motion's `layoutDependency`.
fn plate_keys_of(is_active: bool, plate_key: &str) -> Vec<String> {
    if is_active {
        return vec![plate_key.to_string()];
    }
    Vec::new()
}

async fn reads_apple() -> bool {
    let asking = document::eval(IS_APPLE);
    let answer = asking.join::<bool>().await;
    answer.unwrap_or(false)
}

/// The key that goes with F to find in a page: Command on Apple systems,
/// Control elsewhere. The server and the first render say Control.
fn use_find_modifier() -> &'static str {
    let mut is_apple = use_signal(|| false);
    // Effects run after mount, and never on the server.
    use_effect(move || {
        spawn(async move {
            let found = reads_apple().await;
            is_apple.set(found);
        });
    });
    modifier_of(is_apple())
}

fn focus_field(title_id: String) {
    let script = document::eval(FOCUS_FIELD);
    let _ = script.send(title_id);
}

fn reveal_active_match(title_id: &str, behavior: &str) {
    let script = document::eval(REVEAL_ACTIVE_MATCH);
    let _ = script.send((title_id, behavior));
}

/// Moves the focus to the element that just mounted.
fn focus_mounted(event: MountedEvent) {
    spawn(async move {
        let _ = event.set_focus(true).await;
    });
}

fn is_f_key(key: &Key) -> bool {
    let Key::Character(text) = key else {
        return false;
    };
    text.to_lowercase() == "f"
}

fn is_find_shortcut(event: &KeyboardEvent) -> bool {
    let modifiers = event.modifiers();
    let has_modifier = modifiers.meta() || modifiers.ctrl();
    let is_f = is_f_key(&event.key());
    is_f && has_modifier
}

/// What the find bar holds and what it does, shared by its rows through
/// the context and by its handle.
#[derive(Clone, Copy)]
struct Finder {
    title: &'static str,
    paragraphs: &'static [&'static str],
    title_id: CopyValue<String>,
    is_open: Signal<bool>,
    search: Signal<Search>,
    announcement: Signal<String>,
    layout: Memo<ArticleLayout>,
    focus_after: CopyValue<Option<FocusAfter>>,
    count_timer: Timeouts,
}

impl Finder {
    fn total(&self) -> usize {
        self.layout.read().total
    }

    fn active(&self) -> usize {
        let total = self.total();
        active_of(&self.search.read(), total)
    }

    fn query(&self) -> String {
        self.search.read().query.clone()
    }

    fn has_query(&self) -> bool {
        let query = self.query();
        !query.is_empty()
    }

    fn is_searching(&self) -> bool {
        let has_query = self.has_query();
        let has_matches = self.total() > 0;
        has_query && has_matches
    }

    fn has_no_match(&self) -> bool {
        let has_query = self.has_query();
        let has_none = self.total() == 0;
        has_query && has_none
    }

    fn open(&self) {
        let mut is_open = self.is_open;
        is_open.set(true);
    }

    /// Puts this text in the find field, as typed.
    fn type_query(&self, query: String) {
        let mut search = self.search;
        search.set(Search { query, active: 0 });
    }

    /// Carries the plate to the next match, or to the one before.
    fn step(&self, direction: StepDirection) {
        let title = self.title;
        let paragraphs = self.paragraphs;
        let mut search = self.search;
        search.with_mut(|current| {
            let total = article_layout_of(title, paragraphs, &current.query).total;
            *current = stepped_search_of(current, direction, total);
        });
    }

    fn close(&self) {
        self.count_timer.clear_all();
        let mut is_open = self.is_open;
        is_open.set(false);
        let mut search = self.search;
        search.set(Search::default());
    }

    fn focus_field(&self) {
        let title_id = self.title_id.cloned();
        focus_field(title_id);
    }

    fn open_from_person(&self) {
        let is_open = self.is_open.cloned();
        if is_open {
            self.focus_field();
            return;
        }
        let mut focus_after = self.focus_after;
        focus_after.set(Some(FocusAfter::Field));
        self.open();
    }

    fn close_from_person(&self) {
        let mut focus_after = self.focus_after;
        focus_after.set(Some(FocusAfter::Opener));
        self.close();
        let mut announcement = self.announcement;
        announcement.set(FIND_CLOSED.to_string());
    }

    fn step_from_person(&self, direction: StepDirection) {
        let total = self.total();
        if total == 0 {
            return;
        }
        let active = self.active();
        let next = stepped_of(active, direction, total);
        self.step(direction);
        let position = next + 1;
        let mut announcement = self.announcement;
        announcement.set(format!("Match {position} of {total}"));
    }

    fn type_from_person(&self, query: String) {
        self.count_timer.clear_all();
        if query.is_empty() {
            self.type_query(query);
            return;
        }
        let count = article_layout_of(self.title, self.paragraphs, &query).total;
        self.type_query(query);
        let mut announcement = self.announcement;
        let say_count = move || announcement.set(count_sentence_of(count));
        self.count_timer.schedule(say_count, COUNT_SAID_AFTER_MS);
    }

    /// Whether the focus waits to move to `target`, after a person opened
    /// or closed the bar; the wish is used up.
    fn takes_focus(&self, target: FocusAfter) -> bool {
        let wanted = self.focus_after.cloned();
        let is_wanted = wanted == Some(target);
        if is_wanted {
            let mut focus_after = self.focus_after;
            focus_after.set(None);
        }
        is_wanted
    }
}

/// Searches from outside, for a demonstration.
#[derive(Clone, Copy, PartialEq)]
struct LitFindHandle {
    finder: CopyValue<Option<Finder>>,
}

impl LitFindHandle {
    fn open(&self) {
        let Some(finder) = self.finder.cloned() else {
            return;
        };
        finder.open();
    }

    fn type_query(&self, query: String) {
        let Some(finder) = self.finder.cloned() else {
            return;
        };
        finder.type_query(query);
    }

    fn step(&self, direction: StepDirection) {
        let Some(finder) = self.finder.cloned() else {
            return;
        };
        finder.step(direction);
    }

    fn close(&self) {
        let Some(finder) = self.finder.cloned() else {
            return;
        };
        finder.close();
    }
}

/// A handle for a find bar, kept for the life of the component.
fn use_lit_find_handle() -> LitFindHandle {
    let finder = use_hook(|| CopyValue::new(None));
    LitFindHandle { finder }
}

/// The plate behind the match the search is on, travelling from the last
/// match it lit.
#[component]
fn FindPlate(group: TravelGroup, transition: Transition) -> Element {
    let plate = use_travel(group, transition);
    rsx! {
        span {
            "data-ndekoui-travel": plate.mark(),
            onmounted: move |event| plate.on_mounted(event),
            aria_hidden: "true",
            class: PLATE,
        }
    }
}

fn piece_view(
    index: usize,
    piece: Piece,
    active: usize,
    plate_key: &str,
    group: TravelGroup,
    transition: Transition,
) -> Element {
    let (text, order) = match piece {
        Piece::Text(text) => {
            return rsx! {
                span { key: "text-{index}", "{text}" }
            };
        }
        Piece::Match { text, order } => (text, order),
    };
    let is_active = order == active;
    let plate_keys = plate_keys_of(is_active, plate_key);
    rsx! {
        mark {
            key: "match-{order}",
            "data-active-match": active_mark_of(is_active),
            class: MARK,
            for shown_key in plate_keys {
                FindPlate { key: "{shown_key}", group, transition }
            }
            "{text}"
        }
    }
}

/// A sentence that holds a match stays lit; the others dim while a search
/// finds something. The sentence stays in the page as the search changes,
/// so its dimming fades.
#[component]
fn Sentence(
    sentence: SentenceLayout,
    is_searching: bool,
    active: usize,
    plate_key: String,
    group: TravelGroup,
    transition: Transition,
) -> Element {
    let is_dimmed = is_searching && !sentence.has_match;
    let pieces = sentence
        .pieces
        .into_iter()
        .enumerate()
        .map(|(index, piece)| piece_view(index, piece, active, &plate_key, group, transition));
    rsx! {
        span { "data-dimmed": "{is_dimmed}", class: SENTENCE, {pieces} }
    }
}

/// The closed bar: a button that opens the field, which takes the focus
/// back when a person closed the field.
#[component]
fn OpenerRow(
    presence: PresenceRow,
    pressed: Option<FindControl>,
    modifier: &'static str,
) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    let finder = use_context::<Finder>();
    let take_focus = move |event: MountedEvent| {
        let wants_focus = finder.takes_focus(FocusAfter::Opener);
        if !wants_focus {
            return;
        }
        focus_mounted(event);
    };
    rsx! {
        div {
            class: "flex h-8 items-center",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: move |_| finder.open_from_person(),
                onmounted: take_focus,
                class: pressed_class_of(pressed, FindControl::Open),
                SearchIcon {}
                "Find in article"
                KbdGroup { class: "ms-1",
                    Kbd { "{modifier}" }
                    Kbd { "F" }
                }
            }
        }
    }
}

fn keys_in_field(event: &KeyboardEvent, finder: Finder) {
    if event.key() != Key::Enter {
        return;
    }
    event.prevent_default();
    let is_shift = event.modifiers().shift();
    let direction = direction_of_enter(is_shift);
    finder.step_from_person(direction);
}

/// The open bar: the field, the place of the plate among the matches, and
/// the buttons that step and close. The field takes the focus when a
/// person opened it.
#[component]
fn BarRow(presence: PresenceRow, pressed: Option<FindControl>) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    let finder = use_context::<Finder>();
    let is_searching = finder.is_searching();
    let has_no_match = finder.has_no_match();
    let position = finder.active() + 1;
    let shown_active = position as f64;
    let shown_total = finder.total() as f64;
    let query = finder.query();
    let take_focus = move |_: MountedEvent| {
        let wants_focus = finder.takes_focus(FocusAfter::Field);
        if wants_focus {
            finder.focus_field();
        }
    };
    rsx! {
        div {
            class: "flex h-8 items-center gap-1",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Input {
                r#type: "search",
                aria_label: "Find in the article",
                placeholder: "Find in article",
                value: query,
                on_value_change: move |typed: String| finder.type_from_person(typed),
                onkeydown: move |event: KeyboardEvent| keys_in_field(&event, finder),
                onmounted: take_focus,
                class: "min-w-0 flex-1",
            }
            span { aria_hidden: "true", class: COUNT,
                if is_searching {
                    span { class: "inline-flex items-baseline gap-1",
                        MotionNumber { value: shown_active }
                        "of"
                        MotionNumber { value: shown_total }
                    }
                }
                if has_no_match {
                    "No matches"
                }
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Previous match",
                disabled: !is_searching,
                onclick: move |_| finder.step_from_person(StepDirection::Back),
                class: pressed_class_of(pressed, FindControl::Previous),
                ChevronUpIcon {}
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Next match",
                disabled: !is_searching,
                onclick: move |_| finder.step_from_person(StepDirection::Forward),
                class: pressed_class_of(pressed, FindControl::Next),
                ChevronDownIcon {}
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Close find",
                onclick: move |_| finder.close_from_person(),
                class: pressed_class_of(pressed, FindControl::Close),
                XIcon {}
            }
        }
    }
}

fn keys_on_piece(event: &KeyboardEvent, finder: Finder) {
    if is_find_shortcut(event) {
        event.prevent_default();
        finder.open_from_person();
        return;
    }
    let is_escape = event.key() == Key::Escape;
    let is_open = finder.is_open.cloned();
    if is_escape && is_open {
        event.prevent_default();
        finder.close_from_person();
    }
}

/// An article searched by light. While a search finds something,
/// everything dims except the sentences that hold a match, and one plate
/// travels from match to match with Enter and Shift with Enter while the
/// frame scrolls it into view. Command or Control with F opens the field
/// from inside the piece, and Escape clears it.
#[component]
fn LitFind(
    title: &'static str,
    /// The article, as paragraphs of plain text.
    paragraphs: &'static [&'static str],
    /// Shows a control of the find bar held down, for a demonstration that
    /// presses it.
    pressed: Option<FindControl>,
    /// Searches from outside, for a demonstration.
    handle: LitFindHandle,
) -> Element {
    let is_open = use_signal(|| false);
    let search = use_signal(Search::default);
    let announcement = use_signal(String::new);
    let focus_after = use_hook(|| CopyValue::new(None::<FocusAfter>));
    let count_timer = use_timeouts();
    let plate_group = use_travel_group();
    let title_id = use_id();
    let kept_title_id = use_hook(|| CopyValue::new(title_id.clone()));
    let is_still = use_prefers_reduced_motion();
    let modifier = use_find_modifier();
    let query = use_memo(move || search.read().query.clone());
    let layout = use_memo(move || article_layout_of(title, paragraphs, &query.read()));
    let finder = Finder {
        title,
        paragraphs,
        title_id: kept_title_id,
        is_open,
        search,
        announcement,
        layout,
        focus_after,
        count_timer,
    };
    use_context_provider(|| finder);
    let mut kept_finder = handle.finder;
    kept_finder.set(Some(finder));
    let reveal_id = title_id.clone();
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let behavior = scroll_behavior_of(is_still());
        let is_searching = finder.is_searching();
        if !is_searching {
            return;
        }
        reveal_active_match(&reveal_id, behavior);
    });
    let swap = use_swap(&is_open(), |open: &bool| *open);
    let swap_rows = swap.rows();
    let laid = layout();
    let is_searching = finder.is_searching();
    let active = finder.active();
    let shown_query = query();
    let plate_key = format!("{shown_query}:{active}");
    let transition = spring_of(is_still());
    rsx! {
        div {
            onkeydown: move |event: KeyboardEvent| keys_on_piece(&event, finder),
            class: "@container flex w-full flex-col gap-2",
            div { class: "relative h-8",
                for row in swap_rows {
                    if row.key {
                        BarRow {
                            key: "{row.key}",
                            presence: row.presence,
                            pressed,
                        }
                    } else {
                        OpenerRow {
                            key: "{row.key}",
                            presence: row.presence,
                            pressed,
                            modifier,
                        }
                    }
                }
            }
            article { tabindex: "0", aria_labelledby: "{title_id}", class: FRAME,
                h3 {
                    id: "{title_id}",
                    class: "mb-2 text-sm font-medium text-balance",
                    for (index, sentence) in laid.title.into_iter().enumerate() {
                        Sentence {
                            key: "{index}",
                            sentence,
                            is_searching,
                            active,
                            plate_key: plate_key.clone(),
                            group: plate_group,
                            transition,
                        }
                    }
                }
                for (position, sentences) in laid.paragraphs.into_iter().enumerate() {
                    p {
                        key: "{position}",
                        class: "mt-2 text-pretty first:mt-0",
                        for (index, sentence) in sentences.into_iter().enumerate() {
                            Sentence {
                                key: "{index}",
                                sentence,
                                is_searching,
                                active,
                                plate_key: plate_key.clone(),
                                group: plate_group,
                                transition,
                            }
                        }
                    }
                }
            }
            LiveRegion { message: announcement() }
        }
    }
}

#[derive(Clone)]
enum BeatKind {
    Open,
    Type(String),
    Press(FindControl),
    Step(StepDirection),
    Close,
}

struct FindBeat {
    after: f64,
    kind: BeatKind,
}

const ARTICLE_TITLE: &str = "Keeping the light at Cape Farrow";

const ARTICLE: [&str; 3] = [
    "The lighthouse on Cape Farrow has kept its light burning since 1874. At dusk the keeper climbs the tower and winds the clockwork that turns the lens, which folds a single lamp into one beam that sweeps the bay every ten seconds.",
    "Ships tell one light from another by its rhythm. Two short flashes and a long one mean Cape Farrow; three short flashes belong to the harbour wall, whose lamp is green. On a clear night the beam carries twenty miles.",
    "Fog is the hard part. When the light cannot reach the water, the keeper starts the horn and runs both until daylight. The logbook gives one line to every night, and most lines say the same thing: light kept.",
];

const QUERY: &str = "light";

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const STEPS_FORWARD: usize = 4;

fn typing_beats() -> Vec<FindBeat> {
    prefixes_of(QUERY)
        .into_iter()
        .enumerate()
        .map(|(index, query)| {
            let after = key_delay_of(index, 600, 130) as f64;
            let kind = BeatKind::Type(query);
            FindBeat { after, kind }
        })
        .collect()
}

fn step_beats(control: FindControl, direction: StepDirection) -> [FindBeat; 2] {
    [
        FindBeat {
            after: 1000.0,
            kind: BeatKind::Press(control),
        },
        FindBeat {
            after: PRESS_LEAD,
            kind: BeatKind::Step(direction),
        },
    ]
}

/// Opens the field and types, steps forward to a match below the fold and
/// back once, then closes, each control pressed the way a person would.
fn find_beats() -> Vec<FindBeat> {
    let mut beats = vec![
        FindBeat {
            after: 1300.0,
            kind: BeatKind::Press(FindControl::Open),
        },
        FindBeat {
            after: PRESS_LEAD,
            kind: BeatKind::Open,
        },
    ];
    beats.extend(typing_beats());
    for _ in 0..STEPS_FORWARD {
        beats.extend(step_beats(FindControl::Next, StepDirection::Forward));
    }
    beats.extend(step_beats(FindControl::Previous, StepDirection::Back));
    beats.push(FindBeat {
        after: 1800.0,
        kind: BeatKind::Press(FindControl::Close),
    });
    beats.push(FindBeat {
        after: PRESS_LEAD,
        kind: BeatKind::Close,
    });
    beats
}

fn play_beat(kind: &BeatKind, find: LitFindHandle, press: Callback<FindControl>) {
    match kind {
        BeatKind::Press(control) => press.call(*control),
        BeatKind::Open => find.open(),
        BeatKind::Type(query) => find.type_query(query.clone()),
        BeatKind::Step(direction) => find.step(*direction),
        BeatKind::Close => find.close(),
    }
}

fn step_of(beat: FindBeat, find: LitFindHandle, press: Callback<FindControl>) -> AutoplayStep {
    let FindBeat { after, kind } = beat;
    AutoplayStep::new(after, move || play_beat(&kind, find, press))
}

/// An article about a lighthouse with its own find bar. The demonstration
/// opens the bar, types a word, carries the plate from match to match and
/// closes the bar again; under reduced motion the piece rests on a search
/// under way, the word lit and the plate on its third match.
#[component]
pub fn TextEffect03() -> Element {
    let find = use_lit_find_handle();
    let is_still = use_prefers_reduced_motion();
    let (pressed, press) = use_press::<FindControl>();
    let hover = use_hover();
    let steps: Vec<AutoplayStep> = find_beats()
        .into_iter()
        .map(|beat| step_of(beat, find, press))
        .collect();
    let options = AutoplayOptions::new()
        .loop_after(1500.0)
        .on_reset(move || find.close())
        .enabled(!hover.is_hovered());
    let autoplay = use_autoplay(steps, options);
    // Effects run after mount, and never on the server.
    use_effect(move || {
        if !is_still() {
            return;
        }
        find.open();
        find.type_query(QUERY.to_string());
        find.step(StepDirection::Forward);
        find.step(StepDirection::Forward);
    });
    rsx! {
        div {
            class: "w-full max-w-[32rem]",
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            onpointerenter: move |event| hover.starts(event),
            onpointerleave: move |_| hover.ends(),
            LitFind {
                handle: find,
                title: ARTICLE_TITLE,
                paragraphs: &ARTICLE,
                pressed: pressed(),
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
