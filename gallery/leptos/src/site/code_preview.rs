//! A dark surface that holds code, with the button that copies it, as
//! `components/website/code-preview.tsx` draws it.

use leptos::prelude::*;

use super::copy_button::CopyButton;

#[component]
pub fn CodePreview(
    /// The text the button copies.
    #[prop(into)]
    code: Signal<String>,
    /// The code, drawn.
    children: Children,
) -> impl IntoView {
    view! {
        <div class="dark bg-card text-card-foreground hairline-ring ring-border relative rounded-xl">
            <div class="absolute top-2 right-2 z-10">
                <CopyButton value=code label="Copy code" />
            </div>
            <div class="max-h-[650px] overflow-auto rounded-xl">
                <div class="inline-block overflow-x-auto p-4 text-[13px] leading-relaxed [&_pre]:!bg-transparent">
                    {children()}
                </div>
            </div>
        </div>
    }
}
