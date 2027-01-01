pub const DECIDE_AFTER_MS: f64 = 2500.0;

pub fn pressed_id_of(pressed: Option<&str>, key: &str, id: &str) -> Option<String> {
    if pressed == Some(key) {
        return Some(id.to_string());
    }
    None
}
