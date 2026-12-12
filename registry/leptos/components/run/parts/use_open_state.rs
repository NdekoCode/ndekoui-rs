use leptos::prelude::*;

/// Whether a disclosure is open, and what turns it.
#[derive(Clone, Copy)]
pub struct OpenState {
    pub is_open: Signal<bool>,
    pub toggle: Callback<()>,
}

fn current_open_of(is_open: Option<bool>, own_open: bool) -> bool {
    let Some(is_open) = is_open else {
        return own_open;
    };
    is_open
}

/// An open state the parent owns when it gives `is_open`, and the part owns
/// otherwise, starting at `default_open`.
pub fn use_open_state(
    is_open: MaybeProp<bool>,
    default_open: bool,
    on_open_change: Option<Callback<bool>>,
) -> OpenState {
    let own_open = RwSignal::new(default_open);
    let current = Signal::derive(move || {
        let given = is_open.get();
        current_open_of(given, own_open.get())
    });
    let toggle = Callback::new(move |()| {
        let next = !current.get_untracked();
        own_open.set(next);
        if let Some(on_open_change) = on_open_change {
            on_open_change.run(next);
        }
    });
    OpenState {
        is_open: current,
        toggle,
    }
}
