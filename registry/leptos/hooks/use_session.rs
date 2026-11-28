//! Plays a scripted session into a reducer while the block is on screen.
//! The agent's part always plays; the person's part is demonstrated until
//! the first press or key inside the block, then waits for the person.
//! Under reduced motion the block shows its resting state. The hook ships
//! in `ndekoui-leptos`.
//!
//! ```ignore
//! use crate::components::hooks::use_session::{
//!     Session, SessionConfig, SessionStep, StepBy, use_session,
//! };
//!
//! let config = SessionConfig::new(reduce, initial(), resting(), script(), 4000.0);
//! let Session { node_ref, state, act, pressed, .. } = use_session::<Div, _, _>(config);
//! view! { <div node_ref=node_ref>...</div> }
//! ```

#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_leptos::session::{
    PRESS_LEAD_MS, Session, SessionConfig, SessionStep, StepBy, use_session,
};
