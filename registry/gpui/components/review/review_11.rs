use std::collections::HashMap;
use std::ops::Range;

use gpui::{
    Bounds, HighlightStyle, KeyDownEvent, Point, Role, StrikethroughStyle, StyledText, TextLayout,
    UnderlineStyle, canvas, fill, point, size,
};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::start_timeout;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{CheckIcon, RotateCcwIcon, XIcon};
use ndekoui_gpui::motion::{EASE_IN_OUT, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;
use ndekoui_gpui::{html, page};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::motion_presets::spring_of;
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::MeshTile;

use super::parts::keys::is_shortcut_key;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Suggestion {
    pub id: &'static str,
    pub removed: &'static str,
    pub added: &'static str,
    pub reason: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProsePiece {
    Text(&'static str),
    Suggestion(Suggestion),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Accepted,
    Rejected,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct CardPlace {
    left: f64,
    top: f64,
}

const CARD_WIDTH: f64 = 256.0;

const NEXT_KEYS: [&str; 3] = ["j", "arrowright", "arrowdown"];

const PREVIOUS_KEYS: [&str; 3] = ["k", "arrowleft", "arrowup"];

/// How long a decided part takes to go, then the other one to look like plain text.
const PART_EXIT_MS: f64 = 150.0;

const PART_SETTLE_MS: f64 = 300.0;

const PART_RADIUS: Pixels = px(3.0);

/// The height of the letters in a line, in shares of the font size.
const INK_HEIGHT: f32 = 1.2;

const TEXT_SIZE: Pixels = px(15.0);

const UNDO_MARK: &str = "review-undo";

const PROSE_MARK: &str = "review-prose";

/// Time for the focus to reach the next suggestion.
const FOCUS_SETTLES_MS: u64 = 80;

const CARD_EXIT: Transition = Transition::tween(0.1, EASE_IN_OUT);

fn decision_word_of(decision: Decision) -> &'static str {
    match decision {
        Decision::Accepted => "accepted",
        Decision::Rejected => "rejected",
    }
}

fn suggestions_of(pieces: &[ProsePiece]) -> Vec<Suggestion> {
    let mut suggestions = Vec::new();
    for piece in pieces {
        if let ProsePiece::Suggestion(suggestion) = piece {
            suggestions.push(*suggestion);
        }
    }
    suggestions
}

const CARD_GAP: f64 = 6.0;

fn place_from(raw_left: f64, width: f64, line_bottom: f64) -> CardPlace {
    let room_left = width - CARD_WIDTH;
    let max_left = room_left.max(0.0);
    let bounded_left = raw_left.min(max_left);
    let left = bounded_left.max(0.0);
    let top = line_bottom + CARD_GAP;
    CardPlace { left, top }
}

fn mark_name_of(id: &str) -> String {
    format!("suggestion={id}")
}

/// A decision, and when it was taken.
#[derive(Clone, Copy)]
struct Settled {
    decision: Decision,
    at: f64,
}

fn progress_since(at: f64, duration: f64) -> f64 {
    let elapsed = now_ms() - at;
    let share = (elapsed / duration).clamp(0.0, 1.0);
    EASE_IN_OUT.ease(share)
}

/// A piece of the paragraph as it is drawn now.
struct ProseRun {
    range: Range<usize>,
    style: HighlightStyle,
    background: Hsla,
}

/// The paragraph as it is drawn now, and where each suggestion is in it.
#[derive(Default)]
struct ProseLine {
    text: String,
    runs: Vec<ProseRun>,
    marks: Vec<(&'static str, Range<usize>)>,
    is_settling: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PartKind {
    Removed,
    Added,
}

/// `tint` goes from 1 for a suggestion that waits to 0 for plain text.
fn part_style_of(kind: PartKind, tint: f32, opacity: f32) -> (HighlightStyle, Hsla) {
    let (ink, background) = match kind {
        PartKind::Removed => (theme().destructive_ink, theme().destructive.opacity(0.1)),
        PartKind::Added => (theme().success_foreground, theme().success.opacity(0.1)),
    };
    let color = mix(ink, theme().foreground, tint);
    let line = ink.opacity(0.7 * tint * opacity);
    let mut style = HighlightStyle {
        color: Some(color.opacity(opacity)),
        ..HighlightStyle::default()
    };
    match kind {
        PartKind::Removed => {
            style.strikethrough = Some(StrikethroughStyle {
                thickness: px(1.0),
                color: Some(line),
            });
        }
        PartKind::Added => {
            style.underline = Some(UnderlineStyle {
                thickness: px(1.0),
                color: Some(line),
                wavy: false,
            });
        }
    }
    (style, background.opacity(tint * opacity))
}

impl ProseLine {
    fn push_part(&mut self, text: &str, kind: PartKind, tint: f32, opacity: f32) {
        let is_shown = !text.is_empty() && opacity > 0.0;
        if !is_shown {
            return;
        }
        let start = self.text.len();
        self.text.push_str(text);
        let (style, background) = part_style_of(kind, tint, opacity);
        self.runs.push(ProseRun {
            range: start..self.text.len(),
            style,
            background,
        });
    }

    fn push_suggestion(&mut self, suggestion: &Suggestion, settled: Option<Settled>) {
        let start = self.text.len();
        let removed = suggestion.removed;
        let added = suggestion.added;
        let Some(settled) = settled else {
            self.push_part(removed, PartKind::Removed, 1.0, 1.0);
            self.push_part(added, PartKind::Added, 1.0, 1.0);
            self.marks.push((suggestion.id, start..self.text.len()));
            return;
        };
        let left = 1.0 - progress_since(settled.at, PART_EXIT_MS) as f32;
        let tint = 1.0 - progress_since(settled.at, PART_SETTLE_MS) as f32;
        if tint > 0.0 {
            self.is_settling = true;
        }
        match settled.decision {
            Decision::Accepted => {
                self.push_part(removed, PartKind::Removed, 1.0, left);
                self.push_part(added, PartKind::Added, tint, 1.0);
            }
            Decision::Rejected => {
                self.push_part(removed, PartKind::Removed, tint, 1.0);
                self.push_part(added, PartKind::Added, 1.0, left);
            }
        }
    }

    fn of(pieces: &[ProsePiece], decisions: &HashMap<&'static str, Settled>) -> Self {
        let mut line = Self::default();
        for piece in pieces {
            match piece {
                ProsePiece::Text(text) => line.text.push_str(text),
                ProsePiece::Suggestion(suggestion) => {
                    let settled = decisions.get(suggestion.id).copied();
                    line.push_suggestion(suggestion, settled);
                }
            }
        }
        line
    }
}

/// Where a part of the text is, one box per line, as high as its letters.
fn text_boxes(layout: &TextLayout, text: &str, range: Range<usize>) -> Vec<Bounds<Pixels>> {
    let height = TEXT_SIZE * INK_HEIGHT;
    let inset = (layout.line_height() - height) / 2.0;
    let mut boxes: Vec<Bounds<Pixels>> = Vec::new();
    for (offset, letter) in text[range.clone()].char_indices() {
        let start = range.start + offset;
        let Some(from) = layout.position_for_index(start) else {
            continue;
        };
        let Some(to) = layout.position_for_index(start + letter.len_utf8()) else {
            continue;
        };
        let top = to.y + inset;
        let starts_line = boxes.last().is_none_or(|line| line.top() != top);
        if starts_line {
            let mut left = from.x;
            let is_wrapped = from.y != to.y;
            if is_wrapped {
                left = layout.bounds().left();
            }
            let corner = point(left, top);
            boxes.push(Bounds::new(corner, size(px(0.0), height)));
        }
        if let Some(line) = boxes.last_mut() {
            line.size.width = to.x - line.left();
        }
    }
    boxes
}

/// Where the suggestions were last drawn, from the corner of the paragraph.
#[derive(Clone, Default, PartialEq)]
struct ProsePlaces {
    width: f64,
    marks: Vec<(&'static str, Vec<Bounds<Pixels>>)>,
}

impl ProsePlaces {
    fn boxes_of(&self, id: &str) -> &[Bounds<Pixels>] {
        let found = self.marks.iter().find(|(mark, _)| *mark == id);
        found.map_or(&[], |(_, boxes)| boxes.as_slice())
    }

    /// The card goes under the last line of its suggestion.
    fn card_place_of(&self, id: &str) -> Option<CardPlace> {
        let last = self.boxes_of(id).last()?;
        let left = f64::from(last.left());
        let bottom = f64::from(last.bottom());
        Some(place_from(left, self.width, bottom))
    }
}

fn moved_index_of(current_index: Option<usize>, step: isize, count: usize) -> usize {
    let Some(current) = current_index else {
        return first_index_for(step, count);
    };
    let current = current as isize;
    let count = count as isize;
    let moved = current + step;
    let shifted = moved + count;
    let wrapped = shifted % count;
    wrapped as usize
}

fn first_index_for(step: isize, count: usize) -> usize {
    if step > 0 {
        return 0;
    }
    count - 1
}

fn card_suggestion_of(is_card_open: bool, active: Option<Suggestion>) -> Option<Suggestion> {
    if !is_card_open {
        return None;
    }
    active
}

fn left_words_of(left: usize, total: usize) -> Vec<WordRollWord> {
    if left == 0 {
        return vec!["All".into(), total.to_string().into(), "settled".into()];
    }
    let value = left as f64;
    let count_word = WordRollWord::node(
        "left",
        left.to_string(),
        MotionNumber::new().value(value).into_any_element(),
    );
    vec![
        count_word,
        "of".into(),
        total.to_string().into(),
        "left".into(),
    ]
}

fn position_of(suggestions: &[Suggestion], id: &str) -> usize {
    let index = suggestions.iter().position(|entry| entry.id == id);
    index.map_or(0, |found| found + 1)
}

fn pending_of(suggestions: &[Suggestion], decisions: &HashMap<&str, Settled>) -> Vec<Suggestion> {
    let pending = suggestions
        .iter()
        .filter(|entry| !decisions.contains_key(entry.id));
    pending.copied().collect()
}

fn active_of(pending: &[Suggestion], id: Option<&str>) -> Option<Suggestion> {
    let found = pending.iter().find(|entry| Some(entry.id) == id);
    found.copied()
}

fn first_id_of(pending: &[Suggestion]) -> Option<&'static str> {
    let first = pending.first();
    first.map(|entry| entry.id)
}

fn pending_after(
    suggestions: &[Suggestion],
    id: &str,
    decisions: &HashMap<&str, Settled>,
) -> Option<Suggestion> {
    let index = suggestions.iter().position(|entry| entry.id == id)?;
    let (earlier, rest) = suggestions.split_at(index);
    let later = &rest[1..];
    let order = later.iter().chain(earlier);
    let mut waiting = order.filter(|entry| !decisions.contains_key(entry.id));
    waiting.next().copied()
}

fn card_motion_of(place: CardPlace, glide: Transition) -> PresenceMotion {
    PresenceMotion {
        initial: Target {
            opacity: Some(0.0),
            scale: Some(0.97),
            x: Some(place.left),
            y: Some(place.top),
            ..Target::NONE
        },
        animate: Target {
            opacity: Some(1.0),
            scale: Some(1.0),
            x: Some(place.left),
            y: Some(place.top),
            ..Target::NONE
        },
        exit: Target {
            opacity: Some(0.0),
            scale: Some(0.97),
            x: Some(place.left),
            y: Some(place.top),
            ..Target::NONE
        },
        transition: glide,
        delay: 0.0,
        exit_transition: CARD_EXIT,
        exit_delay: 0.0,
    }
}

#[derive(Clone, Copy)]
struct ProseState {
    pieces: &'static [ProsePiece],
    decisions: Signal<HashMap<&'static str, Settled>>,
    history: Signal<Vec<Vec<&'static str>>>,
    active_id: Signal<Option<&'static str>>,
    is_card_open: Signal<bool>,
    notice: Signal<String>,
    is_returning_focus: Signal<bool>,
    /// The suggestion that has the focus.
    focused_id: Signal<Option<&'static str>>,
}

impl ProseState {
    fn position_of(self, id: &str) -> usize {
        let suggestions = suggestions_of(self.pieces);
        position_of(&suggestions, id)
    }

    fn pending(self) -> Vec<Suggestion> {
        let suggestions = suggestions_of(self.pieces);
        let decided = self.decisions.peek();
        pending_of(&suggestions, &decided)
    }

    fn active(self) -> Option<Suggestion> {
        let id = *self.active_id.peek();
        let pending = self.pending();
        active_of(&pending, id)
    }

    fn focus_mark(self, id: &str) {
        page::focus_on(&format!("[data-{}]", mark_name_of(id)));
    }

    fn activate(self, id: &'static str) {
        let is_returning_focus = self.is_returning_focus;
        let is_returning = *is_returning_focus.peek();
        is_returning_focus.set(false);
        let active_id = self.active_id;
        active_id.set(Some(id));
        if !is_returning {
            let is_card_open = self.is_card_open;
            is_card_open.set(true);
        }
    }

    fn close(self) {
        let active_id = self.active_id;
        active_id.set(None);
        let is_card_open = self.is_card_open;
        is_card_open.set(false);
    }

    fn decide(self, id: &'static str, decision: Decision) {
        let settled = Settled {
            decision,
            at: now_ms(),
        };
        let decisions = self.decisions;
        decisions.with_mut(|current| {
            current.insert(id, settled);
        });
        let history = self.history;
        history.with_mut(|entries| entries.push(vec![id]));
        let position = self.position_of(id);
        let word = decision_word_of(decision);
        let notice = self.notice;
        notice.set(format!("Suggestion {position} {word}"));
        let suggestions = suggestions_of(self.pieces);
        let decided = decisions.peek().clone();
        let next = pending_after(&suggestions, id, &decided);
        if let Some(next) = next {
            self.focus_mark(next.id);
            return;
        }
        self.close();
        page::focus_on(&format!("[data-{UNDO_MARK}]"));
    }

    fn decide_all(self, decision: Decision) {
        let pending = self.pending();
        let ids: Vec<&'static str> = pending.iter().map(|entry| entry.id).collect();
        if ids.is_empty() {
            return;
        }
        let settled = Settled {
            decision,
            at: now_ms(),
        };
        let decisions = self.decisions;
        decisions.with_mut(|current| {
            for id in &ids {
                current.insert(id, settled);
            }
        });
        let decided = count_of(ids.len(), "suggestion", None);
        let history = self.history;
        history.with_mut(|entries| entries.push(ids));
        self.close();
        let word = decision_word_of(decision);
        let notice = self.notice;
        notice.set(format!("{decided} {word}"));
    }

    fn undo(self) {
        let last = self.history.peek().last().cloned();
        let Some(last) = last else {
            return;
        };
        let history = self.history;
        history.with_mut(|entries| {
            entries.pop();
        });
        let decisions = self.decisions;
        decisions.with_mut(|current| {
            for id in &last {
                current.remove(id);
            }
        });
        let notice = self.notice;
        notice.set("Last decision undone".to_string());
        if let Some(first_id) = last.first() {
            self.focus_mark(first_id);
        }
    }

    fn move_by(self, step: isize) {
        let pending = self.pending();
        if pending.is_empty() {
            return;
        }
        let current_id = *self.active_id.peek();
        let current_index = pending
            .iter()
            .position(|entry| Some(entry.id) == current_id);
        let index = moved_index_of(current_index, step, pending.len());
        self.focus_mark(pending[index].id);
    }

    fn close_card(self) {
        let is_card_open = self.is_card_open;
        is_card_open.set(false);
        let Some(id) = *self.active_id.peek() else {
            return;
        };
        let is_returning_focus = self.is_returning_focus;
        is_returning_focus.set(true);
        self.focus_mark(id);
    }

    fn handle_keys(self, event: KeyDownEvent) {
        if !is_shortcut_key(&event) {
            return;
        }
        let pressed = html::key_of(&event).to_string();
        let key = pressed.to_lowercase();
        let is_arrow = key.starts_with("arrow");
        let is_on_mark = self.focused_id.peek().is_some();
        let blocks_arrow = is_arrow && !is_on_mark;
        if blocks_arrow {
            return;
        }
        if key == "escape" {
            self.close_card();
            return;
        }
        if NEXT_KEYS.contains(&key.as_str()) {
            prevent_default();
            self.move_by(1);
            return;
        }
        if PREVIOUS_KEYS.contains(&key.as_str()) {
            prevent_default();
            self.move_by(-1);
            return;
        }
        let Some(current) = self.active() else {
            return;
        };
        if key == "y" {
            prevent_default();
            self.decide(current.id, Decision::Accepted);
            return;
        }
        if key == "n" {
            prevent_default();
            self.decide(current.id, Decision::Rejected);
        }
    }

    /// The card closes once the focus is out of the paragraph for good.
    fn focus_moved(self) {
        let close_if_left = move || {
            let stays_inside = page::has_focus_inside(&format!("[data-{PROSE_MARK}]"));
            if !stays_inside {
                self.is_card_open.set(false);
            }
        };
        start_timeout(close_if_left, FOCUS_SETTLES_MS);
    }

    fn focus_left(self, id: &'static str) {
        let is_still_there = *self.focused_id.peek() == Some(id);
        if is_still_there {
            self.focused_id.set(None);
        }
    }
}

fn is_opening_key(event: &KeyDownEvent) -> bool {
    let key = html::key_of(event);
    let is_enter = key == WebKey::Enter;
    let is_space = key.to_string() == " ";
    is_enter || is_space
}

fn line_look(line: Bounds<Pixels>, origin: Point<Pixels>) -> Look {
    Look::new()
        .absolute()
        .left(line.left() - origin.x)
        .top(line.top() - origin.y)
        .w(line.size.width)
        .h(line.size.height)
        .cursor_pointer()
        .rounded(PART_RADIUS)
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
}

/// What can be pressed over the letters of a suggestion: one box per line, the first one has the focus.
struct SuggestionMark {
    key: Key,
    suggestion: Suggestion,
    label: String,
    lines: Vec<Bounds<Pixels>>,
    is_active: bool,
    is_expanded: bool,
    is_tab_stop: bool,
    is_ringed: bool,
    state: ProseState,
}

component!(SuggestionMark);

impl RenderOnce for SuggestionMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            suggestion,
            label,
            lines,
            is_active,
            is_expanded,
            is_tab_stop,
            is_ringed,
            state,
            ..
        } = self;
        let id = suggestion.id;
        let mut tone = Look::new();
        if is_active {
            tone = tone.bg(theme().foreground.opacity(0.06));
        }
        if is_ringed {
            tone = tone.ring(px(2.0), theme().ring.opacity(0.4));
        }
        let mut lines = lines.into_iter();
        let first = lines.next().unwrap_or_default();
        let mut tab_index = -1;
        if is_tab_stop {
            tab_index = 0;
        }
        let rest_tone = tone.clone();
        let others = lines.map(move |line| {
            html::tag()
                .look(cn([line_look(line, first.origin), rest_tone.clone()]))
                .on_click(move |_| state.focus_mark(id))
        });
        html::tag()
            .look(cn([line_look(first, Point::default()), tone]))
            .role(Role::Button)
            .tabindex(tab_index)
            .aria_label(label)
            .aria_expanded(is_expanded)
            .data(mark_name_of(id), true)
            .on_focus(move |_| {
                state.focused_id.set(Some(id));
                state.activate(id);
            })
            .on_blur(move |_| state.focus_left(id))
            .on_click(move |_| state.activate(id))
            .on_key_down(move |event: KeyDownEvent| {
                if is_opening_key(&event) {
                    prevent_default();
                    state.activate(id);
                }
            })
            .children(others)
    }
}

/// The paragraph: the tints of its parts, then its letters. It notes where the suggestions are.
fn prose_text(line: ProseLine, places: Signal<ProsePlaces>) -> impl IntoElement {
    let highlights: Vec<(Range<usize>, HighlightStyle)> = line
        .runs
        .iter()
        .map(|run| (run.range.clone(), run.style))
        .collect();
    let text = StyledText::new(line.text.clone()).with_highlights(highlights);
    let layout = text.layout().clone();
    let paint = move |bounds: Bounds<Pixels>, (), window: &mut Window, _: &mut App| {
        for run in &line.runs {
            for part in text_boxes(&layout, &line.text, run.range.clone()) {
                window.paint_quad(fill(part, run.background).corner_radii(PART_RADIUS));
            }
        }
        let mut marks = Vec::new();
        for (id, range) in &line.marks {
            let mut boxes = text_boxes(&layout, &line.text, range.clone());
            for part in &mut boxes {
                part.origin -= bounds.origin;
            }
            marks.push((*id, boxes));
        }
        let drawn = ProsePlaces {
            width: f64::from(bounds.size.width),
            marks,
        };
        let has_moved = *places.peek() != drawn;
        if has_moved {
            places.set(drawn);
            window.request_animation_frame();
        }
    };
    div()
        .look(
            Look::new()
                .relative()
                .text_size(TEXT_SIZE)
                .line_height(rems(2.0)),
        )
        .child(canvas(|_, _, _| (), paint).absolute().inset_0())
        .child(text)
}

struct ProseDiff {
    key: Key,
    pieces: &'static [ProsePiece],
}

component!(ProseDiff);

impl ProseDiff {
    #[track_caller]
    pub fn new(pieces: &'static [ProsePiece]) -> Self {
        Self {
            key: Key::here(),
            pieces,
        }
    }
}

impl RenderOnce for ProseDiff {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { pieces, .. } = self;

        let state = ProseState {
            pieces,
            decisions: use_signal(window, cx, HashMap::new),
            history: use_signal(window, cx, Vec::new),
            active_id: use_signal(window, cx, || None),
            is_card_open: use_signal(window, cx, || false),
            notice: use_signal(window, cx, String::new),
            is_returning_focus: use_signal(window, cx, || false),
            focused_id: use_signal(window, cx, || None),
        };
        let places = use_signal(window, cx, ProsePlaces::default);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let suggestions = suggestions_of(pieces);
        let decided = (state.decisions)();
        let line = ProseLine::of(pieces, &decided);
        if line.is_settling {
            window.request_animation_frame();
        }
        let pending = pending_of(&suggestions, &decided);
        let total = suggestions.len();
        let left_words = left_words_of(pending.len(), total);
        let active_id = (state.active_id)();
        let active = active_of(&pending, active_id);
        let first_id = first_id_of(&pending);
        let active_stop = active.map(|entry| entry.id);
        let tab_stop_id = active_stop.or(first_id);
        let is_card_open = (state.is_card_open)();
        let focused_id = (state.focused_id)();
        let shows_ring = page::is_focus_visible();
        let card_suggestion = card_suggestion_of(is_card_open, active);
        let kept_card = use_hook(window, cx, || CopyValue::new(None::<Suggestion>));
        if card_suggestion.is_some() {
            kept_card.set(card_suggestion);
        }
        let shown_card = kept_card.get();
        let shown_id = shown_card.map(|entry| entry.id).unwrap_or_default();
        let drawn = places();
        let kept_place = use_hook(window, cx, || CopyValue::new(CardPlace::default()));
        if let Some(place) = drawn.card_place_of(shown_id) {
            kept_place.set(place);
        }
        let glide = spring_of(should_reduce_motion());
        let card = use_presence(
            window,
            cx,
            card_suggestion.is_some(),
            card_motion_of(kept_place.get(), glide),
        );
        let card_position = position_of(&suggestions, shown_id);
        let card_label = format!("Suggestion {card_position} of {total}");
        let card_reason = shown_card.map(|entry| entry.reason).unwrap_or_default();
        let has_history = !(state.history)().is_empty();
        let has_pending = !pending.is_empty();
        let marks = pending.iter().map(|suggestion| {
            let id = suggestion.id;
            let position = position_of(&suggestions, id);
            let is_active = active_id == Some(id);
            SuggestionMark {
                key: Key::here().named(id),
                suggestion: *suggestion,
                label: format!("Suggestion {position} of {total}: {}", suggestion.reason),
                lines: drawn.boxes_of(id).to_vec(),
                is_active,
                is_expanded: is_active && is_card_open,
                is_tab_stop: tab_stop_id == Some(id),
                is_ringed: shows_ring && focused_id == Some(id),
                state,
            }
        });
        html::tag()
            .look(Look::new().flex().flex_col().gap_3())
            .data(PROSE_MARK, true)
            .on_key_down(move |event| state.handle_keys(event))
            .on_focus_out(move |_| state.focus_moved())
            .child(
                div()
                    .look(Look::new().relative())
                    .child(prose_text(line, places))
                    .children(marks)
                    .when(card.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new()
                                        .surface_raised()
                                        .absolute()
                                        .z(20)
                                        .flex()
                                        .flex_col()
                                        .gap_2()
                                        .rounded(theme().radius_xl)
                                        .p_2p5()
                                        .left_0()
                                        .top_0()
                                        .w(px(CARD_WIDTH as f32)),
                                    card.look(),
                                ]))
                                .role(Role::Group)
                                .aria_label(card_label)
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .items_baseline()
                                                .justify_between()
                                                .gap_2()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().foreground)
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(card_reason),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .flex_shrink_0()
                                                        .tabular(),
                                                )
                                                .child(format!("{card_position} of {total}")),
                                        ),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().items_center().gap_1p5())
                                        .child(
                                            Button::new()
                                                .r#type("button")
                                                .size(ButtonSize::Sm)
                                                .on_click(move |_| {
                                                    state.decide(shown_id, Decision::Accepted)
                                                })
                                                .child(CheckIcon::new())
                                                .child("Accept")
                                                .child(
                                                    Kbd::new()
                                                        .look(Look::new().ml_0p5())
                                                        .child("Y"),
                                                ),
                                        )
                                        .child(
                                            Button::new()
                                                .r#type("button")
                                                .size(ButtonSize::Sm)
                                                .variant(ButtonVariant::Outline)
                                                .on_click(move |_| {
                                                    state.decide(shown_id, Decision::Rejected)
                                                })
                                                .child(XIcon::new())
                                                .child("Reject")
                                                .child(
                                                    Kbd::new()
                                                        .look(Look::new().ml_0p5())
                                                        .child("N"),
                                                ),
                                        ),
                                )
                                .carried(card),
                        )
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_w_0()
                                    .flex_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(WordRoll::new().words(left_words)),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .disabled(!has_history)
                            .focusable_when_disabled(true)
                            .data(UNDO_MARK, true)
                            .on_click(move |_| state.undo())
                            .child(RotateCcwIcon::new())
                            .child("Undo"),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .disabled(!has_pending)
                            .on_click(move |_| state.decide_all(Decision::Rejected))
                            .child("Reject all"),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .disabled(!has_pending)
                            .on_click(move |_| state.decide_all(Decision::Accepted))
                            .child("Accept all"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .hidden()
                            .items_center()
                            .gap_1()
                            .text_xs()
                            .line_height(rems(1.0))
                            .at_container(px(448.0), |look| look.flex()),
                    )
                    .child(Kbd::new().child("J"))
                    .child(Kbd::new().child("K"))
                    .child(" move, ")
                    .child(Kbd::new().child("Y"))
                    .child(" accepts, ")
                    .child(Kbd::new().child("N"))
                    .child(" rejects"),
            )
            .child(LiveRegion::new().message((state.notice)()))
    }
}

const fn suggestion(
    id: &'static str,
    removed: &'static str,
    added: &'static str,
    reason: &'static str,
) -> ProsePiece {
    ProsePiece::Suggestion(Suggestion {
        id,
        removed,
        added,
        reason,
    })
}

const PIECES: &[ProsePiece] = &[
    suggestion(
        "opening",
        "We are pleased to announce that starting from",
        "From",
        "A shorter opening",
    ),
    ProsePiece::Text(" 1 October, Brightmoor will "),
    suggestion("verb", "charge", "bill", "Matches the word on the invoice"),
    ProsePiece::Text(" a flat fee of 18.40 EUR per pallet on bulk orders"),
    suggestion(
        "threshold",
        "",
        " of 40 pallets or more",
        "Says which orders the fee covers",
    ),
    ProsePiece::Text(". This makes pricing "),
    suggestion("grammar", "more ", "", "Fixes the grammar"),
    ProsePiece::Text(
        "simpler for our customers. Orders under 40 pallets keep the tiered rates they have today. ",
    ),
    suggestion(
        "closing",
        "If you have any questions, please do not hesitate to contact your account manager.",
        "Questions? Your account manager can help.",
        "Shorter and warmer",
    ),
];

pub struct Review11 {
    key: Key,
}

component!(Review11);
ndekoui_gpui::default_new!(Review11);

#[allow(dead_code)]
impl Review11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Review11 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let color = series_color_of(SeriesSlot::Three);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .container()
                    .w_full()
                    .max_w(rems(38.0))
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mb_3()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(MeshTile::new().seed("Writer").color(color))
                    .child(
                        html::inline()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Writer"),
                            )
                            .child(" suggests five edits to the customer notice"),
                    ),
            )
            .child(ProseDiff::new(PIECES))
    }
}
