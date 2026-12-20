use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};

use ndekoui_leptos::date::CalendarDate;

use super::data::{
    CURRENT_USER_ID, NOW, PEOPLE, Person, Subtask, TEAM_KEY, TaskComment, WorkEvent, WorkEventKind,
};

/// The sub-tasks, comments and changes of the task, as the visit left them.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkState {
    pub subtasks: Vec<Subtask>,
    pub comments: Vec<TaskComment>,
    pub events: Vec<WorkEvent>,
}

/// The changes of one day, under the day's label.
#[derive(Clone, Debug, PartialEq)]
pub struct EventDay {
    pub key: String,
    pub label: String,
    pub events: Vec<WorkEvent>,
}

/// A run of a comment's words: plain text, or a mention of a known person.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub text: String,
    pub is_mention: bool,
}

const MINUTES_PER_HOUR: i64 = 60;

const MINUTES_PER_DAY: i64 = 24 * MINUTES_PER_HOUR;

const FIRST_FREE_NUMBER: u32 = 230;

/// `2026-11-05`, the date at the start of an ISO text.
const DATE_LENGTH: usize = 10;

const HOUR_DIGITS: Range<usize> = 11..13;

const MINUTE_DIGITS: Range<usize> = 14..16;

const SHORT_MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

const WEEKDAY_NAMES: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];

static CREATED_COUNT: AtomicU64 = AtomicU64::new(0);

fn next_seq() -> u64 {
    let previous = CREATED_COUNT.fetch_add(1, Ordering::Relaxed);
    previous + 1
}

fn next_id_of(prefix: &str) -> String {
    let seq = next_seq();
    format!("{prefix}-{seq}")
}

pub fn person_of(id: &str) -> Person {
    let mut candidates = PEOPLE.iter();
    let found = candidates.find(|person| person.id == id);
    found.copied().unwrap_or(PEOPLE[0])
}

pub fn current_user() -> Person {
    person_of(CURRENT_USER_ID)
}

pub fn actor_name_of(id: &str) -> &'static str {
    if id == CURRENT_USER_ID {
        return "You";
    }
    person_of(id).name
}

pub fn key_of(number: u32) -> String {
    format!("{TEAM_KEY}-{number}")
}

pub fn done_count_of(subtasks: &[Subtask]) -> usize {
    let done = subtasks.iter().filter(|subtask| subtask.is_done);
    done.count()
}

/// A local date and time, as `parseISO` reads `2026-11-05T09:31:00` or
/// `2026-11-07`.
#[derive(Clone, Copy)]
struct Moment {
    date: CalendarDate,
    hour: u32,
    minute: u32,
}

/// The two digits of `iso` at `digits`: 0 for a text with no time, which
/// `parseISO` reads as midnight.
fn number_at(iso: &str, digits: Range<usize>) -> u32 {
    let Some(text) = iso.get(digits) else {
        return 0;
    };
    text.parse().unwrap_or(0)
}

fn moment_of(iso: &str) -> Option<Moment> {
    let date_text = iso.get(..DATE_LENGTH)?;
    let date = CalendarDate::parse_iso(date_text)?;
    let hour = number_at(iso, HOUR_DIGITS);
    let minute = number_at(iso, MINUTE_DIGITS);
    Some(Moment { date, hour, minute })
}

fn minutes_of_day(moment: Moment) -> i64 {
    let hour = i64::from(moment.hour);
    let minute = i64::from(moment.minute);
    let hour_minutes = hour * MINUTES_PER_HOUR;
    hour_minutes + minute
}

/// `differenceInMinutes(later, earlier)`.
fn minutes_from(earlier: Moment, later: Moment) -> i64 {
    let days = later.date.days_since(earlier.date);
    let later_minutes = minutes_of_day(later);
    let earlier_minutes = minutes_of_day(earlier);
    let day_minutes = days * MINUTES_PER_DAY;
    let clock_minutes = later_minutes - earlier_minutes;
    day_minutes + clock_minutes
}

fn short_month_of(date: CalendarDate) -> &'static str {
    let index = date.month() - 1;
    SHORT_MONTH_NAMES[index as usize]
}

/// `MMM d`: `Nov 5`.
fn month_day_of(date: CalendarDate) -> String {
    let month = short_month_of(date);
    let day = date.day();
    format!("{month} {day}")
}

/// `differenceInCalendarDays(NOW, moment)`.
fn days_before_now(moment: Moment) -> Option<i64> {
    let now = moment_of(NOW)?;
    let days = now.date.days_since(moment.date);
    Some(days)
}

fn relative_label_of(moment: Moment) -> Option<String> {
    let now = moment_of(NOW)?;
    let minutes = minutes_from(moment, now);
    if minutes < 1 {
        return Some("Just now".to_string());
    }
    if minutes < MINUTES_PER_HOUR {
        return Some(format!("{minutes}m ago"));
    }
    let days = days_before_now(moment)?;
    if days == 0 {
        let hours = minutes / MINUTES_PER_HOUR;
        return Some(format!("{hours}h ago"));
    }
    if days == 1 {
        return Some("Yesterday".to_string());
    }
    let date = month_day_of(moment.date);
    Some(date)
}

pub fn relative_time_of(iso: &str) -> String {
    let moment = moment_of(iso);
    let label = moment.and_then(relative_label_of);
    label.unwrap_or_default()
}

/// `HH:mm`: `09:31`.
pub fn clock_of(iso: &str) -> String {
    let Some(moment) = moment_of(iso) else {
        return String::new();
    };
    let hour = moment.hour;
    let minute = moment.minute;
    format!("{hour:02}:{minute:02}")
}

fn due_label_at(moment: Moment) -> Option<String> {
    let days_before = days_before_now(moment)?;
    let days = -days_before;
    if days == 0 {
        return Some("Due today".to_string());
    }
    if days == 1 {
        return Some("Due tomorrow".to_string());
    }
    if days > 1 {
        return Some(format!("Due in {days} days"));
    }
    let late = days.abs();
    Some(format!("{late} days late"))
}

pub fn due_label_of(iso: &str) -> String {
    let moment = moment_of(iso);
    let label = moment.and_then(due_label_at);
    label.unwrap_or_default()
}

fn day_label_at(moment: Moment) -> Option<String> {
    let days = days_before_now(moment)?;
    if days == 0 {
        return Some("Today".to_string());
    }
    if days == 1 {
        return Some("Yesterday".to_string());
    }
    let weekday = WEEKDAY_NAMES[moment.date.weekday() as usize];
    let date = month_day_of(moment.date);
    Some(format!("{weekday}, {date}"))
}

/// `Today`, `Yesterday`, or `EEEE, MMM d`: `Tuesday, Nov 3`.
fn day_label_of(iso: &str) -> String {
    let moment = moment_of(iso);
    let label = moment.and_then(day_label_at);
    label.unwrap_or_default()
}

fn day_key_of(iso: &str) -> String {
    let key = iso.get(..DATE_LENGTH).unwrap_or(iso);
    key.to_string()
}

/// Newest day first, newest event first inside each day; events of the
/// same time keep their order.
pub fn event_days_of(events: &[WorkEvent]) -> Vec<EventDay> {
    let mut sorted = events.to_vec();
    sorted.sort_by(|first, second| second.at.cmp(first.at));
    let mut days: Vec<EventDay> = Vec::new();
    for event in sorted {
        let key = day_key_of(event.at);
        let last = days.last_mut();
        let same_day = last.filter(|day| day.key == key);
        if let Some(day) = same_day {
            day.events.push(event);
            continue;
        }
        let label = day_label_of(event.at);
        let day = EventDay {
            key,
            label,
            events: vec![event],
        };
        days.push(day);
    }
    days
}

fn verb_of(is_done: bool) -> &'static str {
    if is_done {
        return "completed";
    }
    "reopened"
}

fn toggle_event_of(subtask: &Subtask) -> WorkEvent {
    let verb = verb_of(subtask.is_done);
    let key = key_of(subtask.number);
    WorkEvent {
        id: format!("toggle-{}", subtask.id),
        kind: WorkEventKind::Subtask,
        actor_id: CURRENT_USER_ID,
        at: NOW,
        text: format!("{verb} {key} {}", subtask.title),
    }
}

/// A sub-task checked then unchecked in the same visit leaves one line in
/// the log, not two.
fn with_event(events: &[WorkEvent], event: WorkEvent) -> Vec<WorkEvent> {
    let others = events.iter().filter(|item| item.id != event.id);
    let mut next: Vec<WorkEvent> = others.cloned().collect();
    next.push(event);
    next
}

fn replaced_subtask(subtask: &Subtask, toggled: &Subtask) -> Subtask {
    if subtask.id != toggled.id {
        return subtask.clone();
    }
    toggled.clone()
}

pub fn toggled_subtask(state: &WorkState, subtask_id: &str) -> WorkState {
    let mut candidates = state.subtasks.iter();
    let found = candidates.find(|subtask| subtask.id == subtask_id);
    let Some(target) = found else {
        return state.clone();
    };
    let toggled = Subtask {
        is_done: !target.is_done,
        ..target.clone()
    };
    let replaced = state
        .subtasks
        .iter()
        .map(|subtask| replaced_subtask(subtask, &toggled));
    let subtasks = replaced.collect();
    let event = toggle_event_of(&toggled);
    let events = with_event(&state.events, event);
    WorkState {
        subtasks,
        comments: state.comments.clone(),
        events,
    }
}

fn next_number_of(subtasks: &[Subtask]) -> u32 {
    let numbers = subtasks.iter().map(|subtask| subtask.number);
    let highest = numbers.fold(FIRST_FREE_NUMBER, u32::max);
    highest + 1
}

pub fn added_subtask(state: &WorkState, title: &str) -> WorkState {
    let number = next_number_of(&state.subtasks);
    let key = key_of(number);
    let subtask = Subtask {
        id: next_id_of("subtask"),
        number,
        title: title.to_string(),
        is_done: false,
        assignee_id: None,
    };
    let event = WorkEvent {
        id: next_id_of("event"),
        kind: WorkEventKind::Subtask,
        actor_id: CURRENT_USER_ID,
        at: NOW,
        text: format!("added {key} {title}"),
    };
    let mut next = state.clone();
    next.subtasks.push(subtask);
    next.events.push(event);
    next
}

pub fn posted_comment(state: &WorkState, body: &str) -> WorkState {
    let comment = TaskComment {
        id: next_id_of("comment"),
        author_id: CURRENT_USER_ID,
        at: NOW,
        body: body.to_string(),
    };
    with_comment(state, comment)
}

fn with_comment(state: &WorkState, comment: TaskComment) -> WorkState {
    let event = WorkEvent {
        id: next_id_of("event"),
        kind: WorkEventKind::Comment,
        actor_id: comment.author_id,
        at: comment.at,
        text: "commented".to_string(),
    };
    let mut next = state.clone();
    next.comments.push(comment);
    next.events.push(event);
    next
}

/// `@First Last` for each known person.
fn mention_tokens() -> Vec<String> {
    let people = PEOPLE.iter();
    let tokens = people.map(|person| format!("@{}", person.name));
    tokens.collect()
}

fn push_plain(segments: &mut Vec<Segment>, text: &str) {
    if text.is_empty() {
        return;
    }
    let segment = Segment {
        text: text.to_string(),
        is_mention: false,
    };
    segments.push(segment);
}

/// Splits a comment into plain text and mentions of known people, written
/// "@First Last".
pub fn segments_of(text: &str) -> Vec<Segment> {
    let tokens = mention_tokens();
    let mut segments = Vec::new();
    let mut plain = String::new();
    let mut index = 0;
    while let Some(rest) = text.get(index..) {
        let Some(letter) = rest.chars().next() else {
            break;
        };
        let mut candidates = tokens.iter();
        let token = candidates.find(|candidate| rest.starts_with(candidate.as_str()));
        if let Some(token) = token {
            push_plain(&mut segments, &plain);
            let mention = Segment {
                text: token.clone(),
                is_mention: true,
            };
            segments.push(mention);
            plain.clear();
            index += token.len();
            continue;
        }
        plain.push(letter);
        index += letter.len_utf8();
    }
    push_plain(&mut segments, &plain);
    segments
}
