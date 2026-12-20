pub const PRESS_MS: u64 = 200;

pub const PRESS_LEAD_MS: u64 = 130;

pub const PRESSED_SOLID: &str = "scale-[0.94] bg-primary/85";

pub const PRESSED_QUIET: &str =
    "scale-[0.94] bg-foreground/[0.07] text-foreground dark:bg-foreground/[0.1]";

pub fn pressed_solid_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return PRESSED_SOLID;
    }
    ""
}

pub fn pressed_quiet_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return PRESSED_QUIET;
    }
    ""
}

pub fn prefixes_of(text: &str) -> Vec<String> {
    let mut typed = String::new();
    let mut prefixes = Vec::new();
    for character in text.chars() {
        typed.push(character);
        prefixes.push(typed.clone());
    }
    prefixes
}

pub fn key_delay_of(index: usize, start_after: u64, character_ms: u64) -> u64 {
    if index == 0 {
        return start_after;
    }
    character_ms
}

pub fn hold() {}

pub fn hidden_if(is_demonstrating: bool) -> Option<bool> {
    if is_demonstrating {
        return Some(true);
    }
    None
}

pub fn spoken_unless(is_demonstrating: bool, message: &str) -> &str {
    if is_demonstrating {
        return "";
    }
    message
}
