//! A value to paste somewhere else, on one line, with the button that copies
//! it, as `app/mcp/_components/copy-field.tsx` draws it.

use leptos::prelude::*;

use super::copy_button::CopyButton;

#[component]
pub fn CopyField(
    #[prop(into)] value: Signal<String>,
    #[prop(into)] label: Signal<String>,
) -> impl IntoView {
    view! {
        <div class="bg-foreground/[0.04] flex min-w-0 items-center gap-2 rounded-lg py-1 ps-3 pe-1">
            <code class="min-w-0 flex-1 truncate font-mono text-xs">{value}</code>
            <CopyButton value label />
        </div>
    }
}
