use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;
use crate::components::ui::switch::Switch;

const CHOICE_CARD: &str = concat!(
    "relative flex w-full items-start gap-2 rounded-xl bg-card p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border transition-[box-shadow] duration-150 ",
    "has-data-checked:shadow-[0_1px_2px_rgb(0_0_0/0.04),0_6px_16px_-8px_color-mix(in_oklab,var(--primary)_35%,transparent)] has-data-checked:ring-primary/45",
);

/// A setting card that you switch as a whole and that takes a primary hairline.
#[component]
pub fn Switch15() -> impl IntoView {
    let id = use_id();
    let description_id = format!("{id}-description");
    view! {
        <div class=CHOICE_CARD>
            <Switch
                id=id.clone()
                attr:aria-describedby=description_id.clone()
                class="order-1 after:absolute after:inset-0"
            />
            <div class="grid grow gap-1.5">
                <Label attr:r#for=id.clone()>
                    "Two-factor authentication"
                    {" "}
                    <span class="text-muted-foreground text-xs leading-[inherit] font-normal">
                        "(Recommended)"
                    </span>
                </Label>
                <p id=description_id.clone() class="text-muted-foreground text-xs">
                    "Ask for a code from your phone at every sign in."
                </p>
            </div>
        </div>
    }
}
