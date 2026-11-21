use leptos::prelude::*;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const FLOATING_LABEL: &str = concat!(
    "text-muted-foreground pointer-events-none absolute start-2 top-1/2 z-10 origin-left -translate-y-1/2 rounded-sm px-1 rtl:origin-right ",
    "transition-[translate,scale,color,background-color] duration-150 ease-out ",
    "group-focus-within:bg-card group-focus-within:text-foreground group-focus-within:-translate-y-[calc(50%_+_18px)] group-focus-within:scale-90 ",
    "has-[+input:not(:placeholder-shown)]:bg-card has-[+input:not(:placeholder-shown)]:text-foreground has-[+input:not(:placeholder-shown)]:-translate-y-[calc(50%_+_18px)] has-[+input:not(:placeholder-shown)]:scale-90",
);

/// A label that moves up to the edge when the field is focused or filled.
#[component]
pub fn Input32() -> impl IntoView {
    view! {
        <Field class="relative w-full max-w-xs">
            <FieldLabel class=FLOATING_LABEL>"Email"</FieldLabel>
            <Input size=ControlSize::Lg attr:r#type="email" attr:placeholder=" " />
        </Field>
    }
}
