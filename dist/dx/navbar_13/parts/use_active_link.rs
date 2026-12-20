//! The link that is active in a navigation bar.

use dioxus::prelude::*;

/// `useActiveLink`: the label of the active link, `initial_label` at first
/// (empty for none), and what makes another link active.
pub fn use_active_link(
    initial_label: &'static str,
) -> (Signal<String>, impl FnMut(String) + Copy + 'static) {
    let mut active_label = use_signal(|| initial_label.to_string());
    let navigate = move |label: String| active_label.set(label);
    (active_label, navigate)
}
