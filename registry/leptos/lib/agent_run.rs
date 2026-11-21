//! The agent run every AI view draws: its agents, plan, tool calls,
//! approvals and usage, the events a backend streams, the store that
//! applies them, and the formats of durations, token counts and costs. The
//! model ships in `ndekoui-leptos`.
//!
//! ```ignore
//! use crate::components::lib::agent_run::{RunEvent, RunSnapshot, create_run_store};
//!
//! let store = create_run_store(RunSnapshot::default());
//! store.dispatch(RunEvent::RunStarted { title: None });
//! ```

#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_leptos::agent_run::*;
