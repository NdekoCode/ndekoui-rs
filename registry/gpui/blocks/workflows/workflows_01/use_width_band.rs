use ndekoui_gpui::motion::{MeasuredElement, use_measured_size};
use ndekoui_gpui::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WidthBand {
    Phone,
    Compact,
    Wide,
}

const PHONE_BELOW: f64 = 640.0;

const WIDE_FROM: f64 = 1100.0;

fn band_of(width: f64) -> WidthBand {
    if width < PHONE_BELOW {
        return WidthBand::Phone;
    }
    if width < WIDE_FROM {
        return WidthBand::Compact;
    }
    WidthBand::Wide
}

#[track_caller]
pub fn use_width_band(
    window: &mut Window,
    cx: &mut App,
) -> (MeasuredElement, Memo<Option<WidthBand>>) {
    let row = use_measured_size(window, cx);
    let band = use_memo(window, cx, {
        let row = row.clone();
        move || {
            let size = row.size()?;
            let band = band_of(size.width);
            Some(band)
        }
    });
    (row, band)
}
