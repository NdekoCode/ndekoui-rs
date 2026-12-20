pub mod board_dnd;
pub mod board_grid;
pub mod data;
pub mod session;
pub mod task_card;

use dioxus::prelude::*;
use ndekoui_dioxus::dnd::{
    Activation, Announcements, CollisionArgs, DEFAULT_DROP_ANIMATION, DndContext, DragEvent,
    DragOverlay, DropAnimation, Sensors,
};
use ndekoui_dioxus::motion::{use_layout_slide, use_travel_group};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_session::use_session;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};

use self::board_dnd::{DropTarget, board_collision, board_keyboard_coordinates, target_of};
use self::board_grid::{BoardColumns, ColumnHeaders, Swimlanes, cards_word_of};
use self::data::{BOARD_NAME, COLUMNS, Card, Column, ColumnId};
use self::session::{
    BoardAction, Move, View, cards_in, column_of, lane_name_of, placement_of, session, view_of,
};
use self::task_card::{CardMotion, OverlayCard};

/// Focuses what the selector finds in the block whose autoplay mark it
/// receives, once the page has drawn the change.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${mark}"] ${selector}`)?.focus();
});
"#;

const SENSORS: Sensors = Sensors {
    mouse: Activation::Distance(4.0),
    touch: Activation::Delay {
        delay_ms: 180,
        tolerance: 6.0,
    },
    keyboard: Some(board_keyboard_coordinates),
};

const INSTRUCTIONS: &str = "To pick up a card, press Space or Enter. The arrow keys move it to another column, or to another lane when the cards are grouped by person. Space or Enter drops it, Escape puts it back.";

fn view_segments() -> Vec<Segment> {
    vec![
        Segment::new(View::Board.value(), "Board"),
        Segment::new(View::Lanes.value(), "By person"),
    ]
}

fn limit_part_of(column: &Column) -> String {
    let limit = column.limit.unwrap_or_default();
    format!("{} {limit}", column.name)
}

fn limits_line_of() -> String {
    let limited = COLUMNS.iter().filter(|column| column.limit.is_some());
    let parts: Vec<String> = limited.map(limit_part_of).collect();
    let list = parts.join(", ");
    format!("Limits: {list}")
}

fn meta_of(count: usize) -> String {
    let cards = cards_word_of(count);
    let limits = limits_line_of();
    format!("{cards} · {limits}")
}

/// The drop glides the card to its new place; reduced motion puts it there
/// at once.
fn drop_animation_of(should_reduce_motion: bool) -> Option<DropAnimation> {
    if should_reduce_motion {
        return None;
    }
    Some(DEFAULT_DROP_ANIMATION)
}

/// On the board the headers cap their columns; above the lanes they stand
/// apart.
fn body_gap_of(view: View) -> &'static str {
    if view == View::Board {
        return "gap-0";
    }
    "gap-3"
}

fn place_line_of(target: &DropTarget) -> String {
    let column = column_of(target.column).name;
    let Some(lane) = target.lane else {
        return column.to_string();
    };
    let lane_name = lane_name_of(lane);
    format!("{column}, lane of {lane_name}")
}

/// Would one more card take the column past its limit? Said while the card
/// hovers there.
fn limit_hint_of(cards: &[Card], card_id: &str, column: ColumnId) -> String {
    let target = column_of(column);
    let Some(limit) = target.limit else {
        return String::new();
    };
    let in_column = cards_in(cards, column);
    let others = in_column.iter().filter(|card| card.id != card_id);
    let count_after = others.count() + 1;
    if count_after <= limit {
        return String::new();
    }
    format!(", past its limit of {limit}")
}

fn card_of(cards: &[Card], id: &str) -> Option<Card> {
    let found = cards.iter().find(|candidate| candidate.id == id);
    found.cloned()
}

fn title_of(cards: &[Card], id: &str) -> String {
    let Some(card) = card_of(cards, id) else {
        return "The card".to_string();
    };
    card.title
}

fn current_place_of(cards: &[Card], id: &str) -> &'static str {
    let Some(card) = card_of(cards, id) else {
        return "its column";
    };
    column_of(card.column).name
}

fn over_id_of(event: &DragEvent) -> Option<&str> {
    let over = event.over.as_ref()?;
    Some(over.id.as_str())
}

fn started_line_of(cards: &[Card], event: &DragEvent) -> String {
    let title = title_of(cards, &event.active);
    let place = current_place_of(cards, &event.active);
    format!("Picked up {title}, in {place}")
}

fn over_line_of(cards: &[Card], event: &DragEvent) -> String {
    let title = title_of(cards, &event.active);
    let over_id = over_id_of(event);
    let Some(target) = target_of(over_id) else {
        return format!("{title} is not over a column");
    };
    let hint = limit_hint_of(cards, &event.active, target.column);
    let place = place_line_of(&target);
    format!("{title} is over {place}{hint}")
}

fn ended_line_of(cards: &[Card], event: &DragEvent) -> String {
    let title = title_of(cards, &event.active);
    let over_id = over_id_of(event);
    let Some(target) = target_of(over_id) else {
        let place = current_place_of(cards, &event.active);
        return format!("{title} went back to {place}");
    };
    let place = place_line_of(&target);
    format!("{title} dropped in {place}")
}

fn cancelled_line_of(cards: &[Card], event: &DragEvent) -> String {
    let title = title_of(cards, &event.active);
    let place = current_place_of(cards, &event.active);
    format!("Moving {title} was cancelled. It is back in {place}")
}

/// The move a drop makes, when the card was let go over a column or a
/// cell.
fn move_of(event: DragEvent) -> Option<BoardAction> {
    let over_id = over_id_of(&event);
    let target = target_of(over_id)?;
    let change = Move {
        id: event.active,
        column: target.column,
        lane: target.lane,
        index: None,
        is_drop: true,
    };
    Some(BoardAction::Moved(change))
}

fn composer_selector_of(column: ColumnId) -> String {
    let value = column.value();
    format!("[data-composer=\"{value}\"]")
}

fn add_selector_of(column: ColumnId) -> String {
    let value = column.value();
    format!("[data-add=\"{value}\"]")
}

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

/// The lifted card the overlay draws for the dragged id.
fn overlay_card_of(cards: &[Card], id: &str) -> Element {
    let Some(card) = card_of(cards, id) else {
        return rsx! {};
    };
    rsx! {
        OverlayCard { card }
    }
}

/// A product board whose columns keep a limit: past it, the header tints
/// and its count rolls to Over by. Cards drag between columns, or between
/// people when grouped by person, with a pointer, a finger or the keyboard,
/// and glide to their new places.
#[component]
pub fn Boards03() -> Element {
    let session = use_session(session());
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let travel = spring_of(reduce);
    let group = use_travel_group();
    let slide = use_layout_slide();
    let dnd_id = use_id();
    let placement = placement_of(&state);
    // While the board renders a move, the cards that stay are measured
    // where they stand, then slide to their new places.
    slide.follow(&placement, &travel, reduce);
    let motion = CardMotion {
        group,
        slide,
        travel,
    };
    let meta = meta_of(state.cards.len());
    let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
    let has_finished = session.is_finished();
    let can_replay = has_finished && !is_autoplaying;
    let is_board = state.view == View::Board;
    let is_lanes = state.view == View::Lanes;
    let body_gap = body_gap_of(state.view);
    let body_class = cn(&["flex min-w-[44rem] flex-col", body_gap]);
    let collision = use_callback(|args: CollisionArgs| board_collision(&args));
    let say_started = use_callback(move |event: DragEvent| {
        let current = session.state();
        started_line_of(&current.cards, &event)
    });
    let say_over = use_callback(move |event: DragEvent| {
        let current = session.state();
        over_line_of(&current.cards, &event)
    });
    let say_ended = use_callback(move |event: DragEvent| {
        let current = session.state();
        ended_line_of(&current.cards, &event)
    });
    let say_cancelled = use_callback(move |event: DragEvent| {
        let current = session.state();
        cancelled_line_of(&current.cards, &event)
    });
    let announcements = Announcements {
        on_drag_start: say_started,
        on_drag_over: say_over,
        on_drag_end: say_ended,
        on_drag_cancel: say_cancelled,
    };
    let end_drag = move |event: DragEvent| {
        let Some(action) = move_of(event) else {
            return;
        };
        session.act(action);
    };
    let change_view = move |value: String| {
        let picked = view_of(&value);
        session.act(BoardAction::ViewChanged(picked));
    };
    let open_composer = move |column: ColumnId| {
        session.act(BoardAction::ComposerOpened(column));
        let selector = composer_selector_of(column);
        focus_later(session.mark(), &selector);
    };
    let close_composer = move |()| {
        let column = session.state().composer_column;
        session.act(BoardAction::ComposerClosed);
        if let Some(column) = column {
            let selector = add_selector_of(column);
            focus_later(session.mark(), &selector);
        }
    };
    let type_composer = move |value: String| session.act(BoardAction::ComposerTyped(value));
    let add_card = move |()| session.act(BoardAction::CardAdded);
    let overlay_cards = state.cards.clone();
    let overlay = move |id: String| overlay_card_of(&overlay_cards, &id);

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full",
                div { class: "mx-auto flex max-w-6xl flex-col gap-4 p-4 @3xl:gap-5 @3xl:p-6",
                    header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                        div { class: "flex min-w-0 flex-1 basis-56 flex-col gap-0.5",
                            h1 { class: "text-lg font-semibold text-balance", {BOARD_NAME} }
                            p { class: "text-muted-foreground text-xs tabular-nums",
                                "{meta}"
                            }
                        }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| session.restart(),
                            label: "Replay",
                        }
                        Segments {
                            value: state.view.value(),
                            segments: view_segments(),
                            label: "Arrange the cards",
                            on_value_change: change_view,
                        }
                    }

                    DndContext {
                        id: dnd_id,
                        sensors: SENSORS,
                        collision,
                        announcements,
                        instructions: INSTRUCTIONS,
                        on_drag_end: end_drag,
                        div { class: "relative -mx-4 overflow-x-auto overscroll-x-contain px-4 pb-2 @3xl:mx-0 @3xl:px-0",
                            div { class: body_class,
                                ColumnHeaders {
                                    cards: state.cards.clone(),
                                    view: state.view,
                                }
                                if is_board {
                                    BoardColumns {
                                        cards: state.cards.clone(),
                                        composer_column: state.composer_column,
                                        composer_text: state.composer_text.clone(),
                                        fresh_id: state.fresh_id.clone(),
                                        motion,
                                        on_open_composer: open_composer,
                                        on_close_composer: close_composer,
                                        on_type_composer: type_composer,
                                        on_add_card: add_card,
                                    }
                                }
                                if is_lanes {
                                    Swimlanes {
                                        cards: state.cards.clone(),
                                        fresh_id: state.fresh_id.clone(),
                                        motion,
                                    }
                                }
                            }
                        }
                        DragOverlay {
                            drop_animation: drop_animation_of(reduce),
                            render: overlay,
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
