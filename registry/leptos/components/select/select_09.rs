use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// An asterisk after the label marks a field the form needs.
#[component]
pub fn Select09() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone() class="gap-1">
                "Framework"
                <span class="text-destructive-ink" aria-hidden="true">"*"</span>
            </Label>
            <SelectNative attr:id=id.clone() attr:required=true>
                <option value="react">"React"</option>
                <option value="nextjs">"Next.js"</option>
                <option value="astro">"Astro"</option>
                <option value="gatsby">"Gatsby"</option>
            </SelectNative>
        </div>
    }
}
