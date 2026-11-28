//! An agent run played as a session, as ndekoui's `run-session`: the
//! events of a step land together, the way a backend sends them in one
//! message, stamped with the page's clock when they land.

use ndekoui_core::agent_run::RunSnapshot;
pub use ndekoui_core::run_session::*;

use crate::time::now_ms;

/// The run once every event of `action` landed, stamped now, as a backend
/// would stream it: the reducer of a run's session.
pub fn reduce_batch(run: &RunSnapshot, action: &RunBatch) -> RunSnapshot {
    let now = now_ms();
    apply_batch_at(run, action, now)
}
