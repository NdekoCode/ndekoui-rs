//! A voice's loudness drawn from a few waves, for bars that look like
//! someone speaking, and a steady number for an index, so drawn shapes never
//! flicker between renders. The math ships in `ndekoui-dioxus`.
//!
//! ```ignore
//! use crate::components::lib::speech_envelope::{noise_at, speech_level_at};
//!
//! let level = speech_level_at(elapsed_ms, 0.0);
//! let jitter = noise_at(3.0, 0.0);
//! ```

#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_dioxus::speech_envelope::{noise_at, speech_level_at};
