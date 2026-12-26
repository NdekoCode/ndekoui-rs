use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;

pub fn use_resting_state<State>(
    is_resting: Signal<bool>,
    resting_state: State,
    state: RwSignal<State>,
) where
    State: Clone + Send + Sync + 'static,
{
    Effect::new(move |_| {
        if !is_resting.get() {
            return;
        }
        let resting = resting_state.clone();
        let timer = start_timeout(move || state.set(resting), 0);
        on_cleanup(move || timer.clear());
    });
}
