use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// A line of help under the field, linked to it for screen readers.
#[component]
pub fn Select04() -> impl IntoView {
    let id = use_id();
    let hint_id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone()>"Framework"</Label>
            <SelectNative attr:id=id.clone() attr:aria-describedby=hint_id.clone()>
                <option value="react">"React"</option>
                <option value="nextjs">"Next.js"</option>
                <option value="astro">"Astro"</option>
                <option value="gatsby">"Gatsby"</option>
            </SelectNative>
            <p id=hint_id.clone() class="text-muted-foreground text-xs">
                "We set up the starter project with this framework."
            </p>
        </div>
    }
}
