//! What the list derives from its tasks: scopes, filters, groups, labels
//! and the wording of counts.

use ndekoui_dioxus::date::CalendarDate;

use super::data::{
    CURRENT_USER_ID, ISSUE_TYPES, IssueType, IssueTypeId, LABELS, Label, PEOPLE, PRIORITIES,
    Person, Priority, PriorityId, STATUSES, Status, StatusId, SubTaskCount, TEAM_KEY, TODAY, Task,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scope {
    Active,
    Done,
    All,
}

impl Scope {
    /// The scope as the React demo names it, for the tab values.
    pub fn value(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Done => "done",
            Self::All => "all",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScopeOption {
    pub id: Scope,
    pub label: &'static str,
    pub singular: &'static str,
    pub plural: &'static str,
}

pub const SCOPES: [ScopeOption; 3] = [
    ScopeOption {
        id: Scope::Active,
        label: "Active",
        singular: "active task",
        plural: "active tasks",
    },
    ScopeOption {
        id: Scope::Done,
        label: "Done",
        singular: "finished task",
        plural: "finished tasks",
    },
    ScopeOption {
        id: Scope::All,
        label: "All",
        singular: "task",
        plural: "tasks",
    },
];

const ACTIVE_GROUPS: [StatusId; 4] = [
    StatusId::InProgress,
    StatusId::InReview,
    StatusId::Todo,
    StatusId::Backlog,
];

const DONE_GROUPS: [StatusId; 1] = [StatusId::Done];

const ALL_GROUPS: [StatusId; 5] = [
    StatusId::InProgress,
    StatusId::InReview,
    StatusId::Todo,
    StatusId::Backlog,
    StatusId::Done,
];

fn scope_groups_of(scope: Scope) -> &'static [StatusId] {
    match scope {
        Scope::Active => &ACTIVE_GROUPS,
        Scope::Done => &DONE_GROUPS,
        Scope::All => &ALL_GROUPS,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterKey {
    Status,
    Priority,
    Assignee,
    Label,
    Kind,
}

const FILTER_KEYS: [FilterKey; 5] = [
    FilterKey::Status,
    FilterKey::Priority,
    FilterKey::Assignee,
    FilterKey::Label,
    FilterKey::Kind,
];

/// The values picked under each filter; the default picks none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filters {
    status: Vec<&'static str>,
    priority: Vec<&'static str>,
    assignee: Vec<&'static str>,
    label: Vec<&'static str>,
    kind: Vec<&'static str>,
}

impl Filters {
    pub fn values(&self, key: FilterKey) -> &[&'static str] {
        match key {
            FilterKey::Status => &self.status,
            FilterKey::Priority => &self.priority,
            FilterKey::Assignee => &self.assignee,
            FilterKey::Label => &self.label,
            FilterKey::Kind => &self.kind,
        }
    }

    fn values_mut(&mut self, key: FilterKey) -> &mut Vec<&'static str> {
        match key {
            FilterKey::Status => &mut self.status,
            FilterKey::Priority => &mut self.priority,
            FilterKey::Assignee => &mut self.assignee,
            FilterKey::Label => &mut self.label,
            FilterKey::Kind => &mut self.kind,
        }
    }
}

pub const NO_ASSIGNEE: &str = "none";

/// The tasks drawn under one status.
#[derive(Clone, Debug, PartialEq)]
pub struct TaskGroupData {
    pub status: StatusId,
    pub tasks: Vec<Task>,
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

pub fn tracker_of(task: &Task) -> Option<Person> {
    let tracked_by_id = task.tracked_by_id?;
    let mut candidates = PEOPLE.iter();
    let found = candidates.find(|person| person.id == tracked_by_id);
    found.copied()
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

/// The scope a tab value names, if it names one.
pub fn scope_id_of(value: &str) -> Option<Scope> {
    let mut candidates = SCOPES.iter();
    let found = candidates.find(|scope| scope.id.value() == value);
    found.map(|scope| scope.id)
}

pub fn scope_of(id: Scope) -> ScopeOption {
    let mut candidates = SCOPES.iter();
    let found = candidates.find(|scope| scope.id == id);
    found.copied().unwrap_or(SCOPES[0])
}

pub fn key_of(number: u32) -> String {
    format!("{TEAM_KEY}-{number}")
}

pub fn task_key_of(task: &Task) -> String {
    key_of(task.number)
}

pub fn is_assigned_to(task: &Task, person_id: &str) -> bool {
    task.assignee_ids.contains(&person_id)
}

/// How many child issues are done out of all of them; none when the task
/// has no child.
pub fn sub_task_count_of(task: &Task) -> Option<SubTaskCount> {
    let total = task.children.len() as u32;
    if total == 0 {
        return None;
    }
    let done_children = task
        .children
        .iter()
        .filter(|child| child.status == StatusId::Done);
    let done = done_children.count() as u32;
    Some(SubTaskCount { done, total })
}

pub fn is_in_scope(status: StatusId, scope: Scope) -> bool {
    if scope == Scope::All {
        return true;
    }
    let is_done = status == StatusId::Done;
    if scope == Scope::Done {
        return is_done;
    }
    !is_done
}

pub fn matches_search(task: &Task, query: &str) -> bool {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return true;
    }
    let title = task.title.to_lowercase();
    let key = task_key_of(task).to_lowercase();
    let is_in_title = title.contains(&needle);
    is_in_title || key.contains(&needle)
}

fn matches_any(selected: &[&'static str], values: &[&'static str]) -> bool {
    if selected.is_empty() {
        return true;
    }
    values.iter().any(|value| selected.contains(value))
}

pub fn assignee_values_of(task: &Task) -> Vec<&'static str> {
    if task.assignee_ids.is_empty() {
        return vec![NO_ASSIGNEE];
    }
    task.assignee_ids.clone()
}

pub fn matches_filters(task: &Task, filters: &Filters) -> bool {
    let assignee_values = assignee_values_of(task);
    let checks = [
        matches_any(filters.values(FilterKey::Status), &[task.status.value()]),
        matches_any(
            filters.values(FilterKey::Priority),
            &[task.priority.value()],
        ),
        matches_any(filters.values(FilterKey::Kind), &[task.kind.value()]),
        matches_any(filters.values(FilterKey::Label), &task.label_ids),
        matches_any(filters.values(FilterKey::Assignee), &assignee_values),
    ];
    checks.iter().all(|check| *check)
}

pub fn active_filter_count_of(filters: &Filters) -> usize {
    let mut count = 0;
    for key in FILTER_KEYS {
        count += filters.values(key).len();
    }
    count
}

pub fn is_filtering(query: &str, filters: &Filters) -> bool {
    let has_query = !query.trim().is_empty();
    let has_filters = active_filter_count_of(filters) > 0;
    has_query || has_filters
}

pub fn toggled_ids<Id: Copy + PartialEq>(ids: &[Id], id: Id, is_included: bool) -> Vec<Id> {
    let kept = ids.iter().filter(|current| **current != id);
    let mut without_id: Vec<Id> = kept.copied().collect();
    if is_included {
        without_id.push(id);
    }
    without_id
}

pub fn toggled_filters(
    filters: &Filters,
    key: FilterKey,
    value: &'static str,
    is_included: bool,
) -> Filters {
    let values = toggled_ids(filters.values(key), value, is_included);
    let mut next = filters.clone();
    *next.values_mut(key) = values;
    next
}

/// How many tasks each scope holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScopeCounts {
    active: usize,
    done: usize,
    all: usize,
}

impl ScopeCounts {
    pub fn of(self, scope: Scope) -> usize {
        match scope {
            Scope::Active => self.active,
            Scope::Done => self.done,
            Scope::All => self.all,
        }
    }
}

pub fn scope_counts_of(tasks: &[Task]) -> ScopeCounts {
    let done_tasks = tasks.iter().filter(|task| task.status == StatusId::Done);
    let done = done_tasks.count();
    let all = tasks.len();
    let active = all - done;
    ScopeCounts { active, done, all }
}

/// The groups the scope shows, in its order: a status with tasks placed
/// under it, or the one a draft is open in.
pub fn groups_of(
    tasks: &[Task],
    scope: Scope,
    placement_of: impl Fn(&Task) -> StatusId,
    draft_status: Option<StatusId>,
) -> Vec<TaskGroupData> {
    let mut groups = Vec::new();
    for status in scope_groups_of(scope) {
        let placed = tasks.iter().filter(|task| placement_of(task) == *status);
        let group_tasks: Vec<Task> = placed.cloned().collect();
        let has_tasks = !group_tasks.is_empty();
        let is_drafting = draft_status == Some(*status);
        if has_tasks || is_drafting {
            let group = TaskGroupData {
                status: *status,
                tasks: group_tasks,
            };
            groups.push(group);
        }
    }
    groups
}

/// The number after the highest one of the tasks and their child issues.
pub fn next_number_of(tasks: &[Task]) -> u32 {
    let mut highest = 0;
    for task in tasks {
        highest = highest.max(task.number);
        let child_numbers = task.children.iter().map(|child| child.number);
        highest = child_numbers.fold(highest, u32::max);
    }
    highest + 1
}

const SHORT_MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// The due date as date-fns writes `MMM d`, such as `Nov 6`.
pub fn due_label_of(due: &str) -> String {
    let Some(date) = CalendarDate::parse_iso(due) else {
        return due.to_string();
    };
    let index = date.month() - 1;
    let month = SHORT_MONTH_NAMES[index as usize];
    format!("{month} {}", date.day())
}

/// Whether an open task is past its due date.
pub fn is_overdue(task: &Task) -> bool {
    let Some(due) = &task.due else {
        return false;
    };
    if task.status == StatusId::Done {
        return false;
    }
    let Some(due_date) = CalendarDate::parse_iso(due) else {
        return false;
    };
    let Some(today) = CalendarDate::parse_iso(TODAY) else {
        return false;
    };
    due_date < today
}

pub fn count_label(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        return format!("{count} {singular}");
    }
    format!("{count} {plural}")
}

pub fn people_sentence_of(names: &[&str]) -> String {
    let Some((last, head)) = names.split_last() else {
        return "nobody".to_string();
    };
    if head.is_empty() {
        return last.to_string();
    }
    let joined = head.join(", ");
    format!("{joined} and {last}")
}
