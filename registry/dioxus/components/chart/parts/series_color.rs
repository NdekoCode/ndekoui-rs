use crate::components::lib::agent_run::{SeriesSlot, series_color_of};

pub fn mark_color_of(slot: SeriesSlot, series_count: usize) -> &'static str {
    if series_count == 1 {
        return "var(--primary)";
    }
    series_color_of(slot)
}
