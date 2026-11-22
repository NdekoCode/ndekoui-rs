use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// An invalid field with the message that says how to fix it.
#[component]
pub fn Select06() -> impl IntoView {
    let id = use_id();
    let error_id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone()>"Framework"</Label>
            <SelectNative
                attr:id=id.clone()
                attr:aria-invalid="true"
                attr:aria-describedby=error_id.clone()
            >
                <option value="react">"React"</option>
                <option value="nextjs">"Next.js"</option>
                <option value="astro">"Astro"</option>
                <option value="gatsby" selected=true>"Gatsby"</option>
            </SelectNative>
            <p id=error_id.clone() class="text-destructive-ink text-xs">
                "Gatsby is not available on the free plan. Pick another framework."
            </p>
        </div>
    }
}
