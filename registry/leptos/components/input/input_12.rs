use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// A domain ending written inside the field after the name.
#[component]
pub fn Input12() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Domain"</FieldLabel>
            <div class="relative">
                <Input class="peer pe-11" attr:placeholder="acme" />
                <span
                    class="text-muted-foreground pointer-events-none absolute inset-y-0 end-0 flex items-center pe-2.5 text-[13px] select-none peer-disabled:opacity-50"
                >
                    ".com"
                </span>
            </div>
        </Field>
    }
}
