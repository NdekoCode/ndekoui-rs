use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// An email field with its label above.
#[component]
pub fn Input01() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Email"</FieldLabel>
            <Input attr:r#type="email" attr:placeholder="you@example.com" />
        </Field>
    }
}
