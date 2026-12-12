use std::collections::HashMap;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, EventTarget, HtmlElement, Node};
use ndekoui_leptos::icons::{CheckIcon, RotateCcwIcon, XIcon};
use ndekoui_leptos::motion::{EASE_IN_OUT, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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
use super::parts::use_container_width::use_container_width;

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

/// The Undo button: the first button of the row under the paragraph.
const UNDO_SELECTOR: &str = ":scope > div:nth-of-type(2) > button";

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
fn place_of(container: &Element, mark: &Element) -> CardPlace {
    let origin = container.get_bounding_client_rect();
    let fragments = mark.get_client_rects();
    let count = fragments.length();
    let last_index = count.checked_sub(1);
    let last_fragment = last_index.and_then(|index| fragments.get(index));
    let last = last_fragment.unwrap_or_else(|| mark.get_bounding_client_rect());
    let raw_left = last.left() - origin.left();
    let room_left = origin.width() - CARD_WIDTH;
    let max_left = room_left.max(0.0);
    let bounded_left = raw_left.min(max_left);
    let left = bounded_left.max(0.0);
    let line_bottom = last.bottom() - origin.top();
    let top = line_bottom + CARD_GAP;
    CardPlace { left, top }
}

fn element_of(target: Option<EventTarget>) -> Option<HtmlElement> {
    let target = target?;
    target.dyn_into::<HtmlElement>().ok()
}

fn node_of(target: Option<EventTarget>) -> Option<Node> {
    let target = target?;
    target.dyn_into::<Node>().ok()
}

fn is_mark_target(target: Option<EventTarget>) -> bool {
    let Some(element) = element_of(target) else {
        return false;
    };
    let role = element.get_attribute("role");
    role.as_deref() == Some("button")
}

/// The mark of a pending suggestion, found by its position.
fn mark_selector_of(position: usize) -> String {
    format!(r#"[role="button"][aria-label^="Suggestion {position} of "]"#)
}

fn mark_in(container: &Element, position: usize) -> Option<HtmlElement> {
    let selector = mark_selector_of(position);
    let found = container.query_selector(&selector).ok()??;
    found.dyn_into::<HtmlElement>().ok()
}

fn focus_in(root: &Element, selector: &str) {
    let found = root.query_selector(selector);
    let Ok(Some(element)) = found else {
        return;
    };
    let Ok(element) = element.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = element.focus();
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

fn left_words_of(left: Memo<usize>, total: usize) -> Vec<WordRollWord> {
    let count = left.get();
    if count == 0 {
        return vec!["All".into(), total.to_string().into(), "settled".into()];
    }
    let value = Signal::derive(move || left.get() as f64);
    let count_word = WordRollWord::node("left", count.to_string(), move || {
        view! { <MotionNumber value=value /> }
    });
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

/// A suggestion inside the prose: what it takes out and what it puts in,
/// a button while it waits for a decision.
#[component]
fn SuggestionMark(
    suggestion: Suggestion,
    #[prop(into)] decision: Signal<Option<Decision>>,
    position: usize,
    total: usize,
    #[prop(into)] is_active: Signal<bool>,
    #[prop(into)] is_tab_stop: Signal<bool>,
    card_id: String,
    #[prop(into)] is_card_open: Signal<bool>,
    on_activate: Callback<(&'static str, HtmlElement)>,
) -> impl IntoView {
    let is_pending = Signal::derive(move || decision.get().is_none());
    let has_removed = !suggestion.removed.is_empty();
    let has_added = !suggestion.added.is_empty();
    let shows_removed = Signal::derive(move || {
        let keeps_removed = decision.get() != Some(Decision::Accepted);
        has_removed && keeps_removed
    });
    let shows_added = Signal::derive(move || {
        let keeps_added = decision.get() != Some(Decision::Rejected);
        has_added && keeps_added
    });
    let removed = use_presence(shows_removed, PART_MOTION);
    let added = use_presence(shows_added, PART_MOTION);
    let removed_class = move || cn(&[REMOVED_PART, removed_tone_of(decision.get())]);
    let added_class = move || cn(&[ADDED_PART, added_tone_of(decision.get())]);
    let label = StoredValue::new(format!(
        "Suggestion {position} of {total}: {}",
        suggestion.reason
    ));
    let card_id = StoredValue::new(card_id);
    let role = move || is_pending.get().then_some("button");
    let tab_index = move || {
        let index = tab_index_of(is_tab_stop.get());
        is_pending.get().then_some(index)
    };
    let aria_label = move || is_pending.get().then(|| label.get_value());
    let expanded = move || {
        let is_expanded = is_active.get() && is_card_open.get();
        is_pending.get().then_some(is_expanded.to_string())
    };
    let controls = move || is_pending.get().then(|| card_id.get_value());
    let mark_class = move || {
        let tone = active_tone_of(is_active.get());
        is_pending.get().then(|| cn(&[MARK, tone]))
    };
    let activate = move |event: &ev::Event| {
        if !is_pending.get_untracked() {
            return;
        }
        let Some(node) = element_of(event.current_target()) else {
            return;
        };
        on_activate.run((suggestion.id, node));
    };
    let open_from_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_enter = key == "Enter";
        let is_space = key == " ";
        let opens = is_enter || is_space;
        if !opens {
            return;
        }
        event.prevent_default();
        activate(&event);
    };
    view! {
        <span
            role=role
            tabindex=tab_index
            aria-label=aria_label
            aria-expanded=expanded
            aria-controls=controls
            on:focus=move |event: ev::FocusEvent| activate(&event)
            on:click=move |event: ev::MouseEvent| activate(&event)
            on:keydown=open_from_keys
            class=mark_class
        >
            <Show when=move || removed.is_mounted()>
                <span
                    class=removed_class
                    style=move || style_attribute_of(removed.style())
                    node_ref=removed.node()
                >
                    <Show when=move || is_pending.get()>
                        <span class="sr-only">"Delete: "</span>
                    </Show>
                    {suggestion.removed}
                </span>
            </Show>
            <Show when=move || added.is_mounted()>
                <span
                    class=added_class
                    style=move || style_attribute_of(added.style())
                    node_ref=added.node()
                >
                    <Show when=move || is_pending.get()>
                        <span class="sr-only">" Insert: "</span>
                    </Show>
                    {suggestion.added}
                </span>
            </Show>
        </span>
    }
}

/// Suggested edits marked inside a paragraph, each settled from a card
/// that glides to it or with the keys.
#[component]
fn ProseDiff(pieces: &'static [ProsePiece]) -> impl IntoView {
    let decisions = RwSignal::new(HashMap::<&'static str, Decision>::new());
    let history = RwSignal::new(Vec::<Vec<&'static str>>::new());
    let active_id = RwSignal::new(None::<&'static str>);
    let is_card_open = RwSignal::new(false);
    let place = RwSignal::new(CardPlace::default());
    let notice = RwSignal::new(String::new());
    let root_ref = NodeRef::<Div>::new();
    let container_ref = NodeRef::<Div>::new();
    let is_returning_focus = StoredValue::new(false);
    let card_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let suggestions = StoredValue::new(suggestions_of(pieces));
    let total = suggestions.with_value(Vec::len);
    let pending = Memo::new(move |_| {
        let all = suggestions.get_value();
        decisions.with(|decided| pending_of(&all, decided))
    });
    let pending_count = Memo::new(move |_| pending.with(Vec::len));
    let left_words = Signal::derive(move || left_words_of(pending_count, total));
    let active = Memo::new(move |_| {
        let id = active_id.get();
        pending.with(|entries| active_of(entries, id))
    });
    let tab_stop_id = Memo::new(move |_| {
        let first = pending.with(|entries| first_id_of(entries));
        let current = active.get();
        let active_stop = current.map(|entry| entry.id);
        active_stop.or(first)
    });
    let card_suggestion = Memo::new(move |_| card_suggestion_of(is_card_open.get(), active.get()));
    // A leaving card keeps showing the suggestion it had.
    let shown_card = Memo::new(move |previous: Option<&Option<Suggestion>>| {
        let current = card_suggestion.get();
        let kept = previous.copied().flatten();
        current.or(kept)
    });
    let is_card_shown = Signal::derive(move || card_suggestion.get().is_some());
    let glide = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let card_motion = Signal::derive(move || card_motion_of(place.get(), glide.get()));
    let card = use_presence(is_card_shown, card_motion);
    let has_no_history = Signal::derive(move || history.with(Vec::is_empty));
    let has_no_pending = Signal::derive(move || pending_count.get() == 0);
    let width = use_container_width(container_ref, 0.0);
    // The card follows its mark when the paragraph reflows.
    Effect::new(move |_| {
        width.track();
        let Some(id) = active_id.get() else {
            return;
        };
        let Some(container) = container_ref.get() else {
            return;
        };
        let position = suggestions.with_value(|all| position_of(all, id));
        let Some(mark) = mark_in(&container, position) else {
            return;
        };
        let next = place_of(&container, &mark);
        place.set(next);
    });
    let activate = Callback::new(move |(id, node): (&'static str, HtmlElement)| {
        let is_returning = is_returning_focus.get_value();
        is_returning_focus.set_value(false);
        active_id.set(Some(id));
        if !is_returning {
            is_card_open.set(true);
        }
        let Some(container) = container_ref.get_untracked() else {
            return;
        };
        let next = place_of(&container, &node);
        place.set(next);
    });
    let focus_mark = move |id: &'static str| {
        let Some(container) = container_ref.get_untracked() else {
            return;
        };
        let position = suggestions.with_value(|all| position_of(all, id));
        let selector = mark_selector_of(position);
        focus_in(&container, &selector);
    };
    let focus_undo = move || {
        let Some(root) = root_ref.get_untracked() else {
            return;
        };
        focus_in(&root, UNDO_SELECTOR);
    };
    let decide = move |id: &'static str, decision: Decision| {
        decisions.update(|current| {
            current.insert(id, decision);
        });
        history.update(|entries| entries.push(vec![id]));
        let position = suggestions.with_value(|all| position_of(all, id));
        let word = decision_word_of(decision);
        notice.set(format!("Suggestion {position} {word}"));
        let decided = decisions.get_untracked();
        let next = suggestions.with_value(|all| pending_after(all, id, &decided));
        if let Some(next) = next {
            focus_mark(next.id);
            return;
        }
        active_id.set(None);
        is_card_open.set(false);
        focus_undo();
    };
    let decide_all = move |decision: Decision| {
        let waiting = pending.get_untracked();
        let ids: Vec<&'static str> = waiting.iter().map(|entry| entry.id).collect();
        if ids.is_empty() {
            return;
        }
        decisions.update(|current| {
            for id in &ids {
                current.insert(id, decision);
            }
        });
        let decided = count_of(ids.len(), "suggestion", None);
        history.update(|entries| entries.push(ids));
        active_id.set(None);
        is_card_open.set(false);
        let word = decision_word_of(decision);
        notice.set(format!("{decided} {word}"));
    };
    let undo = move |_: ev::MouseEvent| {
        let last = history.with_untracked(|entries| entries.last().cloned());
        let Some(last) = last else {
            return;
        };
        history.update(|entries| {
            entries.pop();
        });
        decisions.update(|current| {
            for id in &last {
                current.remove(id);
            }
        });
        notice.set("Last decision undone".to_string());
        let Some(first_id) = last.first().copied() else {
            return;
        };
        request_animation_frame(move || focus_mark(first_id));
    };
    let move_by = move |step: isize| {
        let waiting = pending.get_untracked();
        if waiting.is_empty() {
            return;
        }
        let current_id = active_id.get_untracked();
        let current_index = waiting
            .iter()
            .position(|entry| Some(entry.id) == current_id);
        let index = moved_index_of(current_index, step, waiting.len());
        focus_mark(waiting[index].id);
    };
    let close_card = move || {
        is_card_open.set(false);
        let Some(id) = active_id.get_untracked() else {
            return;
        };
        is_returning_focus.set_value(true);
        focus_mark(id);
    };
    let handle_keys = move |event: ev::KeyboardEvent| {
        if !is_shortcut_key(&event) {
            return;
        }
        let key = event.key().to_lowercase();
        let is_arrow = key.starts_with("arrow");
        let is_on_mark = is_mark_target(event.target());
        let blocks_arrow = is_arrow && !is_on_mark;
        if blocks_arrow {
            return;
        }
        if key == "escape" {
            close_card();
            return;
        }
        if NEXT_KEYS.contains(&key.as_str()) {
            event.prevent_default();
            move_by(1);
            return;
        }
        if PREVIOUS_KEYS.contains(&key.as_str()) {
            event.prevent_default();
            move_by(-1);
            return;
        }
        let Some(current) = active.get_untracked() else {
            return;
        };
        if key == "y" {
            event.prevent_default();
            decide(current.id, Decision::Accepted);
            return;
        }
        if key == "n" {
            event.prevent_default();
            decide(current.id, Decision::Rejected);
        }
    };
    let track_focus_leaving = move |event: ev::FocusEvent| {
        let next = node_of(event.related_target());
        let current = node_of(event.current_target());
        let stays_inside = match (current, next) {
            (Some(current), Some(next)) => current.contains(Some(&next)),
            _ => false,
        };
        if !stays_inside {
            is_card_open.set(false);
        }
    };
    let decide_shown = move |decision: Decision| {
        let Some(shown) = shown_card.get_untracked() else {
            return;
        };
        decide(shown.id, decision);
    };
    let card_id_value = StoredValue::new(card_id);
    let piece_views = move || {
        let views = pieces.iter().map(move |piece| match *piece {
            ProsePiece::Text(text) => view! { <span>{text}</span> }.into_any(),
            ProsePiece::Suggestion(suggestion) => {
                let id = suggestion.id;
                let decision = Signal::derive(move || decisions.with(|all| all.get(id).copied()));
                let position = suggestions.with_value(|all| position_of(all, id));
                let is_active = Signal::derive(move || active_id.get() == Some(id));
                let is_tab_stop = Signal::derive(move || tab_stop_id.get() == Some(id));
                view! {
                    <SuggestionMark
                        suggestion=suggestion
                        decision=decision
                        position=position
                        total=total
                        is_active=is_active
                        is_tab_stop=is_tab_stop
                        card_id=card_id_value.get_value()
                        is_card_open=is_card_open
                        on_activate=activate
                    />
                }
                .into_any()
            }
        });
        views.collect_view()
    };
    let card_label = move || {
        let shown = shown_card.get();
        let id = shown.map(|entry| entry.id).unwrap_or_default();
        let position = suggestions.with_value(|all| position_of(all, id));
        format!("Suggestion {position} of {total}")
    };
    let card_position = move || {
        let shown = shown_card.get();
        let id = shown.map(|entry| entry.id).unwrap_or_default();
        suggestions.with_value(|all| position_of(all, id))
    };
    let card_reason = move || shown_card.get().map(|entry| entry.reason);
    let card_style = move || card_style_of(card.style(), glide.get());
    view! {
        <div
            node_ref=root_ref
            on:keydown=handle_keys
            on:focusout=track_focus_leaving
            class="flex flex-col gap-3"
        >
            <div node_ref=container_ref class="relative">
                <p class="text-[15px] leading-8">{piece_views}</p>
                <Show when=move || card.is_mounted()>
                    <div
                        id=card_id_value.get_value()
                        role="group"
                        aria-label=card_label
                        class="surface-raised absolute z-20 flex flex-col gap-2 rounded-xl p-2.5"
                        style=card_style
                        node_ref=card.node()
                    >
                        <p class="flex items-baseline justify-between gap-2 text-xs">
                            <span class="text-foreground font-medium">{card_reason}</span>
                            <span class="text-muted-foreground shrink-0 tabular-nums">
                                {card_position} " of " {total}
                            </span>
                        </p>
                        <span class="flex items-center gap-1.5">
                            <Button
                                r#type="button"
                                size=ButtonSize::Sm
                                on_click=move |_: ev::MouseEvent| decide_shown(Decision::Accepted)
                            >
                                <CheckIcon />
                                "Accept"
                                <Kbd class="ms-0.5">"Y"</Kbd>
                            </Button>
                            <Button
                                r#type="button"
                                size=ButtonSize::Sm
                                variant=ButtonVariant::Outline
                                on_click=move |_: ev::MouseEvent| decide_shown(Decision::Rejected)
                            >
                                <XIcon />
                                "Reject"
                                <Kbd class="ms-0.5">"N"</Kbd>
                            </Button>
                        </span>
                    </div>
                </Show>
            </div>
            <div class="flex flex-wrap items-center gap-x-3 gap-y-2">
                <span class="text-muted-foreground min-w-0 flex-1 text-xs">
                    <WordRoll words=left_words />
                </span>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    disabled=has_no_history
                    focusable_when_disabled=true
                    on_click=undo
                >
                    <RotateCcwIcon />
                    "Undo"
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    disabled=has_no_pending
                    on_click=move |_: ev::MouseEvent| decide_all(Decision::Rejected)
                >
                    "Reject all"
                </Button>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    disabled=has_no_pending
                    on_click=move |_: ev::MouseEvent| decide_all(Decision::Accepted)
                >
                    "Accept all"
                </Button>
            </div>
            <p class="text-muted-foreground hidden items-center gap-1 text-xs @md:flex">
                <Kbd>"J"</Kbd>
                <Kbd>"K"</Kbd>
                " move, "
                <Kbd>"Y"</Kbd>
                " accepts, "
                <Kbd>"N"</Kbd>
                " rejects"
            </p>
            <LiveRegion message=notice />
        </div>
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
pub fn Review11() -> impl IntoView {
    let color = series_color_of(SeriesSlot::Three);
    view! {
        <div class="bg-card hairline-ring ring-border @container w-full max-w-[38rem] rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <p class="text-muted-foreground mb-3 flex items-center gap-2 text-xs">
                <MeshTile seed="Writer" color=color />
                <span>
                    <span class="text-foreground font-medium">"Writer"</span>
                    " suggests five edits to the customer notice"
                </span>
            </p>
            <ProseDiff pieces=PIECES />
        </div>
    }
}
