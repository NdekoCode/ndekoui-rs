use leptos::prelude::*;
use ndekoui_core::Orientation;

#[component]
pub fn Separator(
    #[prop(into, optional)] orientation: Signal<Orientation>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let orientation_name = move || {
        let current = orientation.get();
        current.as_str()
    };

    view! {
        <div
            role="separator"
            aria-orientation=orientation_name
            data-orientation=orientation_name
            class=move || class.get()
        ></div>
    }
}
