use leptos::prelude::*;

use crate::components::ui::copy_button::CopyButton;

const INSTALL_COMMAND: &str = "npx shadcn@latest add https://ui.ndekocode.dev/r/run-01.json";

#[component]
pub fn CopyButtonDemo() -> impl IntoView {
    view! {
        <div class="bg-foreground/[0.04] flex w-full max-w-xs items-center gap-2 rounded-md py-1 ps-3 pe-1">
            <code class="text-muted-foreground min-w-0 flex-1 truncate font-mono text-xs">
                {INSTALL_COMMAND}
            </code>
            <CopyButton text=INSTALL_COMMAND label="Copy the install command" />
        </div>
    }
}

pub fn render() -> AnyView {
    view! { <CopyButtonDemo /> }.into_any()
}
