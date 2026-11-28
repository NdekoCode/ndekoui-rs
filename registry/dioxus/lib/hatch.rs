//! A hatched fill: thin diagonal stripes of a color, for a share that is
//! planned or held rather than spent. The code ships in `ndekoui-dioxus`.
//!
//! ```ignore
//! use crate::components::lib::hatch::{HATCH_STRENGTH, hatch_of};
//!
//! let background = hatch_of("var(--primary)", HATCH_STRENGTH);
//! ```

#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_dioxus::hatch::{HATCH_STRENGTH, hatch_of};
