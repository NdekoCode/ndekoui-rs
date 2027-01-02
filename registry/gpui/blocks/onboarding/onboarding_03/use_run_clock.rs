use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;
use ndekoui_gpui::visibility::use_document_visible;

use super::run::{Run, TICK_DELAYS_MS, is_run_done};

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

fn keep_left(saved: &mut Option<Pending>) {
    let Some(pending) = saved else {
        return;
    };
    let spent = now_ms() - pending.scheduled_at;
    let spent = spent.max(0.0) as u64;
    pending.remaining = pending.remaining.saturating_sub(spent);
}

fn keep_left_in(pending: CopyValue<Option<Pending>>) {
    let Ok(mut saved) = pending.try_write() else {
        return;
    };
    keep_left(&mut saved);
}

#[track_caller]
pub fn use_run_clock(
    window: &mut Window,
    cx: &mut App,
    run: Memo<Option<Run>>,
    is_on_screen: Memo<bool>,
    on_tick: impl Fn() + Clone + 'static,
) {
    let is_visible = use_document_visible(window, cx);
    let pending = use_hook(window, cx, || CopyValue::new(None::<Pending>));
    let wait = use_memo(window, cx, move || wait_of(&run.read()));
    use_cleanup_effect(window, cx, move || {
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
        let tick = {
            let pending = pending.clone();
            move || {
                pending.set(None);
                on_tick();
            }
        };
        let timer = start_timeout(tick, remaining);
        on_cleanup({
            let pending = pending.clone();
            move || {
                timer.clear();
                keep_left_in(pending);
            }
        });
    });
}
