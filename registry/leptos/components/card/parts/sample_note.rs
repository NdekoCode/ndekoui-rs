use leptos::prelude::*;
use ndekoui_leptos::cn;

#[component]
pub fn SampleNote(
    #[prop(into)] text: String,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&["text-muted-foreground text-xs", &caller_classes])
    };
    view! { <span class=classes>{text}</span> }
}
