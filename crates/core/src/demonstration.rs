//! What a piece's own demonstration shares, as ndekoui's `demonstration`
//! lib: how long a press shows, the classes of a pressed control, the text
//! a field holds after each key, and what a demonstration keeps from
//! assistive technology.

/// How long a control stays down when a demonstration presses it, in
/// milliseconds.
pub const PRESS_MS: u64 = 200;

/// A finger goes down before the click lands: a step that presses a
/// control is followed by its action this long after, in milliseconds.
pub const PRESS_LEAD_MS: u64 = 130;

/// A demonstration presses deeper than a finger does, so the press reads
/// from across the page: the classes of a pressed solid control.
pub const PRESSED_SOLID: &str = "scale-[0.94] bg-primary/85";

/// The classes of a pressed quiet control, such as a ghost button.
pub const PRESSED_QUIET: &str =
    "scale-[0.94] bg-foreground/[0.07] text-foreground dark:bg-foreground/[0.1]";

/// The classes a solid control takes while a demonstration presses it,
/// empty at rest so `cn` drops them.
pub fn pressed_solid_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return PRESSED_SOLID;
    }
    ""
}

/// The classes a quiet control takes while a demonstration presses it,
/// empty at rest so `cn` drops them.
pub fn pressed_quiet_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return PRESSED_QUIET;
    }
    ""
}

/// What a field holds after each key of a text typed into it: h, ha, hal.
/// A key is a whole character, as `Array.from` splits a string.
pub fn prefixes_of(text: &str) -> Vec<String> {
    let mut typed = String::new();
    let mut prefixes = Vec::new();
    for character in text.chars() {
        typed.push(character);
        prefixes.push(typed.clone());
    }
    prefixes
}

/// The wait before the key at `index` of a typed text: `start_after`
/// before the first one, `character_ms` before each other.
pub fn key_delay_of(index: usize, start_after: u64, character_ms: u64) -> u64 {
    if index == 0 {
        return start_after;
    }
    character_ms
}

/// A step that only waits, so a round ends once the piece has finished on
/// its own.
pub fn hold() {}

/// `aria-hidden` for a status a demonstration shows without saying it.
pub fn hidden_if(is_demonstrating: bool) -> Option<bool> {
    if is_demonstrating {
        return Some(true);
    }
    None
}

/// A demonstration is not read aloud: the live region speaks once a person
/// takes over. The message for the live region, empty while demonstrating.
pub fn spoken_unless(is_demonstrating: bool, message: &str) -> &str {
    if is_demonstrating {
        return "";
    }
    message
}
