//! Whether an element is narrower than a breakpoint in rem, for what CSS
//! container variants cannot do: mount one copy of a panel, or make the
//! page behind an open sheet inert. False until the element first resizes.
//! The hook ships in `ndekoui-dioxus`.
//!
//! ```ignore
//! use crate::components::hooks::use_is_narrow::use_is_narrow;
//!
//! let shell = use_is_narrow(48.0);
//! rsx! {
//!     div {
//!         "data-ndekoui-narrow": shell.mark(),
//!         onmounted: move |event| shell.on_mounted(event),
//!         {children}
//!     }
//! }
//! ```

#[allow(unused_imports, reason = "a project may not use it yet")]
pub use ndekoui_dioxus::is_narrow::{NarrowBox, use_is_narrow};
