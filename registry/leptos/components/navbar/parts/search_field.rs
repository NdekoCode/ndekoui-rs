use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::SearchIcon;

use crate::components::ui::input::Input;

fn end_padding_of(has_end: bool) -> &'static str {
    if has_end {
        return "pe-10";
    }
    ""
}

/// A search input with a magnifier at its start and, when given, a control
/// at its end.
#[component]
pub fn SearchField(
    #[prop(optional, into)] end: Option<ViewFn>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] container_class: MaybeProp<String>,
) -> impl IntoView {
    let has_end = end.is_some();
    let container_classes = move || {
        let caller_class = container_class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["relative", &caller_classes])
    };
    let input_classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["peer ps-8", end_padding_of(has_end), &caller_classes])
    });
    let end_view = end.map(|end| {
        view! { <span class="absolute inset-y-0 end-0 flex items-center pe-1.5">{end.run()}</span> }
    });
    view! {
        <div class=container_classes>
            <Input
                class=input_classes
                attr:r#type="search"
                attr:placeholder="Search…"
                attr:aria-label="Search"
            />
            <span
                aria-hidden="true"
                class="text-muted-foreground/80 pointer-events-none absolute inset-y-0 start-0 flex items-center ps-2.5 peer-disabled:opacity-50"
            >
                <SearchIcon class="size-4" />
            </span>
            {end_view}
        </div>
    }
}
