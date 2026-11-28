//! A media player's clock: the time shown, 1:04, and the same time read
//! aloud, 1 minute 4 seconds. The code ships in `ndekoui-dioxus`.
//!
//! ```ignore
//! use crate::components::lib::media_clock::{format_clock, spoken_clock_of};
//!
//! let shown = format_clock(64_000.0);
//! let spoken = spoken_clock_of(64_000.0);
//! ```

#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_dioxus::media_clock::{format_clock, spoken_clock_of};
