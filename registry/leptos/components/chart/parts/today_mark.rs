use leptos::prelude::*;

use super::format::px_of;
use super::scale::percent_of;

#[component]
pub fn TodayMark(
    #[prop(into)] ratio: Signal<f64>,
    #[prop(into)] top: Signal<f64>,
) -> impl IntoView {
    let left = move || {
        let left = percent_of(ratio.get());
        format!("left:{left}")
    };
    let dot = move || {
        let top = px_of(top.get());
        format!("top:{top}")
    };
    view! {
        <div aria-hidden="true" class="pointer-events-none absolute inset-y-0 w-0" style=left>
            <span class="hairline-l border-foreground/25 absolute inset-y-0 left-0"></span>
            <span class="text-muted-foreground absolute top-0 right-1.5 text-[11px] whitespace-nowrap">
                "Today"
            </span>
            <span
                class="bg-primary ring-card absolute left-0 size-2 -translate-1/2 rounded-full ring-2"
                style=dot
            ></span>
        </div>
    }
}
