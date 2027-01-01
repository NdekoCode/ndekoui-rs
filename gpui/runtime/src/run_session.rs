use ndekoui_core::agent_run::RunSnapshot;
pub use ndekoui_core::run_session::*;

use crate::time::now_ms;

pub fn reduce_batch(run: &RunSnapshot, action: &RunBatch) -> RunSnapshot {
    let now = now_ms();
    apply_batch_at(run, action, now)
}
