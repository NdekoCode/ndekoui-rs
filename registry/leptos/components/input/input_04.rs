use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

#[component]
pub fn Input04() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <div class="flex items-center justify-between gap-2">
                <FieldLabel>"Backup email"</FieldLabel>
                <span class="text-muted-foreground text-xs">"Optional"</span>
            </div>
            <Input attr:r#type="email" attr:placeholder="you@example.com" />
        </Field>
    }
}
