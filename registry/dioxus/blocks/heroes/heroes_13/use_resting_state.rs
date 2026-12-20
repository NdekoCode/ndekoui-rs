use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};

/// A demonstration that will not play, because of reduced motion or because
/// a person took over, ends on the state that shows best what it does. The
/// state is applied from a timer, as the session hook does, so the first
/// render still matches the server.
pub fn use_resting_state<State>(
    is_resting: ReadSignal<bool>,
    resting_state: State,
    state: Signal<State>,
) where
    State: Clone + 'static,
{
    use_cleanup_effect(move || {
        if !is_resting() {
            return;
        }
        let resting = resting_state.clone();
        let mut target = state;
        let timer = start_timeout(move || target.set(resting), 0);
        on_cleanup(move || timer.clear());
    });
}
