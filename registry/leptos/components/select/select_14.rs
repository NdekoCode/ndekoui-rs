use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::select_native::SelectNative;

const INSET_FIELD: &str = "w-full min-w-0 rounded-md border border-transparent bg-card text-base text-foreground shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 outline-none transition-[color,box-shadow,border-color] duration-150 selection:bg-primary selection:text-primary-foreground placeholder:text-muted-foreground/75 md:text-[13px] dark:bg-foreground/[0.04] dark:ring-foreground/15 focus-visible:border-foreground/30 focus-visible:ring-[3px] focus-visible:ring-ring/25 dark:focus-visible:border-foreground/25 dark:focus-visible:ring-ring/25 aria-invalid:border-destructive/60 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 data-invalid:border-destructive/60 data-invalid:ring-destructive/20 dark:data-invalid:ring-destructive/40 disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 flex max-w-xs flex-col pt-2 focus-within:border-foreground/30 focus-within:ring-ring/25 focus-within:ring-[3px] has-disabled:cursor-not-allowed has-disabled:opacity-50";

/// The label lives inside the field, above the value.
#[component]
pub fn Select14() -> impl IntoView {
    let id = use_id();
    view! {
        <div class=INSET_FIELD>
            <label for=id.clone() class="px-2.5 text-xs font-medium">"Framework"</label>
            <SelectNative
                attr:id=id.clone()
                class="h-7 bg-transparent shadow-none ring-0 focus-visible:border-transparent focus-visible:ring-0 dark:bg-transparent dark:focus-visible:border-transparent"
            >
                <option value="" disabled=true selected=true>"Pick a framework"</option>
                <option value="react">"React"</option>
                <option value="nextjs">"Next.js"</option>
                <option value="astro">"Astro"</option>
                <option value="gatsby">"Gatsby"</option>
            </SelectNative>
        </div>
    }
}
