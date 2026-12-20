use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;

/// A demonstration that will not play, because of reduced motion or because
/// a person took over, ends on the state that shows best what it does. The
/// state is applied from a timer, as the session hook does, so the first
/// render still matches the server.
pub fn use_resting_state<State>(
    is_resting: Signal<bool>,
    resting_state: State,
    state: RwSignal<State>,
) where
    State: Clone + Send + Sync + 'static,
{
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        if !is_resting.get() {
            return;
        }
        let resting = resting_state.clone();
        let timer = start_timeout(move || state.set(resting), 0);
        on_cleanup(move || timer.clear());
    });
}
