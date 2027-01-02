use ndekoui_gpui::prelude::*;

pub fn delay_while(is_shown: bool, delay_ms: u64) -> Look {
    if is_shown {
        return Look::new().transition_delay(delay_ms as u64);
    }
    Look::new().transition_delay(0)
}
