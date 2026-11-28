//! Keeps a looping piece's box at the tallest height it reached at its
//! current width, so what sits under it stays in place while its states
//! come and go. A change of width starts the measure again. The hook ships
//! in `ndekoui-dioxus`.
//!
//! ```ignore
//! use crate::components::hooks::use_kept_height::use_kept_height;
//!
//! let kept = use_kept_height();
//! rsx! {
//!     div {
//!         "data-ndekoui-kept-height": kept.mark(),
//!         onmounted: move |event| kept.on_mounted(event),
//!         {children}
//!     }
//! }
//! ```

#[allow(unused_imports, reason = "a project may not use it yet")]
pub use ndekoui_dioxus::kept_height::{KeptBox, use_kept_height};
