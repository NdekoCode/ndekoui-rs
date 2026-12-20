//! Where a dragged card goes: the lane it is over, its place among that
//! lane's cards, and the hit the board's collision detection reports.

use ndekoui_leptos::dnd::{
    Collision, CollisionArgs, DragEvent, Droppable, Over, array_move, closest_center,
    closest_corners, pointer_within,
};

use super::data::{Columns, LANES, LaneId};

const HIDDEN_PREFIX: &str = "hidden:";

/// The lane `id` names, or `None` when it names a card.
pub fn lane_id_of(id: &str) -> Option<LaneId> {
    let lane = LANES.iter().find(|lane| lane.id.value() == id);
    lane.map(|lane| lane.id)
}

fn position_of(items: &[String], id: &str) -> Option<usize> {
    items.iter().position(|item| item == id)
}

fn holds(columns: &Columns, lane: LaneId, task_id: &str) -> bool {
    let items = &columns[lane as usize];
    items.iter().any(|id| id == task_id)
}

pub fn lane_of(columns: &Columns, task_id: &str) -> Option<LaneId> {
    let lane = LANES.iter().find(|lane| holds(columns, lane.id, task_id));
    lane.map(|lane| lane.id)
}

/// The droppable id of a lane's row in the hidden columns list.
pub fn hidden_drop_id_of(lane: LaneId) -> String {
    format!("{HIDDEN_PREFIX}{}", lane.value())
}

/// The lane behind a row of the hidden columns list, or `None` for any
/// other droppable.
pub fn hidden_lane_of(id: &str) -> Option<LaneId> {
    let lane_id = id.strip_prefix(HIDDEN_PREFIX)?;
    lane_id_of(lane_id)
}

/// Drops the card at the end of a lane that is folded into the hidden
/// columns list.
pub fn move_to_lane_end(columns: &Columns, task_id: &str, lane: LaneId) -> Columns {
    let Some(from_lane) = lane_of(columns, task_id) else {
        return columns.clone();
    };
    if from_lane == lane {
        return columns.clone();
    }
    let mut next = columns.clone();
    next[from_lane as usize].retain(|id| id != task_id);
    next[lane as usize].push(task_id.to_string());
    next
}

pub fn target_lane_of(columns: &Columns, over_id: &str) -> Option<LaneId> {
    let lane = lane_id_of(over_id);
    lane.or_else(|| lane_of(columns, over_id))
}

/// The first hit that is a lane, with that lane.
fn lane_hit_of(hits: &[Collision]) -> Option<(LaneId, &Collision)> {
    for hit in hits {
        if let Some(lane) = lane_id_of(&hit.id) {
            return Some((lane, hit));
        }
    }
    None
}

/// Inside the lane under the pointer, the closest card wins; an empty lane is
/// the target itself.
pub fn detect_board_collision(args: &CollisionArgs, columns: &Columns) -> Vec<Collision> {
    let has_pointer = args.pointer.is_some();
    if !has_pointer {
        return closest_corners(args);
    }
    let pointer_hits = pointer_within(args);
    let hidden_hit = pointer_hits
        .iter()
        .find(|hit| hit.id.starts_with(HIDDEN_PREFIX));
    if let Some(hidden_hit) = hidden_hit {
        let id = hidden_hit.id.clone();
        let value = hidden_hit.value;
        return vec![Collision { id, value }];
    }
    let Some((lane, lane_hit)) = lane_hit_of(&pointer_hits) else {
        return pointer_hits;
    };
    let lane_task_ids = &columns[lane as usize];
    let in_lane = args
        .droppables
        .iter()
        .filter(|container| lane_task_ids.contains(&container.id));
    let card_containers: Vec<Droppable> = in_lane.cloned().collect();
    let is_empty_lane = card_containers.is_empty();
    if is_empty_lane {
        let id = lane_hit.id.clone();
        let value = lane_hit.value;
        return vec![Collision { id, value }];
    }
    let card_args = CollisionArgs {
        droppables: card_containers,
        ..args.clone()
    };
    closest_center(&card_args)
}

fn is_below_over(event: &DragEvent, over: &Over) -> bool {
    let translated = &event.active_rect;
    let half_height = over.rect.height / 2.0;
    let over_middle = over.rect.top + half_height;
    translated.top > over_middle
}

/// Moves the dragged card into the lane under it, before or after the card it
/// hovers.
pub fn move_across_lanes(columns: &Columns, event: &DragEvent, over: &Over) -> Columns {
    let active_id = &event.active;
    let Some(from_lane) = lane_of(columns, active_id) else {
        return columns.clone();
    };
    let Some(to_lane) = target_lane_of(columns, &over.id) else {
        return columns.clone();
    };
    if from_lane == to_lane {
        return columns.clone();
    }
    let to_items = &columns[to_lane as usize];
    let mut insert_at = to_items.len();
    let is_over_card = lane_id_of(&over.id).is_none();
    if is_over_card {
        let Some(over_index) = position_of(to_items, &over.id) else {
            return columns.clone();
        };
        insert_at = over_index;
        if is_below_over(event, over) {
            insert_at = over_index + 1;
        }
    }
    let mut next = columns.clone();
    next[from_lane as usize].retain(|id| id != active_id);
    next[to_lane as usize].insert(insert_at, active_id.clone());
    next
}

/// Reorders the dragged card inside its lane once it is dropped.
pub fn reorder_in_lane(columns: &Columns, active_id: &str, over_id: &str) -> Columns {
    let Some(lane) = lane_of(columns, active_id) else {
        return columns.clone();
    };
    let items = &columns[lane as usize];
    let Some(new_index) = position_of(items, over_id) else {
        return columns.clone();
    };
    let Some(old_index) = position_of(items, active_id) else {
        return columns.clone();
    };
    if old_index == new_index {
        return columns.clone();
    }
    let mut next = columns.clone();
    next[lane as usize] = array_move(items, old_index, new_index);
    next
}
