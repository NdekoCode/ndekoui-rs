use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// An email field next to an outline Subscribe pill.
#[component]
pub fn Input22() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Newsletter"</FieldLabel>
            <div class="flex gap-2">
                <Input class="flex-1" attr:r#type="email" attr:placeholder="you@example.com" />
                <Button variant=ButtonVariant::Outline r#type="submit">"Subscribe"</Button>
            </div>
        </Field>
    }
}
