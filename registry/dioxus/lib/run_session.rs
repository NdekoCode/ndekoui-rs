//! An agent run played as a session: each step's events land together,
//! the way a backend sends them in one message, and the resting state
//! spreads their times the way the script does. The code ships in
//! `ndekoui-dioxus`.
//!
//! ```ignore
//! use crate::components::lib::run_session::{RunStep, batch, reduce_batch, resting_of};
//!
//! let script: Vec<RunStep> = vec![batch(300.0, vec![RunEvent::RunStarted { title: None }])];
//! let resting = resting_of(initial.clone(), &script, apply_batch_at);
//! let config = SessionConfig::new(reduce_batch, initial, resting, script, 4000.0);
//! ```

#[allow(unused_imports, reason = "a project uses only some of them")]
pub use ndekoui_dioxus::run_session::{
    RESTING_EPOCH_MS, RunBatch, RunStep, apply_batch_at, batch, batch_of, reduce_batch, resting_of,
};
