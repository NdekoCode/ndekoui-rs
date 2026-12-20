pub const CANDIDATE_SELECTOR: &str = "a[href],button,input,select,textarea,summary,details,iframe,object,embed,[tabindex],[contenteditable]:not([contenteditable=\"false\"]),audio[controls],video[controls]";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabCandidate<'a> {
    pub tab_index: i32,
    pub is_focusable: bool,
    pub radio_group: Option<&'a str>,
    pub is_checked: bool,
}

pub fn tabbable_positions(candidates: &[TabCandidate]) -> Vec<usize> {
    let mut positions = Vec::new();
    for (position, candidate) in candidates.iter().enumerate() {
        let is_reached = is_reached(candidates, position, candidate);
        if is_reached {
            positions.push(position);
        }
    }
    positions
}

fn is_reached(candidates: &[TabCandidate], position: usize, candidate: &TabCandidate) -> bool {
    if !candidate.is_focusable {
        return false;
    }
    let is_in_order = candidate.tab_index >= 0;
    if !is_in_order {
        return false;
    }
    let Some(group) = candidate.radio_group else {
        return true;
    };
    let reached = reached_radio(candidates, group);
    reached == Some(position)
}

fn reached_radio(candidates: &[TabCandidate], group: &str) -> Option<usize> {
    let mut first = None;
    for (position, candidate) in candidates.iter().enumerate() {
        let is_in_group = is_focusable_in_group(candidate, group);
        if !is_in_group {
            continue;
        }
        if candidate.is_checked {
            return Some(position);
        }
        if first.is_none() {
            first = Some(position);
        }
    }
    first
}

fn is_focusable_in_group(candidate: &TabCandidate, group: &str) -> bool {
    let is_in_group = candidate.radio_group == Some(group);
    candidate.is_focusable && is_in_group
}
