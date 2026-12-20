use super::drag::DragAxis;

const SPACE: &str = " ";
const ESCAPE: &str = "Escape";

const ARROWS: [&str; 4] = ["ArrowUp", "ArrowLeft", "ArrowDown", "ArrowRight"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReorderKeyPress<'a> {
    pub key: &'a str,
    pub has_modifier: bool,
    pub is_repeat: bool,
    pub is_grabbed: bool,
    pub is_right_to_left: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReorderKeyAction {
    Pass,
    Hold,
    Grab,
    Drop,
    Restore,
    Move(usize),
    Focus(usize),
}

pub fn reorder_key_action(
    press: ReorderKeyPress<'_>,
    axis: DragAxis,
    index: usize,
    length: usize,
) -> ReorderKeyAction {
    if press.has_modifier {
        return ReorderKeyAction::Pass;
    }
    let is_space = press.key == SPACE;
    if is_space {
        return space_action(press);
    }
    let is_escape = press.key == ESCAPE;
    let restores = is_escape && press.is_grabbed;
    if restores {
        return ReorderKeyAction::Restore;
    }
    let Some(arrow) = ARROWS.iter().position(|arrow| *arrow == press.key) else {
        return ReorderKeyAction::Pass;
    };
    let arrow_axis = arrow_axis_of(arrow);
    let is_across = arrow_axis != axis;
    if is_across {
        return ReorderKeyAction::Pass;
    }
    let Some(target) = target_of(press, arrow, index, length) else {
        return ReorderKeyAction::Hold;
    };
    if press.is_grabbed {
        return ReorderKeyAction::Move(target);
    }
    ReorderKeyAction::Focus(target)
}

fn space_action(press: ReorderKeyPress<'_>) -> ReorderKeyAction {
    if press.is_repeat {
        return ReorderKeyAction::Hold;
    }
    if press.is_grabbed {
        return ReorderKeyAction::Drop;
    }
    ReorderKeyAction::Grab
}

fn arrow_axis_of(arrow: usize) -> DragAxis {
    let is_side = arrow % 2 == 1;
    if is_side {
        return DragAxis::X;
    }
    DragAxis::Y
}

fn target_of(
    press: ReorderKeyPress<'_>,
    arrow: usize,
    index: usize,
    length: usize,
) -> Option<usize> {
    let points_forward = arrow > 1;
    let is_side = arrow % 2 == 1;
    let turns_round = is_side && press.is_right_to_left;
    let moves_forward = points_forward != turns_round;
    let target = next_index_of(index, moves_forward)?;
    let is_inside = target < length;
    is_inside.then_some(target)
}

fn next_index_of(index: usize, moves_forward: bool) -> Option<usize> {
    if moves_forward {
        return index.checked_add(1);
    }
    index.checked_sub(1)
}
