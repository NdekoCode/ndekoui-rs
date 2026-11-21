use leptos::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

/// A price between a currency sign and its code.
#[component]
pub fn Input13() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Price"</FieldLabel>
            <div class="relative">
                <Input
                    class="peer ps-6 pe-11 tabular-nums"
                    attr:placeholder="0.00"
                    attr:inputmode="decimal"
                />
                <span
                    class="text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex items-center ps-2.5 text-[13px] select-none peer-disabled:opacity-50"
                >
                    "€"
                </span>
                <span
                    class="text-muted-foreground pointer-events-none absolute inset-y-0 end-0 flex items-center pe-2.5 text-[13px] select-none peer-disabled:opacity-50"
                >
                    "EUR"
                </span>
            </div>
        </Field>
    }
}
