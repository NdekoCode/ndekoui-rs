use ndekoui_gpui::prelude::*;

#[track_caller]
pub fn use_active_link(
    window: &mut Window,
    cx: &mut App,
    initial_label: &'static str,
) -> (Signal<String>, impl Fn(String) + Copy + 'static) {
    let active_label = use_signal(window, cx, || initial_label.to_string());
    let navigate = {
        let active_label = active_label.clone();
        move |label: String| active_label.set(label)
    };
    (active_label, navigate)
}
