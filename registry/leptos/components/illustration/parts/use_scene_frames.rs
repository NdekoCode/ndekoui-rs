use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;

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

/// Steps through `frames` in a loop while `is_playing`, each one held for
/// its own time. Under reduced motion the scene rests on the first frame.
pub fn use_scene_frames<State>(
    frames: Vec<SceneFrame<State>>,
    is_playing: Signal<bool>,
    is_still: Signal<bool>,
) -> Signal<State>
where
    State: Clone + Send + Sync + 'static,
{
    let index = RwSignal::new(0_usize);
    let frame_count = frames.len();
    let frames = StoredValue::new(frames);
    let shown_index = move || {
        let current = index.get();
        current % frame_count
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let shown = shown_index();
        if !is_playing.get() {
            return;
        }
        let hold_ms = frames.with_value(|frames| frames[shown].hold_ms);
        let next = move || index.set(next_index_of(shown, frame_count));
        let timer = start_timeout(next, hold_ms);
        on_cleanup(move || timer.clear());
    });
    Signal::derive(move || {
        let is_resting = is_still.get();
        if is_resting {
            return frames.with_value(|frames| frames[0].state.clone());
        }
        let shown = shown_index();
        frames.with_value(|frames| frames[shown].state.clone())
    })
}
