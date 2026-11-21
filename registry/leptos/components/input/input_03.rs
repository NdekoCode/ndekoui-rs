use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::input::Input;

/// A field with a short hint under it.
#[component]
pub fn Input03() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Email"</FieldLabel>
            <Input attr:r#type="email" attr:placeholder="you@example.com" />
            <FieldDescription>"We will not share your email with anyone."</FieldDescription>
        </Field>
    }
}
