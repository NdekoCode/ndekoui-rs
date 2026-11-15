//! The page's scroll lock of Base UI 1.9.0, without a DOM: one lock for all
//! the modal popups open at once, taken a task after the first one asks and
//! released a task after the last one lets go, as Base UI's `ScrollLocker`
//! counts them, and the values its lock writes on the page.

const STABLE: &str = "stable";
const STABLE_BOTH_EDGES: &str = "stable both-edges";
const BOTH_EDGES: &str = "both-edges";

/// How many popups hold the lock, and whether the page is locked. Each
/// answer that schedules a task asks the caller to run the matching check
/// in a 0 ms timer, as Base UI does, so a popup that closes and another
/// that opens in the same task keep the page still.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrollLockCount {
    holders: u32,
    is_locked: bool,
}

impl ScrollLockCount {
    /// No holder, and the page free.
    pub const fn new() -> Self {
        Self {
            holders: 0,
            is_locked: false,
        }
    }

    /// A popup asks for the lock: whether to lock the page after a task.
    pub fn acquire(&mut self) -> bool {
        self.holders += 1;
        let is_first = self.holders == 1;
        is_first && !self.is_locked
    }

    /// A popup lets go of the lock: whether to free the page after a task.
    pub fn release(&mut self) -> bool {
        self.holders = self.holders.saturating_sub(1);
        let is_last = self.holders == 0;
        is_last && self.is_locked
    }

    /// Whether the page should be locked when the task runs: a popup still
    /// holds the lock, and the page is free.
    pub fn should_lock(self) -> bool {
        let is_held = self.holders > 0;
        is_held && !self.is_locked
    }

    /// The page is now locked.
    pub fn locked(&mut self) {
        self.is_locked = true;
    }

    /// Whether the page should be freed when the task runs: nobody holds
    /// the lock any more, and the page is locked.
    pub fn should_unlock(self) -> bool {
        let is_free = self.holders == 0;
        is_free && self.is_locked
    }

    /// The page is free again.
    pub fn unlocked(&mut self) {
        self.is_locked = false;
    }
}

/// The `scrollbar-gutter` the lock gives `<html>`, keeping both edges when
/// the page already does.
pub fn locked_gutter(page_gutter: &str) -> &'static str {
    let keeps_both_edges = page_gutter.contains(BOTH_EDGES);
    if keeps_both_edges {
        return STABLE_BOTH_EDGES;
    }
    STABLE
}

/// The length the lock gives the body along one axis: the viewport's
/// `full` length (`100dvh` or `100vw`), less the body's margins and the
/// scrollbar on that axis, in pixels.
pub fn locked_length(full: &str, margins: f64, scrollbar: f64) -> String {
    let taken = margins + scrollbar;
    let takes_nothing = taken == 0.0;
    if takes_nothing {
        return full.to_string();
    }
    format!("calc({full} - {taken}px)")
}
