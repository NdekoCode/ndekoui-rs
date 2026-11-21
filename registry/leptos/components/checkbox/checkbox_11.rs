use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

/// A checkbox with a quiet sublabel and a line of help under it.
#[component]
pub fn Checkbox11() -> impl IntoView {
    let id = use_id();
    let description_id = format!("{id}-description");
    view! {
        <div class="flex items-start gap-2">
            <Checkbox id=id.clone() attr:aria-describedby=description_id.clone() />
            <div class="grid grow gap-1.5">
                <Label attr:r#for=id.clone()>
                    "Weekly digest"
                    {" "}
                    <span class="text-muted-foreground text-xs leading-[inherit] font-normal">
                        "(Recommended)"
                    </span>
                </Label>
                <p id=description_id.clone() class="text-muted-foreground text-xs">
                    "A summary of what moved in your projects, every Monday."
                </p>
            </div>
        </div>
    }
}
