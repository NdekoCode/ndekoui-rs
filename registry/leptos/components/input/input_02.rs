use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// A field whose label carries a required mark.
#[component]
pub fn Input02() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>
                "Email"
                <span class="text-destructive-ink -ms-1" aria-hidden="true">"*"</span>
            </FieldLabel>
            <Input attr:r#type="email" attr:placeholder="you@example.com" attr:required=true />
        </Field>
    }
}
