//! Measuring an element's border box as it changes, as ndekoui's
//! `AnimatedSize` reads its content with a `ResizeObserver`. Dioxus observes
//! an element that has an `onresize` handler, on web, desktop and mobile.
//!
//! ```ignore
//! let content = use_measured_size();
//! let size = content.size();
//! let style = size_style(SizeAxis::Height, size, &transition);
//! rsx! {
//!     div { class: "overflow-hidden", style: "{style}",
//!         div { onresize: move |event| content.measure(event), {children} }
//!     }
//! }
//! ```

use dioxus::prelude::*;
use ndekoui_core::motion::MeasuredSize;

/// An element measured as its size changes: give `measure` its `onresize`
/// events, then read `size()`.
#[derive(Clone, Copy, PartialEq)]
pub struct MeasuredElement {
    size: Signal<Option<MeasuredSize>>,
}

impl MeasuredElement {
    /// The element's border box, followed as it changes. It is `None` until
    /// the element is in the page and measured, so the server render and
    /// the hydration have none.
    pub fn size(&self) -> Option<MeasuredSize> {
        let size = self.size;
        size()
    }

    /// Reads the border box an `onresize` event reports. An event that
    /// cannot read it keeps the last size.
    pub fn measure(&self, event: ResizeEvent) {
        let measured = border_box_of(&event);
        let Some(measured) = measured else {
            return;
        };
        let mut size = self.size;
        size.set(Some(measured));
    }
}

/// Measures the element whose `onresize` handler calls `measure`, as
/// ndekoui's `useMeasuredSize` does: each time its border box changes,
/// from its first layout on.
pub fn use_measured_size() -> MeasuredElement {
    let size = use_signal(|| None);
    MeasuredElement { size }
}

/// The border box an event reports, as ndekoui reads it: the inline size
/// as the width and the block size as the height.
fn border_box_of(event: &ResizeEvent) -> Option<MeasuredSize> {
    let border_box = event.get_border_box_size().ok()?;
    let measured = MeasuredSize {
        width: border_box.width,
        height: border_box.height,
    };
    Some(measured)
}
