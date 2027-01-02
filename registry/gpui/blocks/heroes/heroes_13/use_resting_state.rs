use ndekoui_gpui::prelude::*;

/// Shows the last state once nothing plays any more.
#[track_caller]
pub fn use_resting_state<State>(
    window: &mut Window,
    cx: &mut App,
    is_resting: bool,
    resting_state: State,
    state: Signal<State>,
) where
    State: Clone + 'static,
{
    use_reactive_effect(window, cx, is_resting, move |is_resting| {
        if is_resting {
            state.set(resting_state.clone());
        }
    });
}
