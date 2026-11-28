//! Plays a piece's own demonstration while it is on screen: each step calls
//! a handler a person would trigger. The first press or key inside the
//! piece ends it for good, and it holds its place off screen, in a hidden
//! tab and under a closed gate. The hook ships in `ndekoui-leptos`.
//!
//! ```ignore
//! use crate::components::hooks::use_autoplay::{
//!     Autoplay, AutoplayOptions, TypingOptions, typing_steps, use_autoplay,
//! };
//!
//! let steps = typing_steps("Plan a trip", write, TypingOptions::default());
//! let Autoplay { node_ref, is_autoplaying, .. } =
//!     use_autoplay::<Div>(steps, AutoplayOptions::new().loop_after(3000.0));
//! view! { <div node_ref=node_ref>...</div> }
//! ```

#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_leptos::autoplay::{
    Autoplay, AutoplayGateContext, AutoplayOptions, AutoplayStep, TypingOptions, typing_steps,
    use_autoplay,
};
