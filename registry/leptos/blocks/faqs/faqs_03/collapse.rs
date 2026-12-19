use leptos::prelude::*;

const COLLAPSE: &str = "grid grid-rows-[1fr] opacity-100 transition-[grid-template-rows,opacity] duration-200 ease-(--ease-out-strong) data-[shown=false]:grid-rows-[0fr] data-[shown=false]:opacity-0 motion-reduce:transition-none";

/// Rows that come and go while a list is filtered stay in the page: a closed row has no height,
/// no opacity and takes no focus, so the others close ranks and nothing is mounted again.
#[component]
pub fn Collapse(#[prop(into)] is_shown: Signal<bool>, children: Children) -> impl IntoView {
    let shown = move || is_shown.get().to_string();
    let is_inert = move || !is_shown.get();
    view! {
        <div data-shown=shown inert=is_inert class=COLLAPSE>
            <div class="min-h-0 overflow-hidden">{children()}</div>
        </div>
    }
}
