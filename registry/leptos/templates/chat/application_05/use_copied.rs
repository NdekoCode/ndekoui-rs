use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::clipboard::write_text;

use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyStatus {
    Idle,
    Copied,
    Failed,
}

const RESET_AFTER_MS: u64 = 1600;

#[derive(Clone, Copy)]
pub struct Copied {
    pub status: RwSignal<CopyStatus>,
    timer: Timeouts,
}

impl Copied {
    pub fn copy(&self, text: String) {
        let copied = *self;
        spawn_local(async move {
            let is_written = write_text(&text).await;
            if !is_written {
                copied.show_for(CopyStatus::Failed);
                return;
            }
            copied.show_for(CopyStatus::Copied);
        });
    }

    fn show_for(&self, next_status: CopyStatus) {
        self.timer.clear_all();
        let status = self.status;
        status.try_set(next_status);
        self.timer
            .schedule(move || status.set(CopyStatus::Idle), RESET_AFTER_MS);
    }
}

pub fn use_copied() -> Copied {
    let status = RwSignal::new(CopyStatus::Idle);
    let timer = use_timeouts();
    Copied { status, timer }
}
