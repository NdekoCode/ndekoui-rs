//! Which cards the filters keep: values of one property combine with "or",
//! properties combine with "and".

use super::data::{LabelId, Priority, Task};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filters {
    pub priorities: Vec<Priority>,
    pub assignee_ids: Vec<&'static str>,
    pub labels: Vec<LabelId>,
}

pub fn active_filter_count_of(filters: &Filters) -> usize {
    let priority_count = filters.priorities.len();
    let assignee_count = filters.assignee_ids.len();
    let label_count = filters.labels.len();
    priority_count + assignee_count + label_count
}

fn matches_priority(task: &Task, filters: &Filters) -> bool {
    let is_unfiltered = filters.priorities.is_empty();
    if is_unfiltered {
        return true;
    }
    filters.priorities.contains(&task.priority)
}

fn matches_assignee(task: &Task, filters: &Filters) -> bool {
    let is_unfiltered = filters.assignee_ids.is_empty();
    if is_unfiltered {
        return true;
    }
    let mut assignees = task.assignee_ids.iter();
    assignees.any(|person_id| filters.assignee_ids.contains(person_id))
}

fn matches_label(task: &Task, filters: &Filters) -> bool {
    let is_unfiltered = filters.labels.is_empty();
    if is_unfiltered {
        return true;
    }
    let mut labels = task.labels.iter();
    labels.any(|label_id| filters.labels.contains(label_id))
}

/// Values of one property combine with "or", properties combine with "and".
pub fn matches_filters(task: &Task, filters: &Filters) -> bool {
    let has_priority = matches_priority(task, filters);
    let has_assignee = matches_assignee(task, filters);
    let has_label = matches_label(task, filters);
    has_priority && has_assignee && has_label
}

/// `values` with `value` taken out when it is there, added at the end when
/// it is not.
pub fn toggled_value<Value: Copy + PartialEq>(values: &[Value], value: Value) -> Vec<Value> {
    let is_picked = values.contains(&value);
    if is_picked {
        let kept = values.iter().filter(|candidate| **candidate != value);
        return kept.copied().collect();
    }
    let mut next = values.to_vec();
    next.push(value);
    next
}
