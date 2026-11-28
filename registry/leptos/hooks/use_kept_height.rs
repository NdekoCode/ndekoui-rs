//! Keeps a looping piece's box at the tallest height it reached at its
//! current width, so what sits under it stays in place while its states
//! come and go. A change of width starts the measure again. The hook ships
//! in `ndekoui-leptos`.
//!
//! ```ignore
//! use crate::components::hooks::use_kept_height::use_kept_height;
//!
//! let box_ref = NodeRef::<Div>::new();
//! use_kept_height(box_ref);
//! view! { <div node_ref=box_ref>{children()}</div> }
//! ```

#[allow(unused_imports, reason = "a project may not use it yet")]
pub use ndekoui_leptos::kept_height::use_kept_height;
