use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy};

use super::data::{
    COLUMNS, Card, Column, ColumnId, LaneId, PEOPLE, Person, PersonId, first_cards, new_card,
};

/// How the cards are arranged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Board,
    Lanes,
}

impl View {
    /// The view's value, as its segment writes it.
    pub fn value(self) -> &'static str {
        match self {
            Self::Board => "board",
            Self::Lanes => "lanes",
        }
    }
}

/// The view a segment's value names.
pub fn view_of(value: &str) -> View {
    if value == View::Lanes.value() {
        return View::Lanes;
    }
    View::Board
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoardState {
    /// In the order they show in their column: a card that moves goes to the
    /// end, or to the place it is given.
    pub cards: Vec<Card>,
    pub view: View,
    pub composer_column: Option<ColumnId>,
    pub composer_text: String,
    /// The card just added: it fades in once, in the view it was added in.
    pub fresh_id: Option<String>,
    next_number: u32,
    pub spoken: String,
}

/// A card that goes to another column, or to another lane.
#[derive(Clone, Debug, PartialEq)]
pub struct Move {
    pub id: String,
    pub column: ColumnId,
    /// The lane it was dropped in; left out, the card keeps its person.
    pub lane: Option<LaneId>,
    /// Its place among the cards of the column; left out, it goes last.
    pub index: Option<usize>,
    pub is_drop: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BoardAction {
    Moved(Move),
    ViewChanged(View),
    ComposerOpened(ColumnId),
    ComposerClosed,
    ComposerTyped(String),
    CardAdded,
}

type Step = SessionStep<BoardState, BoardAction>;

const LOOP_AFTER_MS: f64 = 2200.0;

const UNASSIGNED: &str = "Unassigned";

fn highest_number_of(cards: &[Card]) -> u32 {
    let mut highest = 0;
    for card in cards {
        let characters = card.number.chars();
        let digits = characters.filter(char::is_ascii_digit);
        let digits: String = digits.collect();
        let value = digits.parse::<u32>().unwrap_or_default();
        highest = highest.max(value);
    }
    highest
}

fn initial() -> BoardState {
    let cards = first_cards();
    let highest = highest_number_of(&cards);
    BoardState {
        cards,
        view: View::Board,
        composer_column: None,
        composer_text: String::new(),
        fresh_id: None,
        next_number: highest + 1,
        spoken: String::new(),
    }
}

pub fn column_of(id: ColumnId) -> &'static Column {
    let found = COLUMNS.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&COLUMNS[0])
}

pub fn person_of(id: Option<PersonId>) -> Option<&'static Person> {
    let id = id?;
    PEOPLE.iter().find(|person| person.id == id)
}

/// The name of a lane: its person's, or Unassigned for the cards nobody
/// holds.
pub fn lane_name_of(lane: LaneId) -> &'static str {
    let Some(person) = person_of(lane) else {
        return UNASSIGNED;
    };
    person.name
}

pub fn cards_in(cards: &[Card], column: ColumnId) -> Vec<Card> {
    let in_column = cards.iter().filter(|card| card.column == column);
    in_column.cloned().collect()
}

pub fn count_in(cards: &[Card], column: ColumnId) -> usize {
    let in_column = cards.iter().filter(|card| card.column == column);
    in_column.count()
}

fn is_in_cell(card: &Card, column: ColumnId, lane: LaneId) -> bool {
    let is_in_column = card.column == column;
    let is_in_lane = card.assignee == lane;
    is_in_column && is_in_lane
}

pub fn cards_in_cell(cards: &[Card], column: ColumnId, lane: LaneId) -> Vec<Card> {
    let in_cell = cards.iter().filter(|card| is_in_cell(card, column, lane));
    in_cell.cloned().collect()
}

/// One lane per person, and one for the cards nobody holds, only while
/// there are some.
pub fn lanes_of(cards: &[Card]) -> Vec<LaneId> {
    let people = PEOPLE.iter().map(|person| Some(person.id));
    let mut lanes: Vec<LaneId> = people.collect();
    let has_unassigned = cards.iter().any(|card| card.assignee.is_none());
    if has_unassigned {
        lanes.push(None);
    }
    lanes
}

pub fn over_by_of(column: &Column, count: usize) -> usize {
    let Some(limit) = column.limit else {
        return 0;
    };
    count.saturating_sub(limit)
}

/// Where every card sits and how the board is arranged: cards measure
/// themselves again only when it changes.
pub fn placement_of(state: &BoardState) -> String {
    let places = state.cards.iter().map(place_of);
    let mut places: Vec<String> = places.collect();
    let view = state.view.value();
    places.push(view.to_string());
    places.join(" ")
}

fn place_of(card: &Card) -> String {
    let column = card.column.value();
    format!("{}:{column}:{:?}:{}", card.id, card.assignee, card.drops)
}

fn over_by_in(cards: &[Card], id: ColumnId) -> usize {
    let column = column_of(id);
    let count = count_in(cards, id);
    over_by_of(column, count)
}

/// What a move changes about the limits, said once: over a limit, or back
/// within it.
fn limit_note_of(before: &[Card], after: &[Card], from: Option<ColumnId>, to: ColumnId) -> String {
    let to_before = over_by_in(before, to);
    let to_after = over_by_in(after, to);
    if to_after > to_before {
        let to_name = column_of(to).name;
        return format!("{to_name} is over its limit by {to_after}");
    }
    let Some(from) = from else {
        return String::new();
    };
    let from_before = over_by_in(before, from);
    let from_after = over_by_in(after, from);
    let was_over = from_before > 0;
    let is_within = from_after == 0;
    if was_over && is_within {
        let from_name = column_of(from).name;
        return format!("{from_name} is back within its limit");
    }
    String::new()
}

/// Where the card goes among the others: before the card that holds its
/// place in the column, or `None` for after the last one.
fn place_among(others: &[Card], column: ColumnId, index: Option<usize>) -> Option<usize> {
    let index = index?;
    let in_column = cards_in(others, column);
    let holder = in_column.get(index)?;
    others
        .iter()
        .position(|candidate| candidate.id == holder.id)
}

/// Puts the card before the card that holds its place in the column, or
/// after the last one.
fn placed_among(mut others: Vec<Card>, card: Card, index: Option<usize>) -> Vec<Card> {
    let at = place_among(&others, card.column, index);
    let Some(at) = at else {
        others.push(card);
        return others;
    };
    others.insert(at, card);
    others
}

fn moved(state: &BoardState, action: &Move) -> BoardState {
    let found = state
        .cards
        .iter()
        .find(|candidate| candidate.id == action.id);
    let Some(card) = found else {
        return state.clone();
    };
    let assignee = action.lane.unwrap_or(card.assignee);
    let is_same_column = card.column == action.column;
    let is_same_person = card.assignee == assignee;
    if is_same_column && is_same_person {
        return state.clone();
    }
    let mut drops = card.drops;
    if action.is_drop {
        drops += 1;
    }
    let next = Card {
        column: action.column,
        assignee,
        drops,
        ..card.clone()
    };
    let others = state
        .cards
        .iter()
        .filter(|candidate| candidate.id != card.id);
    let others: Vec<Card> = others.cloned().collect();
    let cards = placed_among(others, next, action.index);
    let spoken = limit_note_of(&state.cards, &cards, Some(card.column), action.column);
    BoardState {
        cards,
        fresh_id: None,
        spoken,
        ..state.clone()
    }
}

fn view_line_of(view: View) -> &'static str {
    if view == View::Lanes {
        return "Cards grouped by person";
    }
    "All cards on one board"
}

fn view_changed(state: &BoardState, view: View) -> BoardState {
    let line = view_line_of(view);
    BoardState {
        view,
        composer_column: None,
        fresh_id: None,
        spoken: line.to_string(),
        ..state.clone()
    }
}

fn with_note_of(line: String, note: &str) -> String {
    if note.is_empty() {
        return line;
    }
    format!("{line}. {note}")
}

fn card_added(state: &BoardState) -> BoardState {
    let Some(column) = state.composer_column else {
        return state.clone();
    };
    let title = state.composer_text.trim();
    if title.is_empty() {
        return state.clone();
    }
    let number = state.next_number;
    let card = new_card(number, title, column, None);
    let fresh_id = card.id.clone();
    let mut cards = state.cards.clone();
    cards.push(card);
    let note = limit_note_of(&state.cards, &cards, None, column);
    let column_name = column_of(column).name;
    let added = format!("{title} added to {column_name}");
    let spoken = with_note_of(added, &note);
    BoardState {
        cards,
        composer_text: String::new(),
        fresh_id: Some(fresh_id),
        next_number: number + 1,
        spoken,
        ..state.clone()
    }
}

fn reducer(state: &BoardState, action: &BoardAction) -> BoardState {
    match action {
        BoardAction::Moved(change) => moved(state, change),
        BoardAction::ViewChanged(view) => view_changed(state, *view),
        BoardAction::ComposerOpened(column) => BoardState {
            composer_column: Some(*column),
            composer_text: String::new(),
            ..state.clone()
        },
        BoardAction::ComposerClosed => BoardState {
            composer_column: None,
            composer_text: String::new(),
            ..state.clone()
        },
        BoardAction::ComposerTyped(value) => BoardState {
            composer_text: value.clone(),
            ..state.clone()
        },
        BoardAction::CardAdded => card_added(state),
    }
}

fn over_the_limit() -> BoardAction {
    let change = Move {
        id: "tw-131".to_string(),
        column: ColumnId::Doing,
        lane: None,
        index: None,
        is_drop: false,
    };
    BoardAction::Moved(change)
}

/// A card goes into In progress, one more than its limit, and the header
/// answers; it comes back to the top of Todo, then the cards gather by
/// person and spread back onto one board.
fn script() -> Vec<Step> {
    let back_to_top = Move {
        id: "tw-131".to_string(),
        column: ColumnId::Todo,
        lane: None,
        index: Some(0),
        is_drop: false,
    };
    vec![
        SessionStep::new(1500.0, over_the_limit()).by(StepBy::Demo),
        SessionStep::new(2600.0, BoardAction::Moved(back_to_top)).by(StepBy::Demo),
        SessionStep::new(1500.0, BoardAction::ViewChanged(View::Lanes)).by(StepBy::Demo),
        SessionStep::new(3200.0, BoardAction::ViewChanged(View::Board)).by(StepBy::Demo),
    ]
}

/// Under reduced motion In progress rests over its limit, its header
/// saying so.
fn resting() -> BoardState {
    let first = initial();
    let over = reducer(&first, &over_the_limit());
    BoardState {
        spoken: String::new(),
        ..over
    }
}

/// The board's session.
pub fn session() -> SessionConfig<BoardState, BoardAction> {
    SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS)
}
