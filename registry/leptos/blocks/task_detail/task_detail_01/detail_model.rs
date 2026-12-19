//! What the drawer derives from a task: names, keys, dates, durations, the
//! feed's filters and day groups, and the wording of counts.

use ndekoui_leptos::date::CalendarDate;

use super::data::{
    CURRENT_USER_ID, FeedItem, FeedKind, ISSUE_TYPES, IssueType, IssueTypeId, LABELS, Label,
    PEOPLE, PRIORITIES, Person, Priority, PriorityId, STATUSES, Status, StatusId, TEAM_KEY, TODAY,
    TaskDetail,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FeedFilter {
    All,
    Comments,
    History,
}

impl FeedFilter {
    /// The filter as the React demo names it, for the tab values.
    pub fn value(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Comments => "comments",
            Self::History => "history",
        }
    }
}

/// The feed items of one day, under the day's label.
#[derive(Clone, Debug, PartialEq)]
pub struct DayGroup {
    pub day: String,
    pub label: String,
    pub items: Vec<FeedItem>,
}

/// A due date the menu offers, with its name.
#[derive(Clone, Debug, PartialEq)]
pub struct DatePreset {
    pub label: &'static str,
    pub date: String,
}

pub fn status_of(id: StatusId) -> Status {
    let mut candidates = STATUSES.iter();
    let found = candidates.find(|status| status.id == id);
    found.copied().unwrap_or(STATUSES[0])
}

pub fn priority_of(id: PriorityId) -> Priority {
    let mut candidates = PRIORITIES.iter();
    let found = candidates.find(|priority| priority.id == id);
    found.copied().unwrap_or(PRIORITIES[0])
}

pub fn issue_type_of(id: IssueTypeId) -> IssueType {
    let mut candidates = ISSUE_TYPES.iter();
    let found = candidates.find(|kind| kind.id == id);
    found.copied().unwrap_or(ISSUE_TYPES[0])
}

pub fn person_of(id: &str) -> Person {
    let mut candidates = PEOPLE.iter();
    let found = candidates.find(|person| person.id == id);
    found.copied().unwrap_or(PEOPLE[0])
}

pub fn current_user() -> Person {
    person_of(CURRENT_USER_ID)
}

pub fn people_of(ids: &[&'static str]) -> Vec<Person> {
    let found = PEOPLE.iter().filter(|person| ids.contains(&person.id));
    found.copied().collect()
}

pub fn labels_of(ids: &[&'static str]) -> Vec<Label> {
    let found = LABELS.iter().filter(|label| ids.contains(&label.id));
    found.copied().collect()
}

/// The status a menu value names, if it names one.
pub fn status_id_of(value: &str) -> Option<StatusId> {
    let mut candidates = STATUSES.iter();
    let found = candidates.find(|status| status.id.value() == value);
    found.map(|status| status.id)
}

/// The priority a menu value names, if it names one.
pub fn priority_id_of(value: &str) -> Option<PriorityId> {
    let mut candidates = PRIORITIES.iter();
    let found = candidates.find(|priority| priority.id.value() == value);
    found.map(|priority| priority.id)
}

const FEED_FILTERS: [FeedFilter; 3] = [FeedFilter::All, FeedFilter::Comments, FeedFilter::History];

/// The feed filter a tab value names, if it names one.
pub fn feed_filter_of(value: &str) -> Option<FeedFilter> {
    let mut candidates = FEED_FILTERS.iter();
    let found = candidates.find(|filter| filter.value() == value);
    found.copied()
}

pub fn key_of(number: u32) -> String {
    format!("{TEAM_KEY}-{number}")
}

pub fn task_url_of(number: u32) -> String {
    let key = key_of(number);
    format!("https://example.com/mossline/tasks/{key}")
}

pub fn toggled_ids(ids: &[&'static str], id: &'static str, is_included: bool) -> Vec<&'static str> {
    let kept = ids.iter().filter(|current| **current != id);
    let mut without_id: Vec<&'static str> = kept.copied().collect();
    if is_included {
        without_id.push(id);
    }
    without_id
}

pub fn duration_label(minutes: u32) -> String {
    let hours = minutes / 60;
    let rest = minutes % 60;
    format!("{hours}h {rest:02}m")
}

const SHORT_MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

const SHORT_WEEKDAY_NAMES: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

const DAYS_PER_WEEK: u32 = 7;

const MONDAY: u32 = 1;

/// The day of a `yyyy-MM-dd` date or of a `yyyy-MM-ddTHH:mm:ss` stamp.
fn day_of(iso: &str) -> Option<CalendarDate> {
    let day_text = iso.get(..10)?;
    CalendarDate::parse_iso(day_text)
}

fn today() -> CalendarDate {
    let parsed = CalendarDate::parse_iso(TODAY);
    let fallback = CalendarDate::from_days_since_epoch(0);
    parsed.unwrap_or(fallback)
}

/// The date as date-fns writes `MMM d`, such as `Nov 6`.
fn month_day_of(date: CalendarDate) -> String {
    let index = date.month() - 1;
    let month = SHORT_MONTH_NAMES[index as usize];
    format!("{month} {}", date.day())
}

/// The date as date-fns writes `EEE, MMM d`, such as `Fri, Nov 6`.
fn weekday_month_day_of(date: CalendarDate) -> String {
    let weekday = SHORT_WEEKDAY_NAMES[date.weekday() as usize];
    let month_day = month_day_of(date);
    format!("{weekday}, {month_day}")
}

pub fn short_date_of(iso: &str) -> String {
    let Some(date) = day_of(iso) else {
        return iso.to_string();
    };
    month_day_of(date)
}

pub fn long_date_of(iso: &str) -> String {
    let Some(date) = day_of(iso) else {
        return iso.to_string();
    };
    weekday_month_day_of(date)
}

/// The time of a stamp as date-fns writes `HH:mm`.
pub fn time_of(iso: &str) -> String {
    let time = iso.get(11..16);
    let shown = time.unwrap_or("00:00");
    shown.to_string()
}

pub fn is_overdue(task: &TaskDetail) -> bool {
    let Some(due) = &task.due else {
        return false;
    };
    if task.status == StatusId::Done {
        return false;
    }
    let Some(due_date) = day_of(due) else {
        return false;
    };
    due_date < today()
}

/// The first Monday after `date`, as date-fns' `nextMonday`: a week later
/// when `date` is a Monday.
fn next_monday_of(date: CalendarDate) -> CalendarDate {
    let shifted = MONDAY + DAYS_PER_WEEK - date.weekday();
    let mut days = shifted % DAYS_PER_WEEK;
    if days == 0 {
        days = DAYS_PER_WEEK;
    }
    date.add_days(i64::from(days))
}

fn preset_of(label: &'static str, date: CalendarDate) -> DatePreset {
    let date = date.iso_string();
    DatePreset { label, date }
}

pub fn date_presets_of() -> Vec<DatePreset> {
    let today = today();
    vec![
        preset_of("Today", today),
        preset_of("Tomorrow", today.add_days(1)),
        preset_of("Next Monday", next_monday_of(today)),
        preset_of("In a week", today.add_days(7)),
        preset_of("In two weeks", today.add_days(14)),
    ]
}

pub const ESTIMATE_PRESETS: [u32; 5] = [30, 60, 120, 240, 480];

fn day_label_of(day: &str) -> String {
    let Some(date) = day_of(day) else {
        return day.to_string();
    };
    let today = today();
    if date == today {
        return "Today".to_string();
    }
    let yesterday = today.add_days(-1);
    if date == yesterday {
        return "Yesterday".to_string();
    }
    weekday_month_day_of(date)
}

fn is_comment(item: &FeedItem) -> bool {
    item.kind == FeedKind::Comment
}

fn matches_feed_filter(item: &FeedItem, filter: FeedFilter) -> bool {
    match filter {
        FeedFilter::Comments => is_comment(item),
        FeedFilter::History => !is_comment(item),
        FeedFilter::All => true,
    }
}

/// How many feed items each filter shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FeedCounts {
    all: usize,
    comments: usize,
    history: usize,
}

impl FeedCounts {
    pub fn of(self, filter: FeedFilter) -> usize {
        match filter {
            FeedFilter::All => self.all,
            FeedFilter::Comments => self.comments,
            FeedFilter::History => self.history,
        }
    }
}

pub fn feed_counts_of(items: &[FeedItem]) -> FeedCounts {
    let comment_items = items.iter().filter(|item| is_comment(item));
    let comments = comment_items.count();
    let all = items.len();
    let history = all - comments;
    FeedCounts {
        all,
        comments,
        history,
    }
}

/// The items the filter shows, oldest first, grouped by day.
pub fn day_groups_of(items: &[FeedItem], filter: FeedFilter) -> Vec<DayGroup> {
    let shown = items
        .iter()
        .filter(|item| matches_feed_filter(item, filter));
    let mut sorted: Vec<FeedItem> = shown.cloned().collect();
    sorted.sort_by(|first, second| first.at.cmp(&second.at));
    let mut groups: Vec<DayGroup> = Vec::new();
    for item in sorted {
        let day_text = item.at.get(..10).unwrap_or(&item.at);
        let day = day_text.to_string();
        let is_same_group = groups.last().is_some_and(|last| last.day == day);
        if is_same_group {
            if let Some(last) = groups.last_mut() {
                last.items.push(item);
            }
            continue;
        }
        let label = day_label_of(&day);
        let group = DayGroup {
            day,
            label,
            items: vec![item],
        };
        groups.push(group);
    }
    groups
}

pub fn count_label(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        return format!("{count} {singular}");
    }
    format!("{count} {plural}")
}

/// The number the next child issue takes: one past every task and child
/// number in use.
pub fn next_number_of(tasks: &[TaskDetail]) -> u32 {
    let mut highest = 0;
    for task in tasks {
        highest = highest.max(task.number);
        for child in &task.children {
            highest = highest.max(child.number);
        }
    }
    highest + 1
}
