use leptos::prelude::*;

use super::copy_button::CopyButton;

#[component]
pub fn CodePreview(#[prop(into)] code: Signal<String>, children: Children) -> impl IntoView {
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
