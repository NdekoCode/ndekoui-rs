use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// A browser list where several options can be picked.
#[component]
pub fn Select48() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone()>"Frameworks"</Label>
            <SelectNative attr:id=id.clone() multiple=true>
                <option value="react" selected=true>"React"</option>
                <option value="nextjs">"Next.js"</option>
                <option value="astro" selected=true>"Astro"</option>
                <option value="gatsby">"Gatsby"</option>
                <option value="vue">"Vue"</option>
                <option value="angular">"Angular"</option>
            </SelectNative>
        </div>
    }
}
