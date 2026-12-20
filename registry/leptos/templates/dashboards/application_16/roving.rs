/// The position an arrow key, Home or End moves to inside a row of items that share one tab
/// stop. None for any other key.
pub fn roving_target_of(key: &str, current: usize, count: usize) -> Option<usize> {
    let last = count.saturating_sub(1);
    let is_forward = key == "ArrowRight" || key == "ArrowDown";
    if is_forward {
        let next = current + 1;
        return Some(next.min(last));
    }
    let is_backward = key == "ArrowLeft" || key == "ArrowUp";
    if is_backward {
        return Some(current.saturating_sub(1));
    }
    if key == "Home" {
        return Some(0);
    }
    if key == "End" {
        return Some(last);
    }
    None
}
