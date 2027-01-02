use ndekoui_gpui::effect::{Timer, start_timeout};
use ndekoui_gpui::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneFrame<State> {
    pub state: State,
    pub hold_ms: u64,
}

fn next_index_of(index: usize, count: usize) -> usize {
    let next = index + 1;
    next % count
}

fn timer_key_of(is_playing: bool, shown_index: usize) -> Option<usize> {
    if !is_playing {
        return None;
    }
    Some(shown_index)
}

#[track_caller]
pub fn use_scene_frames<State: Clone>(
    window: &mut Window,
    cx: &mut App,
    frames: &[SceneFrame<State>],
    is_playing: bool,
    is_still: bool,
) -> State {
    let index = use_signal(window, cx, || 0_usize);
    let timer_key = use_hook(window, cx, || CopyValue::new(None::<usize>));
    let timer = use_hook(window, cx, || CopyValue::new(None::<Timer>));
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
            let next = {
                let shown_index = shown_index.clone();
                move || index.set(next_index_of(shown_index, frame_count))
            };
            let started = start_timeout(next, hold_ms);
            timer.set(Some(started));
        }
    }
    if is_still {
        return frames[0].state.clone();
    }
    frames[shown_index].state.clone()
}
