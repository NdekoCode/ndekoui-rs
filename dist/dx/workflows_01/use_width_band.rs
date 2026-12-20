use dioxus::prelude::*;
use ndekoui_dioxus::motion::{MeasuredElement, use_measured_size};

/// How wide the builder itself is, whatever the window: a phone gets the flow from top to bottom
/// and the inspector as a sheet, a compact width keeps the flow from top to bottom beside the
/// inspector, a wide one lays the flow from left to right.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WidthBand {
    Phone,
    Compact,
    Wide,
}

/// Widths in pixels, as React reads the element's content box: the row has no padding nor border,
/// so its border box is the same.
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

/// None until the element has been measured, so nothing is laid out for the wrong width first.
/// Give `measure` of the element it gives the row's `onresize` events.
pub fn use_width_band() -> (MeasuredElement, Memo<Option<WidthBand>>) {
    let row = use_measured_size();
    let band = use_memo(move || {
        let size = row.size()?;
        let band = band_of(size.width);
        Some(band)
    });
    (row, band)
}
