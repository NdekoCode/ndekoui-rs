pub mod board_dnd;
pub mod board_grid;
pub mod data;
pub mod session;
pub mod task_card;

use gpui::Empty;
use ndekoui_gpui::dnd::{
    Activation, Announcements, CollisionArgs, DEFAULT_DROP_ANIMATION, DndContext, DragEvent,
    DragOverlay, DropAnimation, Sensors,
};
use ndekoui_gpui::motion::{use_layout_slide, use_travel_group};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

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

fn drop_animation_of(should_reduce_motion: bool) -> Option<DropAnimation> {
    if should_reduce_motion {
        return None;
    }
    Some(DEFAULT_DROP_ANIMATION)
}

fn body_gap_of(view: View) -> Look {
    if view == View::Board {
        return Look::new().gap_0();
    }
    Look::new().gap_3()
}

fn place_line_of(target: &DropTarget) -> String {
    let column = column_of(target.column).name;
    let Some(lane) = target.lane else {
        return column.to_string();
    };
    let lane_name = lane_name_of(lane);
    format!("{column}, lane of {lane_name}")
}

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

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

fn overlay_card_of(cards: &[Card], id: &str) -> AnyElement {
    let Some(card) = card_of(cards, id) else {
        return Empty.into_any_element();
    };
    OverlayCard::new(card).into_any_element()
}

pub struct Boards03 {
    key: Key,
}

component!(Boards03);
ndekoui_gpui::default_new!(Boards03);

#[allow(dead_code)]
impl Boards03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Boards03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let travel = spring_of(reduce);
        let group = use_travel_group(window, cx);
        let slide = use_layout_slide(window, cx);
        let dnd_id = use_id(window, cx);
        let placement = placement_of(&state);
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
        let body_look = cn([Look::new().flex().min_w(rems(44.0)).flex_col(), body_gap]);
        let collision = use_callback(window, cx, |args: CollisionArgs| board_collision(&args));
        let say_started = use_callback(window, cx, {
            let session = session.clone();
            move |event: DragEvent| {
                let current = session.state();
                started_line_of(&current.cards, &event)
            }
        });
        let say_over = use_callback(window, cx, {
            let session = session.clone();
            move |event: DragEvent| {
                let current = session.state();
                over_line_of(&current.cards, &event)
            }
        });
        let say_ended = use_callback(window, cx, {
            let session = session.clone();
            move |event: DragEvent| {
                let current = session.state();
                ended_line_of(&current.cards, &event)
            }
        });
        let say_cancelled = use_callback(window, cx, {
            let session = session.clone();
            move |event: DragEvent| {
                let current = session.state();
                cancelled_line_of(&current.cards, &event)
            }
        });
        let announcements = Announcements {
            on_drag_start: say_started,
            on_drag_over: say_over,
            on_drag_end: say_ended,
            on_drag_cancel: say_cancelled,
        };
        let end_drag = {
            let session = session.clone();
            move |event: DragEvent| {
                let Some(action) = move_of(event) else {
                    return;
                };
                session.act(action);
            }
        };
        let change_view = {
            let session = session.clone();
            move |value: String| {
                let picked = view_of(&value);
                session.act(BoardAction::ViewChanged(picked));
            }
        };
        let open_composer = {
            let session = session.clone();
            move |column: ColumnId| {
                session.act(BoardAction::ComposerOpened(column));
                let selector = composer_selector_of(column);
                focus_later(&selector);
            }
        };
        let close_composer = {
            let session = session.clone();
            move |()| {
                let column = session.state().composer_column;
                session.act(BoardAction::ComposerClosed);
                if let Some(column) = column {
                    let selector = add_selector_of(column);
                    focus_later(&selector);
                }
            }
        };
        let type_composer = {
            let session = session.clone();
            move |value: String| session.act(BoardAction::ComposerTyped(value))
        };
        let add_card = {
            let session = session.clone();
            move |()| session.act(BoardAction::CardAdded)
        };
        let overlay_cards = state.cards.clone();
        let overlay = move |id: String| overlay_card_of(&overlay_cards, &id);

        ClockGate::new().is_active(session.is_in_view()).child(
            div()
                .look(
                    Look::new()
                        .bg(theme().background)
                        .text_color(theme().foreground)
                        .container()
                        .min_h(vh(100.0))
                        .w_full(),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .mx_auto()
                                .flex()
                                .max_w(rems(72.0))
                                .flex_col()
                                .gap_4()
                                .p_4()
                                .at_container(px(768.0), |look| look.gap_5().p_6()),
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
                                                .flex()
                                                .min_w_0()
                                                .flex_1()
                                                .flex_basis(rems(14.0))
                                                .flex_col()
                                                .gap_0p5(),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_lg()
                                                        .line_height(rems(1.75))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .balance(),
                                                )
                                                .child(BOARD_NAME),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular(),
                                                )
                                                .child(meta),
                                        ),
                                )
                                .child(
                                    ReplayButton::new()
                                        .is_shown(can_replay)
                                        .on_replay({
                                            let session = session.clone();
                                            move |_| session.restart()
                                        })
                                        .label("Replay"),
                                )
                                .child(
                                    Segments::new()
                                        .value(state.view.value())
                                        .segments(view_segments())
                                        .label("Arrange the cards")
                                        .on_value_change(change_view),
                                ),
                        )
                        .child(
                            DndContext::new()
                                .id(dnd_id)
                                .sensors(SENSORS)
                                .collision(move |event| collision.call(event))
                                .announcements(announcements)
                                .instructions(INSTRUCTIONS)
                                .on_drag_end(end_drag)
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .relative()
                                                .mx_neg_4()
                                                .overflow_x_scroll()
                                                .px_4()
                                                .pb_2()
                                                .at_container(px(768.0), |look| look.mx_0().px_0()),
                                        )
                                        .child(
                                            div()
                                                .look(body_look)
                                                .child(ColumnHeaders::new(
                                                    state.cards.clone(),
                                                    state.view,
                                                ))
                                                .when(is_board, |parent| {
                                                    parent.child(
                                                        BoardColumns::new(
                                                            state.cards.clone(),
                                                            motion,
                                                        )
                                                        .when_some(
                                                            state.composer_column,
                                                            |parent, composer_column| {
                                                                parent.composer_column(
                                                                    composer_column,
                                                                )
                                                            },
                                                        )
                                                        .composer_text(state.composer_text.clone())
                                                        .when_some(
                                                            state.fresh_id.clone(),
                                                            |parent, fresh_id| {
                                                                parent.fresh_id(fresh_id)
                                                            },
                                                        )
                                                        .on_open_composer(open_composer)
                                                        .on_close_composer(close_composer)
                                                        .on_type_composer(type_composer)
                                                        .on_add_card(add_card),
                                                    )
                                                })
                                                .when(is_lanes, |parent| {
                                                    parent.child(
                                                        Swimlanes::new(state.cards.clone(), motion)
                                                            .when_some(
                                                                state.fresh_id.clone(),
                                                                |parent, fresh_id| {
                                                                    parent.fresh_id(fresh_id)
                                                                },
                                                            ),
                                                    )
                                                }),
                                        ),
                                )
                                .child(
                                    DragOverlay::new()
                                        .drop_animation(drop_animation_of(reduce))
                                        .render(overlay),
                                ),
                        ),
                )
                .child(LiveRegion::new().message(message))
                .child(session.probe()),
        )
    }
}
