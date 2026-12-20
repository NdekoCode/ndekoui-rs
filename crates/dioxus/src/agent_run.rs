pub use ndekoui_core::agent_run::*;

use crate::time::now_ms;

pub fn create_run_store(initial: RunSnapshot) -> RunStore {
    RunStore::new(initial, now_ms)
}
