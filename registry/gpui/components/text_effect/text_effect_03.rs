use gpui::{Bounds, Edges, FocusHandle, KeyDownEvent, Point, fill};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ChevronDownIcon, ChevronUpIcon, SearchIcon, XIcon};
use ndekoui_gpui::look::{WordMark, rows_of};
use ndekoui_gpui::motion::{
    CubicBezier, Mover, PresenceRow, Transition, Travel, TravelGroup, use_moving_value,
    use_row_presence, use_swap, use_travel, use_travel_group,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::{control, html, page};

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

use super::parts::use_hover::use_hover;

#[derive(Clone, Copy, Debug, PartialEq)]
enum FindControl {
    Open,
    Previous,
    Next,
    Close,
}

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
    active: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum FocusAfter {
    Field,
    Opener,
}

const COUNT_SAID_AFTER_MS: u64 = 500;

const COMMAND: &str = "⌘";

const CONTROL: &str = "Ctrl";

const SENTENCE_STOPS: [char; 3] = ['.', '!', '?'];

const SENTENCE_CLOSERS: [char; 4] = ['"', '\'', ')', ']'];

const FIND_CLOSED: &str = "Find closed";

const MARK_RADIUS: Pixels = px(3.0);

const PLATE_RADIUS: Pixels = px(5.0);

/// The ground of a match, and the plate of the active one over it.
fn found_words(text: impl Into<SharedString>, plate: Option<Travel>) -> WordMark {
    let ground = theme().primary.opacity(0.15);
    let plate_color = theme().primary.opacity(0.3);
    let is_active = plate.is_some();
    let words = WordMark::new(text).look(&Look::new().text_color(theme().foreground));
    let moved = words.moved();
    let words = words.under(move |layout, range, window| {
        let align = window.text_style().text_align;
        for row in rows_of(layout, range, align) {
            window.paint_quad(fill(row, ground).corner_radii(MARK_RADIUS));
            if is_active {
                let across = Edges {
                    left: px(3.0),
                    right: px(3.0),
                    top: px(1.0),
                    bottom: px(1.0),
                };
                let around = (row + moved.get()).extend(across);
                window.paint_quad(fill(around, plate_color).corner_radii(PLATE_RADIUS));
            }
        }
    });
    match plate {
        Some(plate) => words.told(ActivePlate(plate)),
        None => words,
    }
}

/// The plate goes from one active match to the next, which the frame scrolls to.
struct ActivePlate(Travel);

impl Mover for ActivePlate {
    fn placed(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> Point<Pixels> {
        page::tell_place("active-match", bounds);
        self.0.placed(bounds, window, cx)
    }
}

fn count_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .w(rems(4.75))
        .flex_shrink_0()
        .justify_center()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
}

fn frame_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .relative()
        .max_h_48()
        .overflow_y_scroll()
        .rounded(theme().radius_xl)
        .px_4()
        .py_3()
        .text_size(px(13.0))
        .line_height(relative(1.625))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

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

fn run_end_of(letters: &[char], start: usize, passes: fn(char) -> bool) -> usize {
    let rest = letters.get(start..).unwrap_or_default();
    let length = rest.iter().take_while(|letter| passes(**letter)).count();
    start + length
}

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

fn keeps_indexes(sentence: &str, haystack: &str) -> bool {
    let is_same_length = sentence.len() == haystack.len();
    let sentence_starts = sentence.char_indices().map(|(at, _)| at);
    let haystack_starts = haystack.char_indices().map(|(at, _)| at);
    is_same_length && sentence_starts.eq(haystack_starts)
}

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

fn pressed_look_of(pressed: Option<FindControl>, control: FindControl) -> Look {
    let is_pressed = pressed == Some(control);
    let looks = pressed_quiet_of(is_pressed);
    looks
}

async fn reads_apple() -> bool {
    let asking = is_apple_script();
    let answer = asking.join::<bool>().await;
    answer.unwrap_or(false)
}

#[track_caller]
fn use_find_modifier(window: &mut Window, cx: &mut App) -> &'static str {
    let is_apple = use_signal(window, cx, || false);
    use_effect(window, cx, {
        let is_apple = is_apple.clone();
        move || {
            spawn({
                let is_apple = is_apple.clone();
                async move {
                    let found = reads_apple().await;
                    is_apple.set(found);
                }
            });
        }
    });
    modifier_of(is_apple())
}

fn focus_field(title_id: String) {
    focus_field_script(&title_id);
}

fn reveal_active_match(title_id: &str, behavior: &str) {
    reveal_active_match_script(title_id, behavior);
}

fn focus_mounted(event: FocusHandle) {
    spawn(async move {
        control::focus(&event);
    });
}

fn is_f_key(key: &WebKey) -> bool {
    let WebKey::Character(text) = key else {
        return false;
    };
    text.to_lowercase() == "f"
}

fn is_find_shortcut(event: &KeyDownEvent) -> bool {
    let modifiers = event.keystroke.modifiers;
    let has_modifier = modifiers.platform || modifiers.control;
    let is_f = is_f_key(&html::key_of(&event));
    is_f && has_modifier
}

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
        let is_open = self.is_open;
        is_open.set(true);
    }

    fn type_query(&self, query: String) {
        let search = self.search;
        search.set(Search { query, active: 0 });
    }

    fn step(&self, direction: StepDirection) {
        let title = self.title;
        let paragraphs = self.paragraphs;
        let search = self.search;
        search.with_mut(|current| {
            let total = article_layout_of(title, paragraphs, &current.query).total;
            *current = stepped_search_of(current, direction, total);
        });
    }

    fn close(&self) {
        self.count_timer.clear_all();
        let is_open = self.is_open;
        is_open.set(false);
        let search = self.search;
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
        let focus_after = self.focus_after;
        focus_after.set(Some(FocusAfter::Field));
        self.open();
    }

    fn close_from_person(&self) {
        let focus_after = self.focus_after;
        focus_after.set(Some(FocusAfter::Opener));
        self.close();
        let announcement = self.announcement;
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
        let announcement = self.announcement;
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
        let announcement = self.announcement;
        let say_count = move || announcement.set(count_sentence_of(count));
        self.count_timer.schedule(say_count, COUNT_SAID_AFTER_MS);
    }

    fn takes_focus(&self, target: FocusAfter) -> bool {
        let wanted = self.focus_after.cloned();
        let is_wanted = wanted == Some(target);
        if is_wanted {
            let focus_after = self.focus_after;
            focus_after.set(None);
        }
        is_wanted
    }
}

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

#[track_caller]
fn use_lit_find_handle(window: &mut Window, cx: &mut App) -> LitFindHandle {
    let finder = use_hook(window, cx, || CopyValue::new(None));
    LitFindHandle { finder }
}

#[derive(Clone)]
struct Found {
    is_searching: bool,
    active: usize,
    plate_key: String,
    group: TravelGroup,
    transition: Transition,
}

const DIM: Transition = Transition::tween(0.3, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const DIMMED: f64 = 0.3;

/// The sentences of one block, on the same lines. The ones without a match grow dim.
fn sentence_pieces(
    sentences: Vec<SentenceLayout>,
    search: &Found,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let mut pieces = Vec::new();
    for (index, sentence) in sentences.into_iter().enumerate() {
        let is_dimmed = search.is_searching && !sentence.has_match;
        let mut target = 1.0;
        if is_dimmed {
            target = DIMMED;
        }
        let key = Key::here().named(index);
        let opacity = key.enter(window, |window| {
            use_moving_value(window, cx, target, &DIM, 0.0)
        });
        let color = window.text_style().color.opacity(opacity as f32);
        let plain = Look::new().text_color(color);
        for piece in sentence.pieces {
            let (text, order) = match piece {
                Piece::Text(text) => {
                    pieces.push(WordMark::new(text).look(&plain).into_any_element());
                    continue;
                }
                Piece::Match { text, order } => (text, order),
            };
            let mut plate = None;
            if order == search.active {
                let key = Key::here().named(search.plate_key.clone());
                let travel = key.enter(window, |window| {
                    use_travel(window, cx, search.group, search.transition)
                });
                plate = Some(travel);
            }
            pieces.push(found_words(text, plate).into_any_element());
        }
    }
    pieces
}

struct ArticleText {
    key: Key,
    sentences: Vec<SentenceLayout>,
    search: Found,
}

component!(ArticleText);

impl RenderOnce for ArticleText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pieces = sentence_pieces(self.sentences, &self.search, window, cx);
        html::sentence().children(pieces)
    }
}

struct OpenerRow {
    key: Key,
    presence: PresenceRow,
    pressed: Option<FindControl>,
    modifier: &'static str,
}

component!(OpenerRow);

impl OpenerRow {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            presence,
            pressed: None,
            modifier: "",
        }
    }

    pub fn pressed(mut self, pressed: FindControl) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn modifier(mut self, modifier: &'static str) -> Self {
        self.modifier = modifier;
        self
    }
}

impl RenderOnce for OpenerRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            pressed,
            modifier,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        let finder = use_context::<Finder>(window, cx);
        let take_focus = {
            let finder = finder.clone();
            move |event: FocusHandle| {
                let wants_focus = finder.takes_focus(FocusAfter::Opener);
                if !wants_focus {
                    return;
                }
                focus_mounted(event);
            }
        };
        div()
            .look(cn([
                Look::new().flex().h_8().items_center(),
                presence.look(),
            ]))
            .child(
                Button::new()
                    .look(pressed_look_of(pressed, FindControl::Open))
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(move |_| finder.open_from_person())
                    .on_mounted(take_focus)
                    .child(SearchIcon::new())
                    .child("Find in article")
                    .child(
                        KbdGroup::new()
                            .look(Look::new().ml_1())
                            .child(Kbd::new().child(modifier))
                            .child(Kbd::new().child("F")),
                    ),
            )
            .carried(presence)
    }
}

fn keys_in_field(event: &KeyDownEvent, finder: Finder) {
    if html::key_of(&event) != WebKey::Enter {
        return;
    }
    prevent_default();
    let is_shift = event.keystroke.modifiers.shift;
    let direction = direction_of_enter(is_shift);
    finder.step_from_person(direction);
}

struct BarRow {
    key: Key,
    presence: PresenceRow,
    pressed: Option<FindControl>,
}

component!(BarRow);

impl BarRow {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            presence,
            pressed: None,
        }
    }

    pub fn pressed(mut self, pressed: FindControl) -> Self {
        self.pressed = Some(pressed);
        self
    }
}

impl RenderOnce for BarRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence, pressed, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        let finder = use_context::<Finder>(window, cx);
        let is_searching = finder.is_searching();
        let has_no_match = finder.has_no_match();
        let position = finder.active() + 1;
        let shown_active = position as f64;
        let shown_total = finder.total() as f64;
        let query = finder.query();
        let take_focus = {
            let finder = finder.clone();
            move |_: FocusHandle| {
                let wants_focus = finder.takes_focus(FocusAfter::Field);
                if wants_focus {
                    finder.focus_field();
                }
            }
        };
        div()
            .look(cn([
                Look::new().flex().h_8().items_center().gap_1(),
                presence.look(),
            ]))
            .child(
                Input::new()
                    .look(Look::new().min_w_0().flex_1())
                    .r#type("search")
                    .aria_label("Find in the article")
                    .placeholder("Find in article")
                    .value(query)
                    .on_value_change({
                        let finder = finder.clone();
                        move |typed: String| finder.type_from_person(typed)
                    })
                    .on_key_down({
                        let finder = finder.clone();
                        move |event: KeyDownEvent| keys_in_field(&event, finder)
                    })
                    .on_mounted(take_focus),
            )
            .child(
                div()
                    .look(count_look())
                    .data("aria-hidden", true)
                    .when(is_searching, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().flex().items_baseline().gap_1())
                                .child(MotionNumber::new().value(shown_active))
                                .child("of")
                                .child(MotionNumber::new().value(shown_total)),
                        )
                    })
                    .when(has_no_match, |parent| parent.child("No matches")),
            )
            .child(
                Button::new()
                    .look(pressed_look_of(pressed, FindControl::Previous))
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Previous match")
                    .disabled(!is_searching)
                    .on_click({
                        let finder = finder.clone();
                        move |_| finder.step_from_person(StepDirection::Back)
                    })
                    .child(ChevronUpIcon::new()),
            )
            .child(
                Button::new()
                    .look(pressed_look_of(pressed, FindControl::Next))
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Next match")
                    .disabled(!is_searching)
                    .on_click({
                        let finder = finder.clone();
                        move |_| finder.step_from_person(StepDirection::Forward)
                    })
                    .child(ChevronDownIcon::new()),
            )
            .child(
                Button::new()
                    .look(pressed_look_of(pressed, FindControl::Close))
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Close find")
                    .on_click(move |_| finder.close_from_person())
                    .child(XIcon::new()),
            )
            .carried(presence)
    }
}

fn keys_on_piece(event: &KeyDownEvent, finder: Finder) {
    if is_find_shortcut(event) {
        prevent_default();
        finder.open_from_person();
        return;
    }
    let is_escape = html::key_of(&event) == WebKey::Escape;
    let is_open = finder.is_open.cloned();
    if is_escape && is_open {
        prevent_default();
        finder.close_from_person();
    }
}

struct LitFind {
    key: Key,
    title: &'static str,
    paragraphs: &'static [&'static str],
    pressed: Option<FindControl>,
    handle: LitFindHandle,
}

component!(LitFind);

impl LitFind {
    #[track_caller]
    pub fn new(paragraphs: &'static [&'static str], handle: LitFindHandle) -> Self {
        Self {
            key: Key::here(),
            title: "",
            paragraphs,
            pressed: None,
            handle,
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn pressed(mut self, pressed: FindControl) -> Self {
        self.pressed = Some(pressed);
        self
    }
}

impl RenderOnce for LitFind {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title,
            paragraphs,
            pressed,
            handle,
            ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let search = use_signal(window, cx, Search::default);
        let announcement = use_signal(window, cx, String::new);
        let focus_after = use_hook(window, cx, || CopyValue::new(None::<FocusAfter>));
        let count_timer = use_timeouts(window, cx);
        let plate_group = use_travel_group(window, cx);
        let title_id = use_id(window, cx);
        let kept_title_id = use_hook(window, cx, || CopyValue::new(title_id.clone()));
        let is_still = use_prefers_reduced_motion(window, cx);
        let modifier = use_find_modifier(window, cx);
        let query = use_memo(window, cx, {
            let search = search.clone();
            move || search.read().query.clone()
        });
        let layout = use_memo(window, cx, {
            let paragraphs = paragraphs;
            let query = query.clone();
            let title = title;
            move || article_layout_of(title, paragraphs, &query.read())
        });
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

        let kept_finder = handle.finder;
        kept_finder.set(Some(finder));
        let reveal_id = title_id.clone();
        use_effect(window, cx, {
            let finder = finder.clone();
            let is_still = is_still.clone();
            move || {
                let behavior = scroll_behavior_of(is_still());
                let is_searching = finder.is_searching();
                if !is_searching {
                    return;
                }
                reveal_active_match(&reveal_id, behavior);
            }
        });
        let swap = use_swap(window, cx, &is_open(), |open: &bool| *open);
        let swap_rows = swap.rows();
        let laid = layout();
        let is_searching = finder.is_searching();
        let active = finder.active();
        let shown_query = query();
        let plate_key = format!("{shown_query}:{active}");
        let search = Found {
            is_searching,
            active,
            plate_key,
            group: plate_group,
            transition: spring_of(is_still()),
        };
        let root =
            html::tag()
                .look(Look::new().container().flex().w_full().flex_col().gap_2())
                .on_key_down({
                    let finder = finder.clone();
                    move |event: KeyDownEvent| keys_on_piece(&event, finder)
                })
                .child(div().look(Look::new().relative().h_8()).children(
                    swap_rows.into_iter().map(|row| {
                        if row.key {
                            return BarRow::new(row.presence)
                                .key(row.key.to_string())
                                .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                                .into_any_element();
                        }
                        OpenerRow::new(row.presence)
                            .key(row.key.to_string())
                            .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                            .modifier(modifier)
                            .into_any_element()
                    }),
                ))
                .child(
                    html::tag()
                        .look(frame_look())
                        .tabindex(0)
                        .child(
                            html::tag()
                                .look(
                                    Look::new()
                                        .mb_2()
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM)
                                        .balance(),
                                )
                                .id(title_id)
                                .child(ArticleText {
                                    key: Key::here(),
                                    sentences: laid.title,
                                    search: search.clone(),
                                }),
                        )
                        .children(laid.paragraphs.into_iter().enumerate().map(
                            |(position, sentences)| {
                                div()
                                    .id(position)
                                    .look(Look::new().mt_2().first(|look| look.mt_0()))
                                    .child(ArticleText {
                                        key: Key::here(),
                                        sentences,
                                        search: search.clone(),
                                    })
                            },
                        )),
                )
                .child(LiveRegion::new().message(announcement()));
        provide(finder, root)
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
    AutoplayStep::new(after, move || play_beat(&kind, find, press.clone()))
}

pub struct TextEffect03 {
    key: Key,
}

component!(TextEffect03);
ndekoui_gpui::default_new!(TextEffect03);

#[allow(dead_code)]
impl TextEffect03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextEffect03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let find = use_lit_find_handle(window, cx);
        let is_still = use_prefers_reduced_motion(window, cx);
        let (pressed, press) = use_press::<FindControl>(window, cx);
        let hover = use_hover(window, cx);
        let steps: Vec<AutoplayStep> = find_beats()
            .into_iter()
            .map(|beat| step_of(beat, find, press.clone()))
            .collect();
        let options = AutoplayOptions::new()
            .loop_after(1500.0)
            .on_reset({
                let find = find.clone();
                move || find.close()
            })
            .enabled(!hover.is_hovered());
        let autoplay = use_autoplay(window, cx, steps, options);
        use_effect(window, cx, {
            let find = find.clone();
            move || {
                if !is_still() {
                    return;
                }
                find.open();
                find.type_query(QUERY.to_string());
                find.step(StepDirection::Forward);
                find.step(StepDirection::Forward);
            }
        });
        html::tag()
            .look(Look::new().w_full().max_w(rems(32.0)))
            .on_pointer_enter({
                let hover = hover.clone();
                move |event| hover.starts(event)
            })
            .on_pointer_leave(move |_| hover.ends())
            .child(
                LitFind::new(&ARTICLE, find)
                    .title(ARTICLE_TITLE)
                    .when_some(pressed(), |parent, pressed| parent.pressed(pressed)),
            )
            .child(autoplay.probe())
    }
}

pub(super) fn is_apple_script() -> Script {
    Script::run(|item| async move {
        let _ = item.send(cfg!(target_os = "macos"));
    })
}

pub(super) fn focus_field_script(title_id: &str) {
    page::select_on(&format!("{title_id}-field"));
}

pub(super) fn reveal_active_match_script(_: &str, _: &str) {
    page::reveal_on("[data-active-match]");
}
