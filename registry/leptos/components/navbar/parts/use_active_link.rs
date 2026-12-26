use leptos::prelude::*;

pub fn use_active_link(initial_label: &str) -> (RwSignal<String>, Callback<String>) {
    let active_label = RwSignal::new(initial_label.to_string());
    let navigate = Callback::new(move |label: String| active_label.set(label));
    (active_label, navigate)
}
