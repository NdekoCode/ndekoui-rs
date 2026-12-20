const STABLE: &str = "stable";
const STABLE_BOTH_EDGES: &str = "stable both-edges";
const BOTH_EDGES: &str = "both-edges";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrollLockCount {
    holders: u32,
    is_locked: bool,
}

impl ScrollLockCount {
    pub const fn new() -> Self {
        Self {
            holders: 0,
            is_locked: false,
        }
    }

    pub fn acquire(&mut self) -> bool {
        self.holders += 1;
        let is_first = self.holders == 1;
        is_first && !self.is_locked
    }

    pub fn release(&mut self) -> bool {
        self.holders = self.holders.saturating_sub(1);
        let is_last = self.holders == 0;
        is_last && self.is_locked
    }

    pub fn should_lock(self) -> bool {
        let is_held = self.holders > 0;
        is_held && !self.is_locked
    }

    pub fn locked(&mut self) {
        self.is_locked = true;
    }

    pub fn should_unlock(self) -> bool {
        let is_free = self.holders == 0;
        is_free && self.is_locked
    }

    pub fn unlocked(&mut self) {
        self.is_locked = false;
    }
}

pub fn locked_gutter(page_gutter: &str) -> &'static str {
    let keeps_both_edges = page_gutter.contains(BOTH_EDGES);
    if keeps_both_edges {
        return STABLE_BOTH_EDGES;
    }
    STABLE
}

pub fn locked_length(full: &str, margins: f64, scrollbar: f64) -> String {
    let taken = margins + scrollbar;
    let takes_nothing = taken == 0.0;
    if takes_nothing {
        return full.to_string();
    }
    format!("calc({full} - {taken}px)")
}
