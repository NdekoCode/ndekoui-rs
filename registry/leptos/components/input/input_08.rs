use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

#[component]
pub fn Input08() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs" disabled=true>
            <FieldLabel>"Email"</FieldLabel>
            <Input attr:r#type="email" attr:placeholder="you@example.com" />
        </Field>
    }
}
