//! Which elements of a container the Tab key reaches, without a DOM, as Base
//! UI 1.9.0's `tabbable` chooses them: the focusable candidates, in document
//! order, whose tab index is 0 or more, with one radio button per group.
//! The flavours read the candidates from the page with `CANDIDATE_SELECTOR`.

/// The elements that may take the focus, as Base UI's `tabbable` lists them.
pub const CANDIDATE_SELECTOR: &str = "a[href],button,input,select,textarea,summary,details,iframe,object,embed,[tabindex],[contenteditable]:not([contenteditable=\"false\"]),audio[controls],video[controls]";

/// What the page says about one candidate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabCandidate<'a> {
    /// Its tab index, as `tabIndex` reads it, 0 for a `<details>`, an
    /// `<audio>`, a `<video>` or an editable element left at -1.
    pub tab_index: i32,
    /// Whether it can take the focus: enabled, shown, and in no `inert` or
    /// `hidden` subtree.
    pub is_focusable: bool,
    /// For a radio button with a name, the group it belongs to: its name,
    /// with its form when it has one.
    pub radio_group: Option<&'a str>,
    /// Whether that radio button is checked.
    pub is_checked: bool,
}

/// The positions, among `candidates`, of the elements the Tab key reaches,
/// in order. In a radio group, only the checked button is reached, or the
/// first when none is checked.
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

/// The radio button a group lets the Tab key reach: the checked one, or
/// the first.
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
