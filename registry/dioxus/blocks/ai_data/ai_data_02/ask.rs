use super::data::{
    DAY_END, DAY_START, DAYS, DayId, PEOPLE, PersonId, day_index_of, day_of, person_of,
};

#[derive(Clone, Debug, PartialEq)]
pub struct MeetingRequest {
    pub minutes: i32,
    /// You are always part of it.
    pub attendees: Vec<PersonId>,
    pub days: Vec<DayId>,
    /// The part of the day the meeting has to sit in, in minutes since
    /// midnight.
    pub from: i32,
    pub until: i32,
}

pub const NO_ATTENDEE_LINE: &str = "Say who should join: Maya, Jonas or everyone.";

const DEFAULT_MINUTES: i32 = 30;

const SHORTEST_MINUTES: f64 = 15.0;

const LONGEST_MINUTES: f64 = 240.0;

const MINUTES_PER_HOUR: f64 = 60.0;

const NOON: i32 = 12 * 60;

const AFTER_LUNCH: i32 = 13 * 60;

const MINUTE_UNITS: [&str; 5] = ["minutes", "minute", "mins", "min", "m"];

const HOUR_UNITS: [&str; 5] = ["hours", "hour", "hrs", "hr", "h"];

const EVERYONE_PHRASES: [&str; 4] = ["everyone", "everybody", "all three", "the team"];

fn person_phrases_of(person: PersonId) -> &'static [&'static str] {
    match person {
        PersonId::You => &[],
        PersonId::Maya => &["maya"],
        PersonId::Jonas => &["jonas"],
    }
}

fn day_phrases_of(day: DayId) -> &'static [&'static str] {
    match day {
        DayId::Mon => &["monday", "mon", "today"],
        DayId::Tue => &["tuesday", "tue", "tomorrow"],
        DayId::Wed => &["wednesday", "wed"],
        DayId::Thu => &["thursday", "thu"],
        DayId::Fri => &["friday", "fri"],
    }
}

const LATE_WEEK_PHRASES: [&str; 3] = ["before the weekend", "end of the week", "late this week"];

const EARLY_WEEK_PHRASES: [&str; 2] = ["early this week", "start of the week"];

const MORNING_PHRASES: [&str; 3] = ["morning", "before lunch", "before noon"];

const AFTERNOON_PHRASES: [&str; 2] = ["afternoon", "after lunch"];

const LATE_WEEK: [DayId; 2] = [DayId::Thu, DayId::Fri];

const EARLY_WEEK: [DayId; 2] = [DayId::Mon, DayId::Tue];

fn all_days() -> Vec<DayId> {
    DAYS.iter().map(|day| day.id).collect()
}

/// Lower case words between single spaces, with a space at both ends so a
/// phrase is matched whole.
fn sentence_of(text: &str) -> String {
    let lowered = text.to_lowercase();
    let spaced: String = lowered.chars().map(spaced_character_of).collect();
    let words: Vec<&str> = spaced.split_whitespace().collect();
    let joined = words.join(" ");
    format!(" {joined} ")
}

/// A letter or a digit stays, anything else becomes a space.
fn spaced_character_of(character: char) -> char {
    let is_letter = character.is_ascii_lowercase();
    let is_digit = character.is_ascii_digit();
    let is_kept = is_letter || is_digit;
    if is_kept {
        return character;
    }
    ' '
}

fn names(sentence: &str, phrases: &[&str]) -> bool {
    phrases.iter().any(|phrase| {
        let whole = format!(" {phrase} ");
        sentence.contains(&whole)
    })
}

/// The unit that follows the digits of a word: the rest of the word, or
/// the next word when the digits stand alone.
fn unit_of<'a>(rest: &'a str, next: Option<&'a str>) -> Option<&'a str> {
    if !rest.is_empty() {
        return Some(rest);
    }
    next
}

/// The count `words` start with: digits that begin the first word, then
/// one of `units`, joined to them (`45min`) or as the next word
/// (`45 minutes`).
fn count_at(words: &[&str], units: &[&str]) -> Option<f64> {
    let word = words.first()?;
    let digits_end = word.find(|character: char| !character.is_ascii_digit());
    let digits_length = digits_end.unwrap_or(word.len());
    if digits_length == 0 {
        return None;
    }
    let (digits, rest) = word.split_at(digits_length);
    let next = words.get(1).copied();
    let unit = unit_of(rest, next)?;
    let is_unit = units.contains(&unit);
    if !is_unit {
        return None;
    }
    digits.parse::<f64>().ok()
}

/// The count of the first word that gives one in `units`.
fn count_in(sentence: &str, units: &[&str]) -> Option<f64> {
    let words: Vec<&str> = sentence.split_whitespace().collect();
    let mut starts = 0..words.len();
    starts.find_map(|start| count_at(&words[start..], units))
}

fn bounded_minutes(minutes: f64) -> f64 {
    let at_least_shortest = SHORTEST_MINUTES.max(minutes);
    LONGEST_MINUTES.min(at_least_shortest)
}

/// The lengths said in words. A longer phrase is read before the shorter
/// one it contains.
fn spelled_minutes_of(sentence: &str) -> i32 {
    if names(sentence, &["an hour and a half"]) {
        return 90;
    }
    if names(sentence, &["half an hour"]) {
        return 30;
    }
    if names(sentence, &["an hour", "one hour"]) {
        return 60;
    }
    DEFAULT_MINUTES
}

/// 45 minutes, 2 hours, 1 hour 30 minutes, or a length said in words.
fn minutes_of(sentence: &str) -> i32 {
    let minutes = count_in(sentence, &MINUTE_UNITS);
    let hours = count_in(sentence, &HOUR_UNITS);
    let has_figure = minutes.is_some() || hours.is_some();
    if !has_figure {
        return spelled_minutes_of(sentence);
    }
    let hour_count = hours.unwrap_or_default();
    let from_hours = hour_count * MINUTES_PER_HOUR;
    let from_minutes = minutes.unwrap_or_default();
    let total = from_hours + from_minutes;
    let bounded = bounded_minutes(total);
    bounded as i32
}

fn guests_of(sentence: &str) -> Vec<PersonId> {
    let ids = PEOPLE.iter().map(|person| person.id);
    if names(sentence, &EVERYONE_PHRASES) {
        let others = ids.filter(|id| *id != PersonId::You);
        return others.collect();
    }
    let named = ids.filter(|id| names(sentence, person_phrases_of(*id)));
    named.collect()
}

fn days_of(sentence: &str) -> Vec<DayId> {
    if names(sentence, &LATE_WEEK_PHRASES) {
        return LATE_WEEK.to_vec();
    }
    if names(sentence, &EARLY_WEEK_PHRASES) {
        return EARLY_WEEK.to_vec();
    }
    let days = all_days();
    let named: Vec<DayId> = days
        .iter()
        .copied()
        .filter(|day| names(sentence, day_phrases_of(*day)))
        .collect();
    if !named.is_empty() {
        return named;
    }
    days
}

/// The part of the day the meeting has to sit in: from, until.
fn day_part_of(sentence: &str) -> (i32, i32) {
    if names(sentence, &MORNING_PHRASES) {
        return (DAY_START, NOON);
    }
    if names(sentence, &AFTERNOON_PHRASES) {
        return (AFTER_LUNCH, DAY_END);
    }
    (DAY_START, DAY_END)
}

/// Reads a plain request into a meeting to place: how long, with whom, on
/// which days and in which part of the day. A handful of word lists, no
/// model. It returns nothing when nobody is named.
pub fn request_of_question(text: &str) -> Option<MeetingRequest> {
    let sentence = sentence_of(text);
    let guests = guests_of(&sentence);
    if guests.is_empty() {
        return None;
    }
    let (from, until) = day_part_of(&sentence);
    let attendees = [vec![PersonId::You], guests].concat();
    Some(MeetingRequest {
        minutes: minutes_of(&sentence),
        attendees,
        days: days_of(&sentence),
        from,
        until,
    })
}

/// Maya and Jonas.
pub fn guest_names_of(attendees: &[PersonId]) -> String {
    let guests = attendees.iter().filter(|id| **id != PersonId::You);
    let short_names: Vec<&str> = guests.map(|id| person_of(*id).short_name).collect();
    short_names.join(" and ")
}

fn are_neighbours(days: &[DayId]) -> bool {
    let Some(first_day) = days.first() else {
        return true;
    };
    let first = day_index_of(*first_day);
    let mut numbered = days.iter().enumerate();
    numbered.all(|(index, day)| day_index_of(*day) == first + index)
}

/// Thu, Thu to Fri, Tue and Thu.
fn days_label_of(days: &[DayId]) -> String {
    let labels: Vec<&str> = days.iter().map(|day| day_of(*day).label).collect();
    let has_several = days.len() > 1;
    let is_range = has_several && are_neighbours(days);
    if is_range {
        let first = labels.first().copied().unwrap_or_default();
        let last = labels.last().copied().unwrap_or_default();
        return format!("{first} to {last}");
    }
    labels.join(" and ")
}

/// 45 min with Maya and Jonas, Thu to Fri.
pub fn request_line_of(request: &MeetingRequest) -> String {
    let guests = guest_names_of(&request.attendees);
    let days = days_label_of(&request.days);
    format!("{} min with {guests}, {days}", request.minutes)
}
