use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// A value on a soft fill that can be selected but not edited.
#[component]
pub fn Input53() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Account ID"</FieldLabel>
            <Input
                class="read-only:bg-foreground/[0.04] dark:read-only:bg-foreground/[0.02] read-only:shadow-none"
                default_value="acct_8f3k2m9q"
                attr:readonly=true
            />
        </Field>
    }
}
