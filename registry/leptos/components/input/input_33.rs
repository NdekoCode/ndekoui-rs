use leptos::prelude::*;
use ndekoui_leptos::input::Input as InputPrimitive;

use crate::components::ui::field::{Field, FieldLabel};

const INSET_FIELD: &str = "min-w-0 rounded-md border border-transparent bg-card text-base text-foreground shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 outline-none transition-[color,box-shadow,border-color] duration-150 selection:bg-primary selection:text-primary-foreground placeholder:text-muted-foreground/75 md:text-[13px] dark:bg-foreground/[0.04] dark:ring-foreground/15 focus-visible:border-foreground/30 focus-visible:ring-[3px] focus-visible:ring-ring/25 dark:focus-visible:border-foreground/25 dark:focus-visible:ring-ring/25 aria-invalid:border-destructive/60 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 data-invalid:border-destructive/60 data-invalid:ring-destructive/20 dark:data-invalid:ring-destructive/40 disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 w-full max-w-xs gap-1 py-2 focus-within:border-foreground/30 focus-within:ring-ring/25 dark:focus-within:border-foreground/25 focus-within:ring-[3px]";

/// The label and the value inside one outline.
#[component]
pub fn Input33() -> impl IntoView {
    view! {
        <Field class=INSET_FIELD>
            <FieldLabel class="px-2.5 text-xs">"Email"</FieldLabel>
            <InputPrimitive
                class="placeholder:text-muted-foreground/75 h-5 w-full bg-transparent px-2.5 outline-none"
                attr:r#type="email"
                attr:placeholder="you@example.com"
            />
        </Field>
    }
}
