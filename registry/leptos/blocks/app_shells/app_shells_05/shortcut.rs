use leptos::ev;
use leptos::prelude::*;

fn is_search_shortcut(event: &ev::KeyboardEvent) -> bool {
    let is_key = event.key().to_lowercase() == "k";
    let has_command = event.meta_key() || event.ctrl_key();
    is_key && has_command
}

pub fn use_search_shortcut(on_press: Callback<()>) {
    Effect::new(move |_| {
        let listener = window_event_listener(ev::keydown, move |event| {
            if !is_search_shortcut(&event) {
                return;
            }
            event.prevent_default();
            on_press.run(());
        });
        on_cleanup(move || listener.remove());
    });
}
