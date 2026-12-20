use ndekoui_dioxus::tree::{AssistiveDndState, DragTarget, TreeInstance, TreeItemInstance};

fn names_of(rows: &[TreeItemInstance]) -> String {
    let names = rows.iter().map(TreeItemInstance::name);
    let names: Vec<String> = names.collect();
    names.join(", ")
}

fn place_of(tree: TreeInstance, target: &DragTarget) -> String {
    let parent = tree.item(&target.item_id);
    let parent_name = parent.name();
    let Some(place) = target.place else {
        return format!("inside {parent_name}");
    };
    let position = place.child_index + 1;
    format!("position {position} in {parent_name}")
}

/// What screen readers say once `rows` land on `target`.
pub fn move_notice_of(rows: &[TreeItemInstance], target: &DragTarget) -> String {
    let names = names_of(rows);
    let Some(first_row) = rows.first() else {
        return String::new();
    };
    let tree = first_row.tree();
    let parent = tree.item(&target.item_id);
    let parent_name = parent.name();
    format!("Moved {names} to {parent_name}")
}

/// Only a drag from the keyboard is spoken: a drag with the pointer is
/// already seen by the person doing it.
pub fn drag_status_of(tree: TreeInstance) -> String {
    let state = tree.state();
    let Some(target) = state.drag_target() else {
        return String::new();
    };
    let dragged = state.dragged_items();
    let rows = dragged.iter().map(|item_id| tree.item(item_id));
    let rows: Vec<TreeItemInstance> = rows.collect();
    let names = names_of(&rows);
    let place = place_of(tree, target);
    let has_started = state.assistive_dnd_state == AssistiveDndState::Started;
    if has_started {
        return format!(
            "Picked up {names}, {place}. Arrow keys move, Enter drops, Escape cancels."
        );
    }
    let is_dragging = state.assistive_dnd_state == AssistiveDndState::Dragging;
    if is_dragging {
        return format!("{names}, {place}");
    }
    String::new()
}

/// The drag from the keyboard while there is one, else the last move.
pub fn spoken_status_of(drag_status: String, move_notice: String) -> String {
    let is_dragging = !drag_status.is_empty();
    if is_dragging {
        return drag_status;
    }
    move_notice
}
