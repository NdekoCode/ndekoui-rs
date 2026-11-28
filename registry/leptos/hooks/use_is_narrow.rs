//! Whether an element is narrower than a breakpoint in rem, for what CSS
//! container variants cannot do: mount one copy of a panel, or make the
//! page behind an open sheet inert. False until the element first resizes.
//! The hook ships in `ndekoui-leptos`.
//!
//! ```ignore
//! use crate::components::hooks::use_is_narrow::use_is_narrow;
//!
//! let shell = NodeRef::<Div>::new();
//! let is_narrow = use_is_narrow(shell, 48.0);
//! view! { <div node_ref=shell>{children()}</div> }
//! ```

#[allow(unused_imports, reason = "a project may not use it yet")]
pub use ndekoui_leptos::is_narrow::use_is_narrow;
