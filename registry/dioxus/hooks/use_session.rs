//! Plays a scripted session into a reducer while the block is on screen.
//! The agent's part always plays; the person's part is demonstrated until
//! the first press or key inside the block, then waits for the person.
//! Under reduced motion the block shows its resting state. The hook ships
//! in `ndekoui-dioxus`.
//!
//! ```ignore
//! use crate::components::hooks::use_session::{
//!     SessionConfig, SessionStep, StepBy, use_session,
//! };
//!
//! let config = SessionConfig::new(reduce, initial(), resting(), script(), 4000.0);
//! let session = use_session(config);
//! let state = session.state();
//! rsx! {
//!     div {
//!         "data-ndekoui-autoplay": session.mark(),
//!         onmounted: move |event| session.on_mounted(event),
//!     }
//! }
//! ```

#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_dioxus::session::{
    PRESS_LEAD_MS, Session, SessionConfig, SessionStep, StepBy, use_session,
};
