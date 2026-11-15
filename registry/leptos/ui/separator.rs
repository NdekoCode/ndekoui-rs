use leptos::prelude::*;
use ndekoui_leptos::Orientation;
use ndekoui_leptos::cn;
use ndekoui_leptos::separator::Separator as SeparatorPrimitive;

const SEPARATOR: &str = "bg-border shrink-0 data-[orientation=horizontal]:h-(--hairline) data-[orientation=horizontal]:w-full data-[orientation=vertical]:w-(--hairline) data-[orientation=vertical]:self-stretch";

/// A line one device pixel thick, across the page or down it. Its other
/// attributes reach the `<div>` through `attr:`.
#[component]
pub fn Separator(
    #[prop(into, optional)] orientation: Signal<Orientation>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SEPARATOR, &caller_classes])
    });

    view! { <SeparatorPrimitive orientation=orientation class=classes attr:data-slot="separator" /> }
}
