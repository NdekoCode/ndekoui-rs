//! What the keys and the platform mean to the search, as
//! `app/_site/site-search/search-shortcuts.ts` reads them.

use super::search_kinds::{SEARCH_TABS, SearchTab};

const APPLE_DEVICES: [&str; 4] = ["mac", "iphone", "ipad", "ipod"];

const DIGIT_CODE_PREFIX: &str = "Digit";

const TAB_KEY: &str = "Tab";

/// The shortcut that opens the search, as the visitor's keyboard writes it.
pub fn shortcut_label_of(user_agent: &str) -> &'static str {
    let user_agent = user_agent.to_lowercase();
    let is_apple_device = APPLE_DEVICES
        .iter()
        .any(|device| user_agent.contains(device));
    if is_apple_device {
        return "⌘K";
    }
    "Ctrl K"
}

/// A key pressed in the open search.
pub struct KeyPress {
    pub key: String,
    /// The physical key, such as `Digit1`.
    pub code: String,
    pub shift: bool,
    pub alt: bool,
    pub ctrl: bool,
    pub meta: bool,
}

fn next_tab_of(current: SearchTab, goes_back: bool) -> SearchTab {
    let count = SEARCH_TABS.len();
    let position = SEARCH_TABS.iter().position(|tab| *tab == current);
    let index = position.unwrap_or_default();
    let mut step = 1;
    if goes_back {
        step = count - 1;
    }
    let shifted = index + step;
    let next_index = shifted % count;
    SEARCH_TABS[next_index]
}

fn numbered_tab_of(press: &KeyPress) -> Option<SearchTab> {
    let has_other_modifier = press.meta || press.alt;
    let is_control_only = press.ctrl && !has_other_modifier;
    if !is_control_only {
        return None;
    }
    let digit = press.code.strip_prefix(DIGIT_CODE_PREFIX)?;
    let number = digit.parse::<usize>().ok()?;
    let index = number.checked_sub(1)?;
    SEARCH_TABS.get(index).copied()
}

/// The tab a key leads to: Tab and Shift+Tab go through the tabs, and Ctrl
/// with a number jumps to one.
pub fn tab_from_key(press: &KeyPress, current: SearchTab) -> Option<SearchTab> {
    let has_command = press.ctrl || press.meta;
    let has_modifier = press.alt || has_command;
    let is_tab_key = press.key == TAB_KEY;
    let is_tab_switch = is_tab_key && !has_modifier;
    if is_tab_switch {
        let tab = next_tab_of(current, press.shift);
        return Some(tab);
    }
    numbered_tab_of(press)
}
