use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// The label sits on the top edge of the field.
#[component]
pub fn Select13() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="group relative w-full max-w-xs">
            <Label
                attr:r#for=id.clone()
                class="bg-card absolute start-1.5 top-0 z-10 -translate-y-1/2 px-1 text-xs group-has-disabled:opacity-50"
            >
                "Framework"
            </Label>
            <SelectNative attr:id=id.clone()>
                <option value="" disabled=true selected=true>"Pick a framework"</option>
                <option value="react">"React"</option>
                <option value="nextjs">"Next.js"</option>
                <option value="astro">"Astro"</option>
                <option value="gatsby">"Gatsby"</option>
            </SelectNative>
        </div>
    }
}
