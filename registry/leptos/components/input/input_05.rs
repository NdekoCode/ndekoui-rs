use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// A field whose border and halo take the brand colour on focus.
#[component]
pub fn Input05() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Email"</FieldLabel>
            <Input
                attr:r#type="email"
                attr:placeholder="you@example.com"
                class="focus-visible:border-primary/60 focus-visible:ring-primary/25 dark:focus-visible:border-primary/60 dark:focus-visible:ring-primary/30"
            />
        </Field>
    }
}
