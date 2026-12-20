pub fn is_outside(length: usize, position: isize) -> bool {
    let is_before = position < 0;
    let last = list_end(length) - 1;
    let is_after = position > last;
    is_before || is_after
}

pub fn step_to_enabled(disabled: &[bool], start: isize, backwards: bool) -> isize {
    let mut position = start;
    loop {
        position = moved(position, backwards);
        let is_item = !is_outside(disabled.len(), position);
        if !is_item {
            return position;
        }
        let item = position as usize;
        let is_disabled = disabled[item];
        if !is_disabled {
            return position;
        }
    }
}

pub fn first_enabled(disabled: &[bool]) -> isize {
    let before_first = -1;
    step_to_enabled(disabled, before_first, false)
}

pub fn last_enabled(disabled: &[bool]) -> isize {
    let after_last = list_end(disabled.len());
    step_to_enabled(disabled, after_last, true)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ListStep {
    pub backwards: bool,
    pub loops: bool,
    pub allows_escape: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StepLanding {
    pub index: Option<usize>,
    pub wrapped: bool,
}

pub fn next_position(disabled: &[bool], current: isize, step: ListStep) -> StepLanding {
    let min_index = first_enabled(disabled);
    let max_index = last_enabled(disabled);
    if !step.loops {
        let reached = step_to_enabled(disabled, current, step.backwards);
        let held = held_inside(reached, min_index, max_index, step.backwards);
        return landing(disabled.len(), held, false);
    }
    let is_at_end = is_at_far_end(current, min_index, max_index, step.backwards);
    if !is_at_end {
        let reached = step_to_enabled(disabled, current, step.backwards);
        return landing(disabled.len(), reached, false);
    }
    let outside = outside_position(disabled.len(), step.backwards);
    let is_inside = current != outside;
    let escapes = step.allows_escape && is_inside;
    if escapes {
        return landing(disabled.len(), -1, false);
    }
    let wrapped_to = wrap_target(min_index, max_index, step.backwards);
    landing(disabled.len(), wrapped_to, true)
}

fn list_end(length: usize) -> isize {
    length as isize
}

fn moved(position: isize, backwards: bool) -> isize {
    if backwards {
        return position - 1;
    }
    position + 1
}

fn held_inside(reached: isize, min_index: isize, max_index: isize, backwards: bool) -> isize {
    if backwards {
        return reached.max(min_index);
    }
    reached.min(max_index)
}

fn is_at_far_end(current: isize, min_index: isize, max_index: isize, backwards: bool) -> bool {
    if backwards {
        return current <= min_index;
    }
    current >= max_index
}

fn outside_position(length: usize, backwards: bool) -> isize {
    if backwards {
        return -1;
    }
    list_end(length)
}

fn wrap_target(min_index: isize, max_index: isize, backwards: bool) -> isize {
    if backwards {
        return max_index;
    }
    min_index
}

fn landing(length: usize, position: isize, wrapped: bool) -> StepLanding {
    let left_list = is_outside(length, position);
    if left_list {
        return StepLanding {
            index: None,
            wrapped,
        };
    }
    let index = position as usize;
    StepLanding {
        index: Some(index),
        wrapped,
    }
}
