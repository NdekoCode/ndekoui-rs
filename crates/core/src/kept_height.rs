//! The height a looping piece keeps, as ndekoui's `useKeptHeight`.
//!
//! A piece that plays in a loop grows and shrinks as its states come and
//! go, and what sits under it on the page would move with every round. The
//! box keeps the tallest height it reached at its current width, so it can
//! only grow, once. A change of width starts the measure again.
//!
//! Each flavour reads the box when it resizes and asks [`KeptHeight`]:
//!
//! ```
//! use ndekoui_core::kept_height::KeptHeight;
//!
//! let mut kept = KeptHeight::new(320.0);
//! // On each resize, first the width: a new one clears the kept height.
//! let should_clear = kept.read_width(320.0);
//! assert!(!should_clear);
//! // Then the height, read once the minimum height is cleared.
//! assert_eq!(kept.read_height(120.0), Some(120.0));
//! assert_eq!(kept.read_height(80.0), None);
//! ```

/// What a box remembers between two resizes: the width it was measured
/// at, and the tallest height it reached there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeptHeight {
    measured_width: f64,
    tallest: f64,
}

impl KeptHeight {
    /// A box first measured at `width`, that has kept no height yet.
    pub fn new(width: f64) -> Self {
        Self {
            measured_width: width,
            tallest: 0.0,
        }
    }

    /// Reads the box's width on a resize. True when the width changed:
    /// the box then forgets its tallest height, and the caller clears the
    /// minimum height before it reads the height.
    pub fn read_width(&mut self, width: f64) -> bool {
        let has_new_width = width != self.measured_width;
        if !has_new_width {
            return false;
        }
        self.measured_width = width;
        self.tallest = 0.0;
        true
    }

    /// Reads the box's height on a resize: the minimum height to set when
    /// it is the tallest yet, else `None`.
    pub fn read_height(&mut self, height: f64) -> Option<f64> {
        let is_taller = height > self.tallest;
        if !is_taller {
            return None;
        }
        self.tallest = height;
        Some(height)
    }

    /// The tallest height the box reached at its current width.
    pub fn tallest(&self) -> f64 {
        self.tallest
    }
}

/// The minimum height a box keeps, as its `min-height` style: `120px`.
pub fn min_height_of(height: f64) -> String {
    format!("{height}px")
}
