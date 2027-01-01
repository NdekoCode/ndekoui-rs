#![allow(dead_code, reason = "a project uses only some of them")]

use gpui::Hsla;
use ndekoui_gpui::theme::theme;

#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_gpui::agent_run::*;

pub fn series_color_of(slot: SeriesSlot) -> Hsla {
    let theme = theme();
    match slot {
        SeriesSlot::One => theme.series_1,
        SeriesSlot::Two => theme.series_2,
        SeriesSlot::Three => theme.series_3,
        SeriesSlot::Four => theme.series_4,
        SeriesSlot::Five => theme.series_5,
    }
}
