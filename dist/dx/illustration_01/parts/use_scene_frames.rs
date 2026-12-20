use dioxus::prelude::*;
use ndekoui_dioxus::effect::{Timer, start_timeout};

/// One state of a scene and how long it holds before the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneFrame<State> {
    pub state: State,
    pub hold_ms: u64,
}

fn next_index_of(index: usize, count: usize) -> usize {
    let next = index + 1;
    next % count
}

/// The frame the hold timer runs for: none while the scene holds still.
fn timer_key_of(is_playing: bool, shown_index: usize) -> Option<usize> {
    if !is_playing {
        return None;
    }
    Some(shown_index)
}

/// Steps through `frames` in a loop while `is_playing`, each one held for
/// its own time. Under reduced motion the scene rests on the first frame.
pub fn use_scene_frames<State: Clone>(
    frames: &[SceneFrame<State>],
    is_playing: bool,
    is_still: bool,
) -> State {
    let mut index = use_signal(|| 0_usize);
    let mut timer_key = use_hook(|| CopyValue::new(None::<usize>));
    let mut timer = use_hook(|| CopyValue::new(None::<Timer>));
    let frame_count = frames.len();
    let current = index();
    let shown_index = current % frame_count;
    let key = timer_key_of(is_playing, shown_index);
    let has_new_key = *timer_key.peek() != key;
    if has_new_key {
        let stopped = timer.write().take();
        if let Some(stopped) = stopped {
            stopped.clear();
        }
        timer_key.set(key);
        if key.is_some() {
            let hold_ms = frames[shown_index].hold_ms;
            let next = move || index.set(next_index_of(shown_index, frame_count));
            let started = start_timeout(next, hold_ms);
            timer.set(Some(started));
        }
    }
    if is_still {
        return frames[0].state.clone();
    }
    frames[shown_index].state.clone()
}
