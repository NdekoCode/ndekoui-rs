use leptos::prelude::*;

use crate::components::ui::spinner::Spinner;

#[component]
pub fn SpinnerDemo() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <Spinner />
            <p class="text-muted-foreground flex items-center gap-2 text-[13px]">
                <Spinner label="Loading comments" />
                <span aria-hidden="true">"Loading comments"</span>
            </p>
        </div>
    }
}

pub fn render() -> AnyView {
    view! { <SpinnerDemo /> }.into_any()
}
