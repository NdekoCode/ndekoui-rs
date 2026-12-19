use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, HtmlInputElement, ScrollBehavior, ScrollToOptions};
use ndekoui_leptos::icons::{ChevronDownIcon, ChevronUpIcon, SearchIcon, XIcon};
use ndekoui_leptos::motion::{
    BothNodes, PresenceRow, Transition, TravelGroup, use_row_presence, use_swap, use_travel,
    use_travel_group,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use super::parts::use_hover::use_hover;
use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, key_delay_of, prefixes_of, pressed_quiet_of, use_press,
};
use crate::components::lib::motion_presets::{fade_presence, spring_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::live_region::LiveRegion;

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

/// Where a sentence sits in the article.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Block {
    Title,
    Paragraph(usize),
}

/// A count is said once the person stops typing, not on every key.
const COUNT_SAID_AFTER_MS: u64 = 500;

/// A match closer than this to the edge of the frame is scrolled into the
/// middle.
const SCROLL_MARGIN_PX: f64 = 24.0;

const APPLE_PLATFORMS: [&str; 4] = ["Mac", "iPhone", "iPad", "iPod"];

const COMMAND: &str = "⌘";

const CONTROL: &str = "Ctrl";

const SENTENCE_STOPS: [char; 3] = ['.', '!', '?'];

/// A closing quote or bracket stays with the sentence it closes.
const SENTENCE_CLOSERS: [char; 4] = ['"', '\'', ')', ']'];

const ACTIVE_MATCH: &str = "[data-active-match]";

const FIND_CLOSED: &str = "Find closed";

const ESCAPE: &str = "Escape";

const ENTER: &str = "Enter";

const SENTENCE: &str =
    "transition-opacity duration-300 ease-(--ease-out-strong) data-[dimmed=true]:opacity-30";

const MARK: &str = "bg-primary/15 text-foreground relative isolate rounded-[3px]";

const PLATE: &str = "bg-primary/30 absolute -inset-x-[3px] -inset-y-px -z-10 rounded-[5px]";

const COUNT: &str =
    "text-muted-foreground flex w-[4.75rem] shrink-0 justify-center text-xs tabular-nums";

const FRAME: &str = "bg-foreground/[0.03] focus-visible:ring-ring/25 relative max-h-48 overflow-y-auto rounded-xl px-4 py-3 text-[13px] leading-relaxed outline-none focus-visible:ring-[3px]";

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

/// The sentence at `index` of `block`, empty when the layout has none
/// there.
fn sentence_at(laid: &ArticleLayout, block: Block, index: usize) -> SentenceLayout {
    let sentences = match block {
        Block::Title => Some(&laid.title),
        Block::Paragraph(position) => laid.paragraphs.get(position),
    };
    let found = sentences.and_then(|sentences| sentences.get(index));
    found.cloned().unwrap_or_default()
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

fn scroll_behavior_of(is_still: bool) -> ScrollBehavior {
    if is_still {
        return ScrollBehavior::Auto;
    }
    ScrollBehavior::Smooth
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

fn reads_apple() -> bool {
    let found = window().navigator().user_agent();
    let agent = found.unwrap_or_default();
    APPLE_PLATFORMS
        .iter()
        .any(|platform| agent.contains(platform))
}

/// The key that goes with F to find in a page: Command on Apple systems,
/// Control elsewhere. The server and the first render say Control.
fn use_find_modifier() -> Signal<&'static str> {
    let is_apple = RwSignal::new(false);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let found = reads_apple();
        is_apple.set(found);
    });
    Signal::derive(move || modifier_of(is_apple.get()))
}

/// Brings the match the plate is on into the frame, scrolling the frame
/// alone and never the page.
fn reveal_active_match(frame: &HtmlElement, behavior: ScrollBehavior) {
    let Ok(Some(found)) = frame.query_selector(ACTIVE_MATCH) else {
        return;
    };
    let Ok(mark) = found.dyn_into::<HtmlElement>() else {
        return;
    };
    let top = f64::from(mark.offset_top());
    let height = f64::from(mark.offset_height());
    let bottom = top + height;
    let scroll_top = f64::from(frame.scroll_top());
    let client_height = f64::from(frame.client_height());
    let view_top = scroll_top + SCROLL_MARGIN_PX;
    let frame_bottom = scroll_top + client_height;
    let view_bottom = frame_bottom - SCROLL_MARGIN_PX;
    let is_above = top < view_top;
    let is_below = bottom > view_bottom;
    let is_hidden = is_above || is_below;
    if !is_hidden {
        return;
    }
    let half_frame = client_height / 2.0;
    let half_mark = height / 2.0;
    let middle = top - half_frame + half_mark;
    let options = ScrollToOptions::new();
    let clamped = middle.max(0.0);
    options.set_top(clamped);
    options.set_behavior(behavior);
    frame.scroll_to_with_scroll_to_options(&options);
}

fn is_find_shortcut(event: &ev::KeyboardEvent) -> bool {
    let key = event.key();
    let is_f = key.to_lowercase() == "f";
    let has_modifier = event.meta_key() || event.ctrl_key();
    is_f && has_modifier
}

fn focus_field(field: &HtmlInputElement) {
    let _ = field.focus();
    field.select();
}

fn focus_button_in(wrapper: &Element) {
    let Ok(Some(found)) = wrapper.query_selector("button") else {
        return;
    };
    let Ok(button) = found.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = button.focus();
}

/// What the find bar holds and what it does, shared by its rows and its
/// handle.
#[derive(Clone, Copy)]
struct Finder {
    title: &'static str,
    paragraphs: &'static [&'static str],
    is_open: RwSignal<bool>,
    search: RwSignal<Search>,
    announcement: RwSignal<String>,
    total: Memo<usize>,
    active: Memo<usize>,
    is_searching: Memo<bool>,
    has_no_match: Memo<bool>,
    field_ref: NodeRef<html::Input>,
    focus_after: StoredValue<Option<FocusAfter>>,
    count_timer: Timeouts,
}

impl Finder {
    fn open(&self) {
        self.is_open.set(true);
    }

    /// Puts this text in the find field, as typed.
    fn type_query(&self, query: String) {
        self.search.set(Search { query, active: 0 });
    }

    /// Carries the plate to the next match, or to the one before.
    fn step(&self, direction: StepDirection) {
        let title = self.title;
        let paragraphs = self.paragraphs;
        self.search.update(|current| {
            let total = article_layout_of(title, paragraphs, &current.query).total;
            *current = stepped_search_of(current, direction, total);
        });
    }

    fn close(&self) {
        self.count_timer.clear_all();
        self.is_open.set(false);
        self.search.set(Search::default());
    }

    fn open_from_person(&self) {
        let is_open = self.is_open.get_untracked();
        if is_open {
            let field = self.field_ref.get_untracked();
            if let Some(field) = field {
                focus_field(&field);
            }
            return;
        }
        self.focus_after.set_value(Some(FocusAfter::Field));
        self.open();
    }

    fn close_from_person(&self) {
        self.focus_after.set_value(Some(FocusAfter::Opener));
        self.close();
        self.announcement.set(FIND_CLOSED.to_string());
    }

    fn step_from_person(&self, direction: StepDirection) {
        let total = self.total.get_untracked();
        if total == 0 {
            return;
        }
        let active = self.active.get_untracked();
        let next = stepped_of(active, direction, total);
        self.step(direction);
        let position = next + 1;
        self.announcement
            .set(format!("Match {position} of {total}"));
    }

    fn type_from_person(&self, query: String) {
        self.count_timer.clear_all();
        if query.is_empty() {
            self.type_query(query);
            return;
        }
        let count = article_layout_of(self.title, self.paragraphs, &query).total;
        self.type_query(query);
        let announcement = self.announcement;
        let say_count = move || announcement.set(count_sentence_of(count));
        self.count_timer.schedule(say_count, COUNT_SAID_AFTER_MS);
    }

    /// Whether the focus waits to move to `target`, after a person opened
    /// or closed the bar; the wish is used up.
    fn takes_focus(&self, target: FocusAfter) -> bool {
        let wanted = self.focus_after.get_value();
        let is_wanted = wanted == Some(target);
        if is_wanted {
            self.focus_after.set_value(None);
        }
        is_wanted
    }
}

/// Searches from outside, for a demonstration.
#[derive(Clone, Copy)]
struct LitFindHandle {
    finder: StoredValue<Option<Finder>>,
}

impl Default for LitFindHandle {
    fn default() -> Self {
        Self {
            finder: StoredValue::new(None),
        }
    }
}

impl LitFindHandle {
    fn open(&self) {
        let Some(finder) = self.finder.get_value() else {
            return;
        };
        finder.open();
    }

    fn type_query(&self, query: String) {
        let Some(finder) = self.finder.get_value() else {
            return;
        };
        finder.type_query(query);
    }

    fn step(&self, direction: StepDirection) {
        let Some(finder) = self.finder.get_value() else {
            return;
        };
        finder.step(direction);
    }

    fn close(&self) {
        let Some(finder) = self.finder.get_value() else {
            return;
        };
        finder.close();
    }
}

/// What the plate needs to travel from match to match.
#[derive(Clone, Copy)]
struct Plate {
    group: TravelGroup,
    active: Memo<usize>,
    /// The search and the match the plate is on.
    key: Memo<String>,
    transition: Signal<Transition>,
}

/// The plate behind the match the search is on, travelling from the last
/// match it lit.
#[component]
fn FindPlate(group: TravelGroup, #[prop(into)] transition: Signal<Transition>) -> impl IntoView {
    let plate = use_travel(group, transition);
    view! { <span node_ref=plate.node() aria-hidden="true" class=PLATE></span> }
}

/// A match of the search, which holds the plate while the search is on it.
#[component]
fn MatchMark(text: String, order: usize, plate: Plate) -> impl IntoView {
    let is_active = Memo::new(move |_| plate.active.get() == order);
    let active_mark = move || is_active.get().then_some("true");
    let plate_view = move || {
        if !is_active.get() {
            return None;
        }
        // A new search draws the plate again, so it travels to the new
        // match, as motion's `layoutDependency`.
        plate.key.track();
        let drawn = view! { <FindPlate group=plate.group transition=plate.transition /> };
        Some(drawn)
    };
    view! {
        <mark data-active-match=active_mark class=MARK>
            {plate_view}
            {text}
        </mark>
    }
}

fn piece_view(piece: Piece, plate: Plate) -> AnyView {
    match piece {
        Piece::Text(text) => view! { <span>{text}</span> }.into_any(),
        Piece::Match { text, order } => {
            view! { <MatchMark text=text order=order plate=plate /> }.into_any()
        }
    }
}

/// A sentence that holds a match stays lit; the others dim while a search
/// finds something. The sentence stays in the page as the search changes,
/// so its dimming fades.
#[component]
fn Sentence(
    layout: Memo<ArticleLayout>,
    block: Block,
    index: usize,
    is_searching: Memo<bool>,
    plate: Plate,
) -> impl IntoView {
    let sentence = Memo::new(move |_| layout.with(|laid| sentence_at(laid, block, index)));
    let is_dimmed = move || {
        let searching = is_searching.get();
        let has_match = sentence.with(|current| current.has_match);
        let dimmed = searching && !has_match;
        dimmed.to_string()
    };
    let pieces = move || {
        let current = sentence.get();
        current
            .pieces
            .into_iter()
            .map(move |piece| piece_view(piece, plate))
            .collect_view()
    };
    view! { <span data-dimmed=is_dimmed class=SENTENCE>{pieces}</span> }
}

/// The closed bar: a button that opens the field, which takes the focus
/// back when a person closed the field.
#[component]
fn OpenerRow(
    presence: PresenceRow,
    finder: Finder,
    pressed: Signal<Option<FindControl>>,
    modifier: Signal<&'static str>,
) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    let wrapper = NodeRef::<html::Div>::new();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(wrapper) = wrapper.get() else {
            return;
        };
        let wants_focus = finder.takes_focus(FocusAfter::Opener);
        if !wants_focus {
            return;
        }
        focus_button_in(&wrapper);
    });
    let open = move |_: ev::MouseEvent| finder.open_from_person();
    let opener_class = Signal::derive(move || pressed_class_of(pressed.get(), FindControl::Open));
    view! {
        <div
            class="flex h-8 items-center"
            style=move || presence.style()
            node_ref=BothNodes(presence.node(), wrapper)
        >
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on_click=open
                class=opener_class
            >
                <SearchIcon />
                "Find in article"
                <KbdGroup class="ms-1">
                    <Kbd>{move || modifier.get()}</Kbd>
                    <Kbd>"F"</Kbd>
                </KbdGroup>
            </Button>
        </div>
    }
}

/// The open bar: the field, the place of the plate among the matches, and
/// the buttons that step and close. The field takes the focus when a
/// person opened it.
#[component]
fn BarRow(
    presence: PresenceRow,
    finder: Finder,
    pressed: Signal<Option<FindControl>>,
) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    let field_ref = finder.field_ref;
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(field) = field_ref.get() else {
            return;
        };
        let wants_focus = finder.takes_focus(FocusAfter::Field);
        if !wants_focus {
            return;
        }
        focus_field(&field);
    });
    let query = Signal::derive(move || finder.search.with(|current| current.query.clone()));
    let type_query = Callback::new(move |typed: String| finder.type_from_person(typed));
    let keys_in_field = move |event: ev::KeyboardEvent| {
        if event.key() != ENTER {
            return;
        }
        event.prevent_default();
        let direction = direction_of_enter(event.shift_key());
        finder.step_from_person(direction);
    };
    let shown_active = Signal::derive(move || {
        let position = finder.active.get() + 1;
        position as f64
    });
    let shown_total = Signal::derive(move || finder.total.get() as f64);
    let count = move || {
        let is_searching = finder.is_searching.get();
        is_searching.then(|| {
            view! {
                <span class="inline-flex items-baseline gap-1">
                    <MotionNumber value=shown_active />
                    "of"
                    <MotionNumber value=shown_total />
                </span>
            }
        })
    };
    let no_match = move || finder.has_no_match.get().then_some("No matches");
    let is_idle = Signal::derive(move || !finder.is_searching.get());
    let previous_class =
        Signal::derive(move || pressed_class_of(pressed.get(), FindControl::Previous));
    let next_class = Signal::derive(move || pressed_class_of(pressed.get(), FindControl::Next));
    let close_class = Signal::derive(move || pressed_class_of(pressed.get(), FindControl::Close));
    let step_back = move |_: ev::MouseEvent| finder.step_from_person(StepDirection::Back);
    let step_forward = move |_: ev::MouseEvent| finder.step_from_person(StepDirection::Forward);
    let close = move |_: ev::MouseEvent| finder.close_from_person();
    view! {
        <div
            class="flex h-8 items-center gap-1"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <Input
                node_ref=field_ref
                attr:r#type="search"
                attr:aria-label="Find in the article"
                attr:placeholder="Find in article"
                value=query
                on_value_change=type_query
                on:keydown=keys_in_field
                class="min-w-0 flex-1"
            />
            <span aria-hidden="true" class=COUNT>
                {count}
                {no_match}
            </span>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Previous match"
                disabled=is_idle
                on_click=step_back
                class=previous_class
            >
                <ChevronUpIcon />
            </Button>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Next match"
                disabled=is_idle
                on_click=step_forward
                class=next_class
            >
                <ChevronDownIcon />
            </Button>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Close find"
                on_click=close
                class=close_class
            >
                <XIcon />
            </Button>
        </div>
    }
}

/// The row of the bar's swap: the open bar or the button that opens it.
fn find_row_of(
    is_bar: bool,
    presence: PresenceRow,
    finder: Finder,
    pressed: Signal<Option<FindControl>>,
    modifier: Signal<&'static str>,
) -> AnyView {
    if is_bar {
        return view! { <BarRow presence=presence finder=finder pressed=pressed /> }.into_any();
    }
    view! { <OpenerRow presence=presence finder=finder pressed=pressed modifier=modifier /> }
        .into_any()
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
    #[prop(into)]
    pressed: Signal<Option<FindControl>>,
    /// Searches from outside, for a demonstration.
    handle: LitFindHandle,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let search = RwSignal::new(Search::default());
    let announcement = RwSignal::new(String::new());
    let frame_ref = NodeRef::<html::Article>::new();
    let field_ref = NodeRef::<html::Input>::new();
    let focus_after = StoredValue::new(None::<FocusAfter>);
    let count_timer = use_timeouts();
    let plate_group = use_travel_group();
    let title_id = use_id();
    let is_still = use_prefers_reduced_motion();
    let modifier = use_find_modifier();
    let query = Memo::new(move |_| search.with(|current| current.query.clone()));
    let layout = Memo::new(move |_| query.with(|text| article_layout_of(title, paragraphs, text)));
    let total = Memo::new(move |_| layout.with(|laid| laid.total));
    let active = Memo::new(move |_| {
        let count = total.get();
        search.with(|current| active_of(current, count))
    });
    let is_searching = Memo::new(move |_| {
        let has_query = query.with(|text| !text.is_empty());
        let has_matches = total.get() > 0;
        has_query && has_matches
    });
    let has_no_match = Memo::new(move |_| {
        let has_query = query.with(|text| !text.is_empty());
        let has_none = total.get() == 0;
        has_query && has_none
    });
    let plate_key = Memo::new(move |_| {
        let shown = active.get();
        query.with(|text| format!("{text}:{shown}"))
    });
    let transition = Signal::derive(move || spring_of(is_still.get()));
    let finder = Finder {
        title,
        paragraphs,
        is_open,
        search,
        announcement,
        total,
        active,
        is_searching,
        has_no_match,
        field_ref,
        focus_after,
        count_timer,
    };
    handle.finder.set_value(Some(finder));
    let plate = Plate {
        group: plate_group,
        active,
        key: plate_key,
        transition,
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        plate_key.track();
        let behavior = scroll_behavior_of(is_still.get());
        if !is_searching.get() {
            return;
        }
        let Some(frame) = frame_ref.get_untracked() else {
            return;
        };
        // Runs once the page shows the new active match.
        request_animation_frame(move || reveal_active_match(&frame, behavior));
    });
    let swap = use_swap(is_open, |open: &bool| *open);
    let keys_on_piece = move |event: ev::KeyboardEvent| {
        if is_find_shortcut(&event) {
            event.prevent_default();
            finder.open_from_person();
            return;
        }
        let is_escape = event.key() == ESCAPE;
        let is_open_now = is_open.get_untracked();
        if is_escape && is_open_now {
            event.prevent_default();
            finder.close_from_person();
        }
    };
    let title_sentences = move || {
        let count = sentences_of(title).len();
        (0..count)
            .map(move |index| {
                view! {
                    <Sentence
                        layout=layout
                        block=Block::Title
                        index=index
                        is_searching=is_searching
                        plate=plate
                    />
                }
            })
            .collect_view()
    };
    let paragraph_views = move || {
        paragraphs
            .iter()
            .enumerate()
            .map(move |(position, text)| {
                let count = sentences_of(text).len();
                let block = Block::Paragraph(position);
                let sentences = (0..count)
                    .map(move |index| {
                        view! {
                            <Sentence
                                layout=layout
                                block=block
                                index=index
                                is_searching=is_searching
                                plate=plate
                            />
                        }
                    })
                    .collect_view();
                view! { <p class="mt-2 text-pretty first:mt-0">{sentences}</p> }
            })
            .collect_view()
    };
    let labelled_by = title_id.clone();
    view! {
        <div on:keydown=keys_on_piece class="@container flex w-full flex-col gap-2">
            <div class="relative h-8">
                <For each=move || swap.rows() key=|row| row.key let:row>
                    {find_row_of(row.key, row.presence, finder, pressed, modifier)}
                </For>
            </div>
            <article
                node_ref=frame_ref
                tabindex="0"
                aria-labelledby=labelled_by
                class=FRAME
            >
                <h3 id=title_id class="mb-2 text-sm font-medium text-balance">
                    {title_sentences}
                </h3>
                {paragraph_views}
            </article>
            <LiveRegion message=announcement />
        </div>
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

#[derive(Clone)]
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
        BeatKind::Press(control) => press.run(*control),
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
pub fn TextEffect03() -> impl IntoView {
    let find = LitFindHandle::default();
    let is_still = use_prefers_reduced_motion();
    let (pressed, press) = use_press::<FindControl>();
    let hover = use_hover();
    let is_hovered = hover.is_hovered();
    let steps: Vec<AutoplayStep> = find_beats()
        .into_iter()
        .map(|beat| step_of(beat, find, press))
        .collect();
    let options = AutoplayOptions::new()
        .loop_after(1500.0)
        .on_reset(move || find.close())
        .enabled(Signal::derive(move || !is_hovered.get()));
    let autoplay = use_autoplay::<html::Div>(steps, options);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        if !is_still.get() {
            return;
        }
        find.open();
        find.type_query(QUERY.to_string());
        find.step(StepDirection::Forward);
        find.step(StepDirection::Forward);
    });
    view! {
        <div
            node_ref=autoplay.node_ref
            class="w-full max-w-[32rem]"
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
        >
            <LitFind handle=find title=ARTICLE_TITLE paragraphs=&ARTICLE pressed=pressed />
        </div>
    }
}
