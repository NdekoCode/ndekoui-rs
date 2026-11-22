use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// The field is as wide as its longest option.
#[component]
pub fn Select10() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone()>"Framework"</Label>
            <div class="w-fit">
                <SelectNative attr:id=id.clone()>
                    <option value="react">"React"</option>
                    <option value="nextjs">"Next.js"</option>
                    <option value="astro">"Astro"</option>
                    <option value="gatsby">"Gatsby"</option>
                </SelectNative>
            </div>
        </div>
    }
}
