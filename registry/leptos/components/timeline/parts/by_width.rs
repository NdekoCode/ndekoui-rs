use leptos::prelude::*;

#[component]
pub fn ByWidth(#[prop(into)] narrow: ViewFn, #[prop(into)] wide: ViewFn) -> impl IntoView {
    view! {
        <div class="@container w-full">
            <div class="@xl:hidden">{narrow.run()}</div>
            <div class="@max-xl:hidden">{wide.run()}</div>
        </div>
    }
}
