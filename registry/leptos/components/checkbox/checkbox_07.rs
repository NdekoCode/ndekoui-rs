use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

/// An agreement checkbox with a link to the terms in its label.
#[component]
pub fn Checkbox07() -> impl IntoView {
    let id = use_id();
    view! {
        <div class="flex items-center gap-2">
            <Checkbox id=id.clone() />
            <Label attr:r#for=id.clone()>
                <span>
                    "I agree to the"
                    {" "}
                    <a
                        href="#"
                        class="text-primary-ink focus-visible:ring-ring/25 rounded-sm underline underline-offset-2 outline-none focus-visible:ring-[3px]"
                    >
                        "terms of service"
                    </a>
                </span>
            </Label>
        </div>
    }
}
