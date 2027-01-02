use ndekoui_gpui::prelude::*;

#[derive(Clone)]
pub struct OpenState {
    pub is_open: bool,
    own_open: Signal<bool>,
    on_open_change: Option<EventHandler<bool>>,
}

impl OpenState {
    pub fn toggle(&self) {
        let next = !self.is_open;
        self.own_open.set(next);
        if let Some(on_open_change) = &self.on_open_change {
            on_open_change.call(next);
        }
    }
}

fn current_open_of(is_open: Option<bool>, own_open: bool) -> bool {
    let Some(is_open) = is_open else {
        return own_open;
    };
    is_open
}

#[track_caller]
pub fn use_open_state(
    window: &mut Window,
    cx: &mut App,
    is_open: Option<bool>,
    default_open: bool,
    on_open_change: Option<EventHandler<bool>>,
) -> OpenState {
    let own_open = use_signal(window, cx, || default_open);
    let current = current_open_of(is_open, own_open());
    OpenState {
        is_open: current,
        own_open,
        on_open_change,
    }
}
