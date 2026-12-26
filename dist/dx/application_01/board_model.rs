use std::collections::{HashMap, HashSet};

use ndekoui_dioxus::icons::Icon;

use super::data::{BOARD_ORDER, IssueTypeId, PriorityId, Size, StatusId, Task, status_icon_of};
use super::task_edits::{TaskPatch, patched_task};
use super::task_model::{status_of, task_key_of};

pub type LaneId = StatusId;

pub type Columns = [Vec<String>; 5];

#[derive(Clone, Copy)]
pub struct LaneMeta {
    pub label: &'static str,
    pub color: &'static str,
    pub icon: Icon,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoardCard {
    pub id: String,
    pub number: String,
    pub title: String,
    pub kind: IssueTypeId,
    pub priority: PriorityId,
    pub size: Option<Size>,
    pub label_ids: Vec<&'static str>,
    pub assignee_ids: Vec<&'static str>,
    pub estimate_minutes: u32,
    pub worked_minutes: u32,
    pub is_tracked: bool,
}

pub fn lane_meta_of(id: LaneId) -> LaneMeta {
    let status = status_of(id);
    LaneMeta {
        label: status.name,
        color: status.color,
        icon: status_icon_of(id),
    }
}

fn worked_minutes_of(task: &Task) -> u32 {
    let mut total = 0;
    for entry in &task.worked {
        total += entry.minutes;
    }
    total
}

fn card_of(task: &Task) -> BoardCard {
    BoardCard {
        id: task.id.clone(),
        number: task_key_of(task),
        title: task.title.clone(),
        kind: task.kind,
        priority: task.priority,
        size: task.size,
        label_ids: task.label_ids.clone(),
        assignee_ids: task.assignee_ids.clone(),
        estimate_minutes: task.estimate_minutes.unwrap_or(0),
        worked_minutes: worked_minutes_of(task),
        is_tracked: task.tracked_by_id.is_some(),
    }
}

pub fn cards_of(tasks: &[Task]) -> HashMap<String, BoardCard> {
    let mut cards = HashMap::new();
    for task in tasks {
        let card = card_of(task);
        cards.insert(task.id.clone(), card);
    }
    cards
}

pub fn columns_of(tasks: &[Task]) -> Columns {
    let mut columns = Columns::default();
    for task in tasks {
        let lane = &mut columns[task.status as usize];
        lane.push(task.id.clone());
    }
    columns
}

fn moved_task(task: &Task, status: StatusId) -> Task {
    if task.status == status {
        return task.clone();
    }
    patched_task(task, TaskPatch::Status(status))
}

pub fn tasks_in_columns_of(tasks: &[Task], columns: &Columns) -> Vec<Task> {
    let mut placed: Vec<Task> = Vec::new();
    let mut placed_ids: HashSet<&str> = HashSet::new();
    for lane in BOARD_ORDER {
        for task_id in &columns[lane as usize] {
            let is_placed = placed_ids.contains(task_id.as_str());
            if is_placed {
                continue;
            }
            let found = tasks.iter().find(|task| &task.id == task_id);
            let Some(task) = found else {
                continue;
            };
            placed.push(moved_task(task, lane));
            placed_ids.insert(task_id);
        }
    }
    for task in tasks {
        let is_placed = placed_ids.contains(task.id.as_str());
        if !is_placed {
            placed.push(task.clone());
        }
    }
    placed
}
