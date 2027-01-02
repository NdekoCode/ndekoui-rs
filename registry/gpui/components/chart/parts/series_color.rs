use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::{SeriesSlot, series_color_of};

pub fn mark_color_of(slot: SeriesSlot, series_count: usize) -> Hsla {
    if series_count == 1 {
        return theme().primary;
    }
    series_color_of(slot)
}
