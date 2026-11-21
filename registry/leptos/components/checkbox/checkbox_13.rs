use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

/// A label, a sublabel and a description with the box at the end.
#[component]
pub fn Checkbox13() -> impl IntoView {
    let id = use_id();
    let description_id = format!("{id}-description");
    view! {
        <div class="flex w-full items-start gap-2">
            <Checkbox id=id.clone() attr:aria-describedby=description_id.clone() class="order-1" />
            <div class="grid grow gap-1.5">
                <Label attr:r#for=id.clone()>
                    "Share usage data"
                    {" "}
                    <span class="text-muted-foreground text-xs leading-[inherit] font-normal">
                        "(Optional)"
                    </span>
                </Label>
                <p id=description_id.clone() class="text-muted-foreground text-xs">
                    "Helps us find slow screens. Project content is never sent."
                </p>
            </div>
        </div>
    }
}
