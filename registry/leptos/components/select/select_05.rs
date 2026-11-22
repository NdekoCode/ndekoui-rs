use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// The hairline and the focus halo take the brand colour.
#[component]
pub fn Select05() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone()>"Framework"</Label>
            <SelectNative
                attr:id=id.clone()
                class="ring-primary/40 focus-visible:border-primary/60 focus-visible:ring-primary/25 dark:ring-primary/45 dark:focus-visible:border-primary/60"
            >
                <option value="react">"React"</option>
                <option value="nextjs">"Next.js"</option>
                <option value="astro">"Astro"</option>
                <option value="gatsby">"Gatsby"</option>
            </SelectNative>
        </div>
    }
}
