use crate::components::hooks::use_session::{SessionStep, StepBy};
use crate::components::lib::demonstration::{key_delay_of, prefixes_of};

use super::ask::{MeetingRequest, NO_ATTENDEE_LINE, guest_names_of, request_of_question};
use super::data::{DayId, EVENTS, EXAMPLES, PEOPLE, PersonId, day_of, time_range_of};
use super::find::{Busy, Slot, Suggestion, suggestions_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchStatus {
    Shading,
    Offering,
    Booked,
}

/// One question and what came of it: first the busy time is shaded, then
/// the times are offered, then one is booked.
#[derive(Clone, Debug, PartialEq)]
pub struct Search {
    pub request: MeetingRequest,
    pub suggestions: Vec<Suggestion>,
    pub status: SearchStatus,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Booking {
    pub slot: Slot,
    /// The demonstration and a person name their bookings apart, so an
    /// undo that runs out only ever ends its own.
    pub id: String,
    pub attendees: Vec<PersonId>,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CalendarState {
    pub question: String,
    /// Why the last question could not be answered.
    pub ask_hint: Option<&'static str>,
    /// Whose calendars show.
    pub shown: Vec<PersonId>,
    /// The day a narrow page shows.
    pub day: DayId,
    pub search: Option<Search>,
    /// The suggestion under the pointer or the focus.
    pub hot: Option<usize>,
    pub bookings: Vec<Booking>,
    /// The booking that can still be undone.
    pub undo_id: Option<String>,
    pub spoken: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CalendarAction {
    QuestionTyped(String),
    Asked,
    Offered,
    Hovered(Option<usize>),
    Booked { rank: usize, id: String },
    Undone,
    UndoExpired(String),
    SearchCleared,
    CalendarsShown(Vec<PersonId>),
    DayPicked(DayId),
}

type Step = SessionStep<CalendarState, CalendarAction>;

const NO_TIME_LINE: &str =
    "No time fits everyone in that window. Try a shorter meeting or more days.";

fn all_people() -> Vec<PersonId> {
    PEOPLE.iter().map(|person| person.id).collect()
}

pub fn initial() -> CalendarState {
    CalendarState {
        question: String::new(),
        ask_hint: None,
        shown: all_people(),
        day: DayId::Mon,
        search: None,
        hot: None,
        bookings: Vec::new(),
        undo_id: None,
        spoken: String::new(),
    }
}

fn busy_of_event(person: PersonId, slot: Slot, title: &str) -> Busy {
    Busy {
        person,
        slot,
        title: title.to_string(),
    }
}

fn busy_of_booking(booking: &Booking) -> Vec<Busy> {
    let attendees = booking.attendees.iter();
    let busy = attendees.map(|person| busy_of_event(*person, booking.slot, &booking.title));
    busy.collect()
}

/// The time every person is taken: their own meetings, and the ones booked
/// here that they attend.
pub fn taken_of(bookings: &[Booking]) -> Vec<Busy> {
    let events = EVENTS.iter().map(|event| {
        let slot = Slot {
            day: event.day,
            start: event.start,
            end: event.end,
        };
        busy_of_event(event.person, slot, event.title)
    });
    let booked = bookings.iter().flat_map(busy_of_booking);
    events.chain(booked).collect()
}

/// 1 calendar, 3 calendars.
pub fn calendars_word_of(count: usize) -> String {
    if count == 1 {
        return String::from("1 calendar");
    }
    format!("{count} calendars")
}

fn times_word_of(count: usize) -> String {
    if count == 1 {
        return String::from("1 time found");
    }
    format!("{count} times found")
}

pub fn slot_line_of(slot: &Slot) -> String {
    let day = day_of(slot.day);
    let range = time_range_of(slot.start, slot.end);
    format!("{} {range}", day.name)
}

fn status_of(state: &CalendarState) -> Option<SearchStatus> {
    let search = state.search.as_ref()?;
    Some(search.status)
}

fn unanswered(state: &CalendarState, hint: &'static str) -> CalendarState {
    CalendarState {
        ask_hint: Some(hint),
        spoken: hint.to_string(),
        ..state.clone()
    }
}

/// A new question settles the last booking: its undo goes, the meeting
/// stays.
fn asked(state: &CalendarState) -> CalendarState {
    let Some(request) = request_of_question(&state.question) else {
        return unanswered(state, NO_ATTENDEE_LINE);
    };
    let taken = taken_of(&state.bookings);
    let suggestions = suggestions_of(&request, &taken);
    if suggestions.is_empty() {
        return unanswered(state, NO_TIME_LINE);
    }
    let shown: Vec<PersonId> = all_people()
        .into_iter()
        .filter(|person| {
            let is_shown = state.shown.contains(person);
            is_shown || request.attendees.contains(person)
        })
        .collect();
    let calendars = calendars_word_of(request.attendees.len());
    let first_day = request.days.first().copied();
    let day = first_day.unwrap_or(state.day);
    CalendarState {
        ask_hint: None,
        shown,
        day,
        search: Some(Search {
            request,
            suggestions,
            status: SearchStatus::Shading,
        }),
        hot: None,
        undo_id: None,
        spoken: format!("Checking {calendars}"),
        ..state.clone()
    }
}

fn offered(state: &CalendarState) -> CalendarState {
    let Some(search) = &state.search else {
        return state.clone();
    };
    if search.status != SearchStatus::Shading {
        return state.clone();
    }
    let Some(best) = search.suggestions.first() else {
        return state.clone();
    };
    let times = times_word_of(search.suggestions.len());
    let line = slot_line_of(&best.slot);
    let spoken = format!("{times}. Best: {line}. {}", best.reason);
    let day = best.slot.day;
    CalendarState {
        search: Some(Search {
            status: SearchStatus::Offering,
            ..search.clone()
        }),
        day,
        spoken,
        ..state.clone()
    }
}

fn suggestion_of(search: &Search, rank: usize) -> Option<&Suggestion> {
    let mut suggestions = search.suggestions.iter();
    suggestions.find(|candidate| candidate.rank == rank)
}

fn cooled(state: &CalendarState) -> CalendarState {
    CalendarState {
        hot: None,
        ..state.clone()
    }
}

/// A narrow page shows one day: it follows the suggestion a person points
/// at.
fn hovered(state: &CalendarState, rank: Option<usize>) -> CalendarState {
    let Some(search) = &state.search else {
        return cooled(state);
    };
    if search.status != SearchStatus::Offering {
        return cooled(state);
    }
    let Some(rank) = rank else {
        return cooled(state);
    };
    let Some(suggestion) = suggestion_of(search, rank) else {
        return cooled(state);
    };
    CalendarState {
        hot: Some(rank),
        day: suggestion.slot.day,
        ..state.clone()
    }
}

fn booked(state: &CalendarState, rank: usize, id: &str) -> CalendarState {
    let Some(search) = &state.search else {
        return state.clone();
    };
    if search.status != SearchStatus::Offering {
        return state.clone();
    }
    let Some(suggestion) = suggestion_of(search, rank) else {
        return state.clone();
    };
    let guests = guest_names_of(&search.request.attendees);
    let line = slot_line_of(&suggestion.slot);
    let booking = Booking {
        slot: suggestion.slot,
        id: id.to_string(),
        attendees: search.request.attendees.clone(),
        title: format!("Sync with {guests}"),
    };
    let spoken = format!("Booked {line} with {guests}. Undo stays for 5 seconds");
    let mut bookings = state.bookings.clone();
    bookings.push(booking);
    CalendarState {
        question: String::new(),
        ask_hint: None,
        day: suggestion.slot.day,
        search: Some(Search {
            status: SearchStatus::Booked,
            ..search.clone()
        }),
        hot: None,
        bookings,
        undo_id: Some(id.to_string()),
        spoken,
        ..state.clone()
    }
}

/// The meeting leaves and the times it was picked from are offered again.
fn undone(state: &CalendarState) -> CalendarState {
    let Some(undo_id) = &state.undo_id else {
        return state.clone();
    };
    let kept = state
        .bookings
        .iter()
        .filter(|booking| booking.id != *undo_id);
    let bookings: Vec<Booking> = kept.cloned().collect();
    let next = CalendarState {
        bookings,
        undo_id: None,
        spoken: String::from("Booking undone"),
        ..state.clone()
    };
    let Some(search) = &state.search else {
        return next;
    };
    if search.status != SearchStatus::Booked {
        return next;
    }
    CalendarState {
        search: Some(Search {
            status: SearchStatus::Offering,
            ..search.clone()
        }),
        ..next
    }
}

fn undo_expired(state: &CalendarState, id: &str) -> CalendarState {
    let is_own = state.undo_id.as_deref() == Some(id);
    if !is_own {
        return state.clone();
    }
    let next = CalendarState {
        undo_id: None,
        spoken: String::new(),
        ..state.clone()
    };
    if status_of(state) != Some(SearchStatus::Booked) {
        return next;
    }
    CalendarState {
        search: None,
        ..next
    }
}

fn search_cleared(state: &CalendarState) -> CalendarState {
    if status_of(state) == Some(SearchStatus::Booked) {
        return state.clone();
    }
    CalendarState {
        search: None,
        hot: None,
        spoken: String::new(),
        ..state.clone()
    }
}

fn question_typed(state: &CalendarState, text: &str) -> CalendarState {
    CalendarState {
        question: text.to_string(),
        ask_hint: None,
        ..state.clone()
    }
}

pub fn reducer(state: &CalendarState, action: &CalendarAction) -> CalendarState {
    match action {
        CalendarAction::QuestionTyped(text) => question_typed(state, text),
        CalendarAction::Asked => asked(state),
        CalendarAction::Offered => offered(state),
        CalendarAction::Hovered(rank) => hovered(state, *rank),
        CalendarAction::Booked { rank, id } => booked(state, *rank, id),
        CalendarAction::Undone => undone(state),
        CalendarAction::UndoExpired(id) => undo_expired(state, id),
        CalendarAction::SearchCleared => search_cleared(state),
        CalendarAction::CalendarsShown(shown) => CalendarState {
            shown: shown.clone(),
            ..state.clone()
        },
        CalendarAction::DayPicked(day) => CalendarState {
            day: *day,
            ..state.clone()
        },
    }
}

/// How long the busy time stays shaded before the times are offered.
pub const THINK_MS: u64 = 1200;

pub const UNDO_MS: u64 = 5000;

const KEY_MS: u64 = 40;

const DEMO_BOOKING: &str = "demo";

fn typing_step(index: usize, typed: String, start_after: u64) -> Step {
    let after = key_delay_of(index, start_after, KEY_MS) as f64;
    SessionStep::new(after, CalendarAction::QuestionTyped(typed)).by(StepBy::Demo)
}

fn typing_steps(text: &str, start_after: u64) -> Vec<Step> {
    let prefixes = prefixes_of(text);
    let numbered = prefixes.into_iter().enumerate();
    numbered
        .map(|(index, typed)| typing_step(index, typed, start_after))
        .collect()
}

fn demo_step(after: f64, action: CalendarAction) -> Step {
    SessionStep::new(after, action).by(StepBy::Demo)
}

/// The question is typed and sent, the assistant shades the busy time and
/// offers three times.
fn asking() -> Vec<Step> {
    let steps = vec![
        demo_step(500.0, CalendarAction::Asked).press("ask"),
        SessionStep::new(THINK_MS as f64, CalendarAction::Offered),
    ];
    [typing_steps(EXAMPLES[0], 1200), steps].concat()
}

/// The demonstration looks at each time, books the best one and lets the
/// undo run out.
fn booking() -> Vec<Step> {
    let book_best = CalendarAction::Booked {
        rank: 1,
        id: String::from(DEMO_BOOKING),
    };
    let expire = CalendarAction::UndoExpired(String::from(DEMO_BOOKING));
    vec![
        demo_step(1700.0, CalendarAction::Hovered(Some(2))),
        demo_step(1000.0, CalendarAction::Hovered(Some(3))),
        demo_step(1000.0, CalendarAction::Hovered(Some(1))),
        demo_step(1300.0, book_best).press("book-1"),
        SessionStep::new(UNDO_MS as f64, expire),
    ]
}

pub fn script() -> Vec<Step> {
    [asking(), booking()].concat()
}

/// Under reduced motion the three times are on the calendar, waiting for a
/// choice.
pub fn resting() -> CalendarState {
    let mut state = initial();
    for step in asking() {
        state = reducer(&state, &step.action);
    }
    CalendarState {
        spoken: String::new(),
        ..state
    }
}

pub const LOOP_AFTER_MS: f64 = 2800.0;
