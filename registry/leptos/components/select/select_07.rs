use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::select_native::SelectNative;

/// A grey fill without a hairline, for dense forms.
#[component]
pub fn Select07() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <Label attr:r#for=id.clone()>"Framework"</Label>
            <SelectNative
                attr:id=id.clone()
                class="bg-foreground/[0.05] dark:bg-foreground/[0.07] shadow-none ring-transparent dark:ring-transparent"
            >
                <option value="react">"React"</option>
                <option value="nextjs">"Next.js"</option>
                <option value="astro">"Astro"</option>
                <option value="gatsby">"Gatsby"</option>
            </SelectNative>
        </div>
    }
}
