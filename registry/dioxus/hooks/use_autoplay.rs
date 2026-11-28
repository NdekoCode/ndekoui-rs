//! Plays a piece's own demonstration while it is on screen: each step calls
//! a handler a person would trigger. The first press or key inside the
//! piece ends it for good, and it holds its place off screen, in a hidden
//! tab and under a closed gate. The hook ships in `ndekoui-dioxus`.
//!
//! ```ignore
//! use crate::components::hooks::use_autoplay::{
//!     AutoplayOptions, TypingOptions, typing_steps, use_autoplay,
//! };
//!
//! let steps = typing_steps("Plan a trip", write, TypingOptions::default());
//! let autoplay = use_autoplay(steps, AutoplayOptions::new().loop_after(3000.0));
//! rsx! {
//!     div {
//!         "data-ndekoui-autoplay": autoplay.mark(),
//!         onmounted: move |event| autoplay.on_mounted(event),
//!     }
//! }
//! ```

#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_dioxus::autoplay::{
    Autoplay, AutoplayGateContext, AutoplayOptions, AutoplayStep, TypingOptions, typing_steps,
    use_autoplay,
};
