/// A stagger belongs to an entrance. On the way out everything leaves
/// together, so the delay only holds while its element is shown.
pub fn delay_while(is_shown: bool, delay_ms: u64) -> String {
    if is_shown {
        return format!("transition-delay:{delay_ms}ms");
    }
    "transition-delay:0ms".to_string()
}
