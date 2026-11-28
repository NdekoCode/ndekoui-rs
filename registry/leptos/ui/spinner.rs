use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::LoaderIcon;

const SPINNER: &str = "text-muted-foreground inline-flex";

/// A small turning loader that screen readers announce as a status. Its
/// other attributes reach the `<span>` through `attr:`.
#[component]
pub fn Spinner(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// What screen readers hear, `Loading` by default.
    #[prop(into, default = "Loading".into())]
    label: Signal<String>,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SPINNER, &caller_classes])
    };

    view! {
        <span data-slot="spinner" role="status" aria-label=label class=classes>
            <LoaderIcon class="size-4 animate-spin" />
        </span>
    }
}
