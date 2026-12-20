//! How many events of a month cell fit its measured height.

use super::constants::{EVENT_GAP, EVENT_HEIGHT};

/// How many events of a cell fit its measured height, keeping a row for
/// the "more" button when some are left out. None measured, none shown.
pub fn visible_count_of(content_height: Option<f64>, total_events: usize) -> usize {
    let Some(content_height) = content_height else {
        return 0;
    };
    if content_height == 0.0 {
        return total_events;
    }
    let row_height = (EVENT_HEIGHT + EVENT_GAP) as f64;
    let max_events = (content_height / row_height).floor() as usize;
    if total_events <= max_events {
        return total_events;
    }
    max_events.saturating_sub(1)
}
