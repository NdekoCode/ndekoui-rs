//! Whether an element is narrower than a breakpoint, as ndekoui's
//! `useIsNarrow`.
//!
//! The layout folds with container variants in CSS. A block also needs to
//! know it in code, for what CSS cannot do: mount one copy of a panel, or
//! make the page behind an open sheet inert. Each flavour reads the
//! element's content width when it resizes, and the root font size, and
//! asks [`is_narrow_at`]:
//!
//! ```
//! use ndekoui_core::is_narrow::is_narrow_at;
//!
//! // A 48rem breakpoint at a 16px root font is 768px.
//! assert!(is_narrow_at(767.5, 48.0, 16.0));
//! assert!(!is_narrow_at(768.0, 48.0, 16.0));
//! ```

/// The width, in pixels, of `rem` at a root font size of `root_font_size`
/// pixels.
pub fn pixels_of(rem: f64, root_font_size: f64) -> f64 {
    rem * root_font_size
}

/// True when a content box `width` pixels wide is below the breakpoint of
/// `breakpoint_rem`, at a root font size of `root_font_size` pixels. A box
/// exactly at the breakpoint is not narrow, as in React.
pub fn is_narrow_at(width: f64, breakpoint_rem: f64, root_font_size: f64) -> bool {
    let breakpoint = pixels_of(breakpoint_rem, root_font_size);
    width < breakpoint
}
