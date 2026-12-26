use dioxus::prelude::*;

pub fn use_active_link(
    initial_label: &'static str,
) -> (Signal<String>, impl FnMut(String) + Copy + 'static) {
    let mut active_label = use_signal(|| initial_label.to_string());
    let navigate = move |label: String| active_label.set(label);
    (active_label, navigate)
}
