use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::time::now_ms;
use ndekoui_dioxus::visibility::use_document_visible;

use super::run::{Run, TICK_DELAYS_MS, is_run_done};

/// A run and the moment it waits for: a new run or a new moment starts a
/// new wait.
#[derive(Clone, Copy, PartialEq)]
struct Wait {
    started_at: f64,
    tick: usize,
    delay: u64,
}

#[derive(Clone, Copy)]
struct Pending {
    wait: Wait,
    remaining: u64,
    scheduled_at: f64,
}

/// The wait of a run that still has moments left.
fn wait_of(run: &Option<Run>) -> Option<Wait> {
    let run = run.as_ref()?;
    if is_run_done(run) {
        return None;
    }
    let delay = TICK_DELAYS_MS.get(run.tick);
    Some(Wait {
        started_at: run.started_at,
        tick: run.tick,
        delay: delay.copied().unwrap_or_default(),
    })
}

fn remaining_of(saved: Option<Pending>, wait: Wait) -> u64 {
    let Some(saved) = saved else {
        return wait.delay;
    };
    if saved.wait != wait {
        return wait.delay;
    }
    saved.remaining
}

/// What is left of a wait once the clock stops.
fn keep_left(saved: &mut Option<Pending>) {
    let Some(pending) = saved else {
        return;
    };
    let spent = now_ms() - pending.scheduled_at;
    let spent = spent.max(0.0) as u64;
    pending.remaining = pending.remaining.saturating_sub(spent);
}

fn keep_left_in(mut pending: CopyValue<Option<Pending>>) {
    let Ok(mut saved) = pending.try_write() else {
        return;
    };
    keep_left(&mut saved);
}

/// Plays a first run one moment at a time, for the demonstration and for a
/// person alike: it asks for the next moment once the one before had its
/// time. Off screen and in a hidden tab it keeps what was left of the wait,
/// so a run never moves while nobody looks.
pub fn use_run_clock(
    run: Memo<Option<Run>>,
    is_on_screen: Memo<bool>,
    on_tick: impl Fn() + Clone + 'static,
) {
    let is_visible = use_document_visible();
    let mut pending = use_hook(|| CopyValue::new(None::<Pending>));
    let wait = use_memo(move || wait_of(&run.read()));
    use_cleanup_effect(move || {
        let is_shown = is_on_screen();
        let is_seen = is_visible();
        let Some(current) = wait() else {
            return;
        };
        let is_playing = is_shown && is_seen;
        if !is_playing {
            return;
        }
        let remaining = remaining_of(pending.cloned(), current);
        let scheduled_at = now_ms();
        pending.set(Some(Pending {
            wait: current,
            remaining,
            scheduled_at,
        }));
        let on_tick = on_tick.clone();
        let tick = move || {
            pending.set(None);
            on_tick();
        };
        let timer = start_timeout(tick, remaining);
        on_cleanup(move || {
            timer.clear();
            keep_left_in(pending);
        });
    });
}
