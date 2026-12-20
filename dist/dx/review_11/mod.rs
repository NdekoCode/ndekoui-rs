use std::collections::HashMap;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, RotateCcwIcon, XIcon};
use ndekoui_dioxus::motion::{EASE_IN_OUT, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::{WordRoll, WordRollWord};
use crate::components::agent_run::{SeriesSlot, series_color_of};
use crate::components::motion_presets::spring_of;
use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::kbd::Kbd;
use crate::components::live_region::LiveRegion;
use crate::components::mesh_tile::MeshTile;

use self::parts::keys::is_shortcut_key;
use self::parts::use_container_width::{WidthBox, use_container_width};

/// An edit suggested inside the prose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Suggestion {
    pub id: &'static str,
    /// Words the edit takes out; empty for an insertion.
    pub removed: &'static str,
    /// Words the edit puts in; empty for a deletion.
    pub added: &'static str,
    /// Why the edit helps, in a few words.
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

/// Where the card sits inside the paragraph's box.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct CardPlace {
    left: f64,
    top: f64,
}

const CARD_WIDTH: f64 = 256.0;

const CARD_GAP: f64 = 6.0;

const NEXT_KEYS: [&str; 3] = ["j", "arrowright", "arrowdown"];

const PREVIOUS_KEYS: [&str; 3] = ["k", "arrowleft", "arrowup"];

const REMOVED_PART: &str = "rounded-[3px] line-through decoration-1 transition-[color,background-color,text-decoration-color] duration-300";

const ADDED_PART: &str = "rounded-[3px] underline decoration-1 underline-offset-[3px] transition-[color,background-color,text-decoration-color] duration-300";

const MARK: &str = "focus-visible:ring-ring/40 cursor-pointer rounded-[3px] box-decoration-clone transition-[background-color,box-shadow] duration-150 outline-none focus-visible:ring-2";

/// A part of a mark leaves with a short fade and comes back at rest.
const PART_MOTION: PresenceMotion = PresenceMotion {
    initial: Target::NONE,
    animate: Target::NONE,
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: Transition::Instant,
    delay: 0.0,
    exit_transition: Transition::tween(0.15, EASE_IN_OUT),
    exit_delay: 0.0,
};

const CARD_EXIT: Transition = Transition::tween(0.1, EASE_IN_OUT);

/// Where the scripts take the mark of the paragraph's box.
const MARK_SLOT: &str = "__MARK__";

/// Where the scripts take the position of a suggestion.
const POSITION_SLOT: &str = "__POSITION__";

/// Where the last line of a pending mark sits in the paragraph's box: its
/// left edge, the box's width and the line's bottom.
const READ_MARK: &str = r#"
const container = document.querySelector(`[data-ndekoui-width="__MARK__"]`);
const mark = container?.querySelector(`[role="button"][aria-label^="Suggestion __POSITION__ of "]`);
if (!mark) {
  return null;
}
const origin = container.getBoundingClientRect();
const fragments = mark.getClientRects();
const last = fragments[fragments.length - 1] ?? mark.getBoundingClientRect();
return [last.left - origin.left, origin.width, last.bottom - origin.top];
"#;

const FOCUS_MARK: &str = r#"
const container = document.querySelector(`[data-ndekoui-width="__MARK__"]`);
container?.querySelector(`[role="button"][aria-label^="Suggestion __POSITION__ of "]`)?.focus();
"#;

/// Focuses a mark on the next frame, once an undone decision has turned
/// it back into a button.
const FOCUS_MARK_SOON: &str = r#"
await new Promise((resolve) => requestAnimationFrame(resolve));
const container = document.querySelector(`[data-ndekoui-width="__MARK__"]`);
container?.querySelector(`[role="button"][aria-label^="Suggestion __POSITION__ of "]`)?.focus();
"#;

/// Focuses Undo: the first button of the row under the paragraph.
const FOCUS_UNDO: &str = r#"
const container = document.querySelector(`[data-ndekoui-width="__MARK__"]`);
container?.parentElement?.querySelector(":scope > div:nth-of-type(2) > button")?.focus();
"#;

/// Whether the focus that just left an element stayed inside the piece,
/// read once the next element has it.
const READ_FOCUS_INSIDE: &str = r#"
await new Promise((resolve) => setTimeout(resolve));
const container = document.querySelector(`[data-ndekoui-width="__MARK__"]`);
const root = container?.parentElement;
return Boolean(root?.contains(document.activeElement));
"#;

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

fn removed_tone_of(decision: Option<Decision>) -> &'static str {
    if decision == Some(Decision::Rejected) {
        return "decoration-transparent bg-transparent text-foreground";
    }
    "decoration-destructive-ink/70 bg-destructive/10 text-destructive-ink"
}

fn added_tone_of(decision: Option<Decision>) -> &'static str {
    if decision == Some(Decision::Accepted) {
        return "decoration-transparent bg-transparent text-foreground";
    }
    "decoration-success-foreground/70 bg-success/10 text-success-foreground"
}

fn tab_index_of(is_tab_stop: bool) -> &'static str {
    if is_tab_stop {
        return "0";
    }
    "-1"
}

fn active_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground/[0.06]";
    }
    ""
}

/// A motion style, or no attribute at all when it is empty, as React
/// writes none for an element at rest.
fn style_attribute_of(style: String) -> Option<String> {
    if style.is_empty() {
        return None;
    }
    Some(style)
}

/// Under the last line of the mark, kept inside the paragraph so it never
/// runs off a narrow piece.
fn place_from(raw_left: f64, width: f64, line_bottom: f64) -> CardPlace {
    let room_left = width - CARD_WIDTH;
    let max_left = room_left.max(0.0);
    let bounded_left = raw_left.min(max_left);
    let left = bounded_left.max(0.0);
    let top = line_bottom + CARD_GAP;
    CardPlace { left, top }
}

fn script_of(template: &str, mark: &str, position: usize) -> String {
    let with_mark = template.replace(MARK_SLOT, mark);
    with_mark.replace(POSITION_SLOT, &position.to_string())
}

async fn read_place(mark: String, position: usize) -> Option<CardPlace> {
    let source = script_of(READ_MARK, &mark, position);
    let script = document::eval(&source);
    let answer = script.join::<Option<[f64; 3]>>().await;
    let [raw_left, width, line_bottom] = answer.ok()??;
    let place = place_from(raw_left, width, line_bottom);
    Some(place)
}

/// From no active mark, moving forward lands on the first and moving back
/// on the last.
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
        rsx! {
            MotionNumber { value }
        },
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

fn pending_of(suggestions: &[Suggestion], decisions: &HashMap<&str, Decision>) -> Vec<Suggestion> {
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

/// The next suggestion still waiting after `id`, wrapping to the start.
fn pending_after(
    suggestions: &[Suggestion],
    id: &str,
    decisions: &HashMap<&str, Decision>,
) -> Option<Suggestion> {
    let index = suggestions.iter().position(|entry| entry.id == id)?;
    let (earlier, rest) = suggestions.split_at(index);
    let later = &rest[1..];
    let order = later.iter().chain(earlier);
    let mut waiting = order.filter(|entry| !decisions.contains_key(entry.id));
    waiting.next().copied()
}

/// The card's looks: it rises in where the mark is and glides when the
/// mark moves.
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

/// A card that stays glides to a new place, as motion animates a changed
/// `animate`; the presence's own transition, written after, wins while it
/// enters or leaves.
fn card_style_of(look: String, glide: Transition) -> String {
    let timing = glide.css_timing();
    let moving = timing.transition("transform");
    format!("width:{CARD_WIDTH}px;transition:{moving};{look}")
}

/// The piece's state, shared by its handlers.
#[derive(Clone, Copy, PartialEq)]
struct ProseState {
    pieces: &'static [ProsePiece],
    decisions: Signal<HashMap<&'static str, Decision>>,
    history: Signal<Vec<Vec<&'static str>>>,
    active_id: Signal<Option<&'static str>>,
    is_card_open: Signal<bool>,
    place: Signal<CardPlace>,
    notice: Signal<String>,
    is_returning_focus: Signal<bool>,
    /// Whether a mark holds the focus: arrows move only from a mark.
    is_on_mark: Signal<bool>,
    width_box: WidthBox,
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

    /// Runs a script that needs no answer, once the paragraph has mounted.
    fn run(self, template: &str, position: usize) {
        let Some(mark) = self.width_box.mark() else {
            return;
        };
        let source = script_of(template, &mark, position);
        // The script needs no answer: it runs on its own.
        let _ = document::eval(&source);
    }

    fn focus_mark(self, id: &str) {
        let position = self.position_of(id);
        self.run(FOCUS_MARK, position);
    }

    fn place_card(self, id: &str) {
        let Some(mark) = self.width_box.mark() else {
            return;
        };
        let position = self.position_of(id);
        let mut place = self.place;
        spawn(async move {
            let Some(next) = read_place(mark, position).await else {
                return;
            };
            place.set(next);
        });
    }

    fn activate(self, id: &'static str) {
        let mut is_returning_focus = self.is_returning_focus;
        let is_returning = *is_returning_focus.peek();
        is_returning_focus.set(false);
        let mut active_id = self.active_id;
        active_id.set(Some(id));
        if !is_returning {
            let mut is_card_open = self.is_card_open;
            is_card_open.set(true);
        }
        self.place_card(id);
    }

    fn close(self) {
        let mut active_id = self.active_id;
        active_id.set(None);
        let mut is_card_open = self.is_card_open;
        is_card_open.set(false);
    }

    fn decide(self, id: &'static str, decision: Decision) {
        let mut decisions = self.decisions;
        decisions.with_mut(|current| {
            current.insert(id, decision);
        });
        let mut history = self.history;
        history.with_mut(|entries| entries.push(vec![id]));
        let position = self.position_of(id);
        let word = decision_word_of(decision);
        let mut notice = self.notice;
        notice.set(format!("Suggestion {position} {word}"));
        let suggestions = suggestions_of(self.pieces);
        let decided = decisions.peek().clone();
        let next = pending_after(&suggestions, id, &decided);
        if let Some(next) = next {
            self.focus_mark(next.id);
            return;
        }
        self.close();
        self.run(FOCUS_UNDO, 0);
    }

    fn decide_all(self, decision: Decision) {
        let pending = self.pending();
        let ids: Vec<&'static str> = pending.iter().map(|entry| entry.id).collect();
        if ids.is_empty() {
            return;
        }
        let mut decisions = self.decisions;
        decisions.with_mut(|current| {
            for id in &ids {
                current.insert(id, decision);
            }
        });
        let decided = count_of(ids.len(), "suggestion", None);
        let mut history = self.history;
        history.with_mut(|entries| entries.push(ids));
        self.close();
        let word = decision_word_of(decision);
        let mut notice = self.notice;
        notice.set(format!("{decided} {word}"));
    }

    fn undo(self) {
        let last = self.history.peek().last().cloned();
        let Some(last) = last else {
            return;
        };
        let mut history = self.history;
        history.with_mut(|entries| {
            entries.pop();
        });
        let mut decisions = self.decisions;
        decisions.with_mut(|current| {
            for id in &last {
                current.remove(id);
            }
        });
        let mut notice = self.notice;
        notice.set("Last decision undone".to_string());
        let Some(first_id) = last.first() else {
            return;
        };
        let position = self.position_of(first_id);
        self.run(FOCUS_MARK_SOON, position);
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
        let mut is_card_open = self.is_card_open;
        is_card_open.set(false);
        let Some(id) = *self.active_id.peek() else {
            return;
        };
        let mut is_returning_focus = self.is_returning_focus;
        is_returning_focus.set(true);
        self.focus_mark(id);
    }

    fn handle_keys(self, event: KeyboardEvent) {
        if !is_shortcut_key(&event) {
            return;
        }
        let pressed = event.key().to_string();
        let key = pressed.to_lowercase();
        let is_arrow = key.starts_with("arrow");
        let is_on_mark = *self.is_on_mark.peek();
        let blocks_arrow = is_arrow && !is_on_mark;
        if blocks_arrow {
            return;
        }
        if key == "escape" {
            self.close_card();
            return;
        }
        if NEXT_KEYS.contains(&key.as_str()) {
            event.prevent_default();
            self.move_by(1);
            return;
        }
        if PREVIOUS_KEYS.contains(&key.as_str()) {
            event.prevent_default();
            self.move_by(-1);
            return;
        }
        let Some(current) = self.active() else {
            return;
        };
        if key == "y" {
            event.prevent_default();
            self.decide(current.id, Decision::Accepted);
            return;
        }
        if key == "n" {
            event.prevent_default();
            self.decide(current.id, Decision::Rejected);
        }
    }

    /// Closes the card once the focus has left the piece.
    fn track_focus_leaving(self) {
        let Some(mark) = self.width_box.mark() else {
            return;
        };
        let source = script_of(READ_FOCUS_INSIDE, &mark, 0);
        let mut is_card_open = self.is_card_open;
        spawn(async move {
            let script = document::eval(&source);
            let answer = script.join::<bool>().await;
            let stays_inside = answer.unwrap_or(true);
            if !stays_inside {
                is_card_open.set(false);
            }
        });
    }

    fn mark_focus(self, is_focused: bool) {
        let mut is_on_mark = self.is_on_mark;
        is_on_mark.set(is_focused);
    }
}

/// A suggestion inside the prose: what it takes out and what it puts in,
/// a button while it waits for a decision.
#[component]
fn SuggestionMark(
    suggestion: Suggestion,
    decision: Option<Decision>,
    position: usize,
    total: usize,
    is_active: bool,
    is_tab_stop: bool,
    card_id: String,
    is_card_open: bool,
    on_activate: EventHandler<&'static str>,
    on_mark_focus: EventHandler<bool>,
) -> Element {
    let is_pending = decision.is_none();
    let has_removed = !suggestion.removed.is_empty();
    let has_added = !suggestion.added.is_empty();
    let keeps_removed = decision != Some(Decision::Accepted);
    let keeps_added = decision != Some(Decision::Rejected);
    let shows_removed = has_removed && keeps_removed;
    let shows_added = has_added && keeps_added;
    let removed = use_presence(shows_removed, PART_MOTION);
    let added = use_presence(shows_added, PART_MOTION);
    let removed_class = cn(&[REMOVED_PART, removed_tone_of(decision)]);
    let added_class = cn(&[ADDED_PART, added_tone_of(decision)]);
    let label = format!("Suggestion {position} of {total}: {}", suggestion.reason);
    let role = is_pending.then_some("button");
    let index = tab_index_of(is_tab_stop);
    let tab_index = is_pending.then_some(index);
    let aria_label = is_pending.then_some(label);
    let is_expanded = is_active && is_card_open;
    let expanded = is_pending.then_some(is_expanded.to_string());
    let controls = is_pending.then_some(card_id);
    let tone = active_tone_of(is_active);
    let mark_class = is_pending.then(|| cn(&[MARK, tone]));
    let id = suggestion.id;
    let activate = move || {
        if is_pending {
            on_activate.call(id);
        }
    };
    rsx! {
        span {
            role,
            tabindex: tab_index,
            aria_label,
            aria_expanded: expanded,
            aria_controls: controls,
            onfocus: move |_| {
                on_mark_focus.call(true);
                activate();
            },
            onblur: move |_| on_mark_focus.call(false),
            onclick: move |_| activate(),
            onkeydown: move |event: KeyboardEvent| {
                let key = event.key();
                let is_enter = key == Key::Enter;
                let is_space = key.to_string() == " ";
                let opens = is_enter || is_space;
                if !opens {
                    return;
                }
                event.prevent_default();
                activate();
            },
            class: mark_class,
            if removed.is_mounted() {
                span {
                    class: removed_class,
                    style: style_attribute_of(removed.style()),
                    "data-ndekoui-presence": removed.mark(),
                    onmounted: move |event| removed.on_mounted(event),
                    if is_pending {
                        span { class: "sr-only", "Delete: " }
                    }
                    "{suggestion.removed}"
                }
            }
            if added.is_mounted() {
                span {
                    class: added_class,
                    style: style_attribute_of(added.style()),
                    "data-ndekoui-presence": added.mark(),
                    onmounted: move |event| added.on_mounted(event),
                    if is_pending {
                        span { class: "sr-only", " Insert: " }
                    }
                    "{suggestion.added}"
                }
            }
        }
    }
}

/// Suggested edits marked inside a paragraph, each settled from a card
/// that glides to it or with the keys.
#[component]
fn ProseDiff(pieces: &'static [ProsePiece]) -> Element {
    let state = ProseState {
        pieces,
        decisions: use_signal(HashMap::new),
        history: use_signal(Vec::new),
        active_id: use_signal(|| None),
        is_card_open: use_signal(|| false),
        place: use_signal(CardPlace::default),
        notice: use_signal(String::new),
        is_returning_focus: use_signal(|| false),
        is_on_mark: use_signal(|| false),
        width_box: use_container_width(0.0),
    };
    let card_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let suggestions = suggestions_of(pieces);
    let decided = (state.decisions)();
    let pending = pending_of(&suggestions, &decided);
    let total = suggestions.len();
    let left_words = left_words_of(pending.len(), total);
    let active_id = (state.active_id)();
    let active = active_of(&pending, active_id);
    let first_id = first_id_of(&pending);
    let active_stop = active.map(|entry| entry.id);
    let tab_stop_id = active_stop.or(first_id);
    let is_card_open = (state.is_card_open)();
    let card_suggestion = card_suggestion_of(is_card_open, active);
    // A leaving card keeps showing the suggestion it had.
    let mut kept_card = use_hook(|| CopyValue::new(None::<Suggestion>));
    if card_suggestion.is_some() {
        kept_card.set(card_suggestion);
    }
    let shown_card = kept_card.cloned();
    let glide = spring_of(should_reduce_motion());
    let place = (state.place)();
    let card = use_presence(card_suggestion.is_some(), card_motion_of(place, glide));
    let card_style = card_style_of(card.style(), glide);
    let shown_id = shown_card.map(|entry| entry.id).unwrap_or_default();
    let card_position = position_of(&suggestions, shown_id);
    let card_label = format!("Suggestion {card_position} of {total}");
    let card_reason = shown_card.map(|entry| entry.reason).unwrap_or_default();
    let has_history = !(state.history)().is_empty();
    let has_pending = !pending.is_empty();
    // The card follows its mark when the paragraph reflows.
    use_effect(move || {
        // Reading the width reruns this each time the paragraph resizes.
        let _width = state.width_box.width();
        let Some(id) = (state.active_id)() else {
            return;
        };
        state.place_card(id);
    });
    let mark_of = |suggestion: Suggestion| {
        let id = suggestion.id;
        let decision = decided.get(id).copied();
        let position = position_of(&suggestions, id);
        let is_active = active_id == Some(id);
        let is_tab_stop = tab_stop_id == Some(id);
        rsx! {
            SuggestionMark {
                key: "{id}",
                suggestion,
                decision,
                position,
                total,
                is_active,
                is_tab_stop,
                card_id: card_id.clone(),
                is_card_open,
                on_activate: move |id| state.activate(id),
                on_mark_focus: move |is_focused| state.mark_focus(is_focused),
            }
        }
    };
    let piece_of = |piece: &ProsePiece| match *piece {
        ProsePiece::Text(text) => rsx! {
            span { "{text}" }
        },
        ProsePiece::Suggestion(suggestion) => mark_of(suggestion),
    };
    rsx! {
        div {
            onkeydown: move |event| state.handle_keys(event),
            onfocusout: move |_| state.track_focus_leaving(),
            class: "flex flex-col gap-3",
            div {
                class: "relative",
                "data-ndekoui-width": state.width_box.mark(),
                onmounted: move |event| state.width_box.on_mounted(event),
                p { class: "text-[15px] leading-8",
                    for piece in pieces {
                        {piece_of(piece)}
                    }
                }
                if card.is_mounted() {
                    div {
                        id: card_id.clone(),
                        role: "group",
                        aria_label: card_label,
                        class: "surface-raised absolute z-20 flex flex-col gap-2 rounded-xl p-2.5",
                        style: card_style,
                        "data-ndekoui-presence": card.mark(),
                        onmounted: move |event| card.on_mounted(event),
                        p { class: "flex items-baseline justify-between gap-2 text-xs",
                            span { class: "text-foreground font-medium", "{card_reason}" }
                            span { class: "text-muted-foreground shrink-0 tabular-nums",
                                "{card_position} of {total}"
                            }
                        }
                        span { class: "flex items-center gap-1.5",
                            Button {
                                r#type: "button",
                                size: ButtonSize::Sm,
                                onclick: move |_| state.decide(shown_id, Decision::Accepted),
                                CheckIcon {}
                                "Accept"
                                Kbd { class: "ms-0.5", "Y" }
                            }
                            Button {
                                r#type: "button",
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Outline,
                                onclick: move |_| state.decide(shown_id, Decision::Rejected),
                                XIcon {}
                                "Reject"
                                Kbd { class: "ms-0.5", "N" }
                            }
                        }
                    }
                }
            }
            div { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                span { class: "text-muted-foreground min-w-0 flex-1 text-xs",
                    WordRoll { words: left_words }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    disabled: !has_history,
                    focusable_when_disabled: true,
                    onclick: move |_| state.undo(),
                    RotateCcwIcon {}
                    "Undo"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    disabled: !has_pending,
                    onclick: move |_| state.decide_all(Decision::Rejected),
                    "Reject all"
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    disabled: !has_pending,
                    onclick: move |_| state.decide_all(Decision::Accepted),
                    "Accept all"
                }
            }
            p { class: "text-muted-foreground hidden items-center gap-1 text-xs @md:flex",
                Kbd { "J" }
                Kbd { "K" }
                " move, "
                Kbd { "Y" }
                " accepts, "
                Kbd { "N" }
                " rejects"
            }
            LiveRegion { message: (state.notice)() }
        }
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

/// Suggested edits marked inside a paragraph, each accepted or rejected
/// from a card that glides to it or with Y and N, with J and K to move,
/// Undo and a count that rolls.
#[component]
pub fn Review11() -> Element {
    let color = series_color_of(SeriesSlot::Three);
    rsx! {
        div { class: "bg-card hairline-ring ring-border @container w-full max-w-[38rem] rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            p { class: "text-muted-foreground mb-3 flex items-center gap-2 text-xs",
                MeshTile { seed: "Writer", color }
                span {
                    span { class: "text-foreground font-medium", "Writer" }
                    " suggests five edits to the customer notice"
                }
            }
            ProseDiff { pieces: PIECES }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
