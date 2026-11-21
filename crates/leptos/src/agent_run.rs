//! The agent run every AI view reads, from `ndekoui_core::agent_run`, and
//! `create_run_store`, whose store stamps each event with the page's clock.

pub use ndekoui_core::agent_run::*;

use crate::time::now_ms;

/// `createRunStore`: a store that starts at `initial` and stamps each event
/// with the page's clock.
pub fn create_run_store(initial: RunSnapshot) -> RunStore {
    RunStore::new(initial, now_ms)
}
