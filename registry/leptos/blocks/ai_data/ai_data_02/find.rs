use std::cmp::Ordering;

use super::ask::MeetingRequest;
use super::data::{DAY_END, DAY_START, DayId, PersonId, day_index_of, person_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    pub day: DayId,
    pub start: i32,
    pub end: i32,
}

/// Time one person is taken: a meeting of theirs, or one booked here that
/// they attend.
#[derive(Clone, Debug, PartialEq)]
pub struct Busy {
    pub person: PersonId,
    pub slot: Slot,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Suggestion {
    pub slot: Slot,
    /// 1 is the best time found.
    pub rank: usize,
    pub reason: String,
}

struct Candidate {
    slot: Slot,
    score: i32,
    reason: String,
}

/// Candidate times start on the hour and on the half hour.
const STEP_MINUTES: usize = 30;

/// Less room than this between two meetings reads as back to back.
const BREATHING_MINUTES: i32 = 15;

const LUNCH_START: i32 = 12 * 60;

const LUNCH_END: i32 = 13 * 60;

const LATE_AFTER: i32 = 17 * 60;

/// Two times offered on one day sit at least this far apart, so the three
/// are real choices.
const SPREAD_MINUTES: i32 = 60;

const SUGGESTION_COUNT: usize = 3;

const BACK_TO_BACK_COST: i32 = 40;

const LATE_COST: i32 = 30;

const LUNCH_COST: i32 = 25;

const BEST_SCORE: i32 = 100;

fn overlaps(first: Slot, second: Slot) -> bool {
    let is_same_day = first.day == second.day;
    let starts_before_end = first.start < second.end;
    let ends_after_start = first.end > second.start;
    is_same_day && starts_before_end && ends_after_start
}

fn is_free(taken: &[&Busy], slot: Slot) -> bool {
    !taken.iter().any(|busy| overlaps(busy.slot, slot))
}

/// The meeting one of them leaves right before the slot, if any.
fn meeting_just_before<'a>(taken: &[&'a Busy], slot: Slot) -> Option<&'a Busy> {
    let found = taken.iter().find(|busy| {
        let is_same_day = busy.slot.day == slot.day;
        let gap = slot.start - busy.slot.end;
        let ends_before = gap >= 0;
        let is_too_short = gap < BREATHING_MINUTES;
        is_same_day && ends_before && is_too_short
    });
    found.copied()
}

/// The meeting one of them has to reach right after the slot, if any.
fn meeting_just_after<'a>(taken: &[&'a Busy], slot: Slot) -> Option<&'a Busy> {
    let found = taken.iter().find(|busy| {
        let is_same_day = busy.slot.day == slot.day;
        let gap = busy.slot.start - slot.end;
        let starts_after = gap >= 0;
        let is_too_short = gap < BREATHING_MINUTES;
        is_same_day && starts_after && is_too_short
    });
    found.copied()
}

fn who_of(attendees: &[PersonId]) -> &'static str {
    if attendees.len() > 2 {
        return "Everyone";
    }
    "Both"
}

fn owned_title_of(busy: &Busy) -> String {
    let owner = person_of(busy.person);
    format!("{} {}", owner.possessive, busy.title)
}

/// A slot starts from the best score and pays for what makes it worse. Its
/// reason names the first thing a person would mind, or says there is
/// none.
fn candidate_of(taken: &[&Busy], slot: Slot, who: &str) -> Candidate {
    let before = meeting_just_before(taken, slot);
    let after = meeting_just_after(taken, slot);
    let starts_before_lunch_ends = slot.start < LUNCH_END;
    let ends_after_lunch_starts = slot.end > LUNCH_START;
    let runs_into_lunch = starts_before_lunch_ends && ends_after_lunch_starts;
    let is_late = slot.end > LATE_AFTER;
    let mut score = BEST_SCORE;
    let mut reason = format!("{who} free, no back-to-back");
    if is_late {
        score -= LATE_COST;
        reason = format!("{who} free, last thing in the day");
    }
    if runs_into_lunch {
        score -= LUNCH_COST;
        reason = format!("{who} free, runs into lunch");
    }
    if let Some(after) = after {
        score -= BACK_TO_BACK_COST;
        let title = owned_title_of(after);
        reason = format!("{who} free, ends as {title} starts");
    }
    if let Some(before) = before {
        score -= BACK_TO_BACK_COST;
        let title = owned_title_of(before);
        reason = format!("{who} free, straight after {title}");
    }
    Candidate {
        slot,
        score,
        reason,
    }
}

fn candidates_on(
    day: DayId,
    request: &MeetingRequest,
    taken: &[&Busy],
    who: &str,
) -> Vec<Candidate> {
    let first = DAY_START.max(request.from);
    let day_end = DAY_END.min(request.until);
    let last_start = day_end - request.minutes;
    let starts = (first..=last_start).step_by(STEP_MINUTES);
    let slots = starts.map(|start| Slot {
        day,
        start,
        end: start + request.minutes,
    });
    let free = slots.filter(|slot| is_free(taken, *slot));
    free.map(|slot| candidate_of(taken, slot, who)).collect()
}

/// The best score first; between equals the earlier day, then the earlier
/// hour.
fn by_preference(first: &Candidate, second: &Candidate) -> Ordering {
    if first.score != second.score {
        return second.score.cmp(&first.score);
    }
    let first_day = day_index_of(first.slot.day);
    let second_day = day_index_of(second.slot.day);
    let day_order = first_day.cmp(&second_day);
    if day_order != Ordering::Equal {
        return day_order;
    }
    first.slot.start.cmp(&second.slot.start)
}

fn is_too_close(candidate: &Candidate, chosen: &Candidate) -> bool {
    let is_same_day = candidate.slot.day == chosen.slot.day;
    let reach_end = chosen.slot.end + SPREAD_MINUTES;
    let reach_start = chosen.slot.start - SPREAD_MINUTES;
    let starts_before_reach = candidate.slot.start < reach_end;
    let ends_after_reach = candidate.slot.end > reach_start;
    is_same_day && starts_before_reach && ends_after_reach
}

/// Works out when everyone asked is free for the length asked, and keeps
/// the best three: no model is called. `taken` holds the busy time of
/// every person; only the attendees are looked at.
pub fn suggestions_of(request: &MeetingRequest, taken: &[Busy]) -> Vec<Suggestion> {
    let theirs: Vec<&Busy> = taken
        .iter()
        .filter(|busy| request.attendees.contains(&busy.person))
        .collect();
    let who = who_of(&request.attendees);
    let mut candidates: Vec<Candidate> = request
        .days
        .iter()
        .flat_map(|day| candidates_on(*day, request, &theirs, who))
        .collect();
    candidates.sort_by(by_preference);
    let mut chosen: Vec<Candidate> = Vec::new();
    for candidate in candidates {
        let is_crowded = chosen.iter().any(|kept| is_too_close(&candidate, kept));
        if is_crowded {
            continue;
        }
        chosen.push(candidate);
        if chosen.len() == SUGGESTION_COUNT {
            break;
        }
    }
    let numbered = chosen.into_iter().enumerate();
    numbered
        .map(|(index, candidate)| Suggestion {
            slot: candidate.slot,
            rank: index + 1,
            reason: candidate.reason,
        })
        .collect()
}

/// Whether `start` falls inside the last band, so it joins it.
fn joins_last(bands: &[Slot], start: i32) -> bool {
    let Some(last) = bands.last() else {
        return false;
    };
    start <= last.end
}

/// The busy time of the attendees on one day, as bands that do not
/// overlap: what the calendar shades.
pub fn busy_bands_of(taken: &[Busy], attendees: &[PersonId], day: DayId) -> Vec<Slot> {
    let mut ordered: Vec<Slot> = taken
        .iter()
        .filter(|busy| {
            let is_attendee = attendees.contains(&busy.person);
            is_attendee && busy.slot.day == day
        })
        .map(|busy| busy.slot)
        .collect();
    ordered.sort_by_key(|slot| slot.start);
    let mut bands: Vec<Slot> = Vec::new();
    for busy in ordered {
        let joins = joins_last(&bands, busy.start);
        if !joins {
            bands.push(busy);
            continue;
        }
        if let Some(last) = bands.last_mut() {
            let reach = last.end.max(busy.end);
            last.end = reach;
        }
    }
    bands
}
