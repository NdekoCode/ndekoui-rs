use leptos::prelude::*;
use ndekoui_leptos::input::Input as InputPrimitive;
use ndekoui_leptos::use_id;

use crate::components::ui::label::Label;

const GROUP: &str = "w-full min-w-0 rounded-md border border-transparent bg-card text-base text-foreground shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 outline-none transition-[color,box-shadow,border-color] duration-150 selection:bg-primary selection:text-primary-foreground placeholder:text-muted-foreground/75 md:text-[13px] dark:bg-foreground/[0.04] dark:ring-foreground/15 focus-visible:border-foreground/30 focus-visible:ring-[3px] focus-visible:ring-ring/25 dark:focus-visible:border-foreground/25 dark:focus-visible:ring-ring/25 aria-invalid:border-destructive/60 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 data-invalid:border-destructive/60 data-invalid:ring-destructive/20 dark:data-invalid:ring-destructive/40 disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 flex h-8 items-stretch overflow-hidden focus-within:border-foreground/30 focus-within:ring-ring/25 dark:focus-within:border-foreground/25 focus-within:ring-[3px]";

const NUMBER_INPUT: &str = "placeholder:text-muted-foreground/75 h-full min-w-0 flex-1 bg-transparent px-2.5 tabular-nums outline-none [appearance:textfield] [&::-webkit-inner-spin-button]:appearance-none [&::-webkit-outer-spin-button]:appearance-none";

/// Minimum and maximum prices side by side in one outline.
#[component]
pub fn Input57() -> impl IntoView {
    let label_id = use_id();
    view! {
        <div
            class="flex w-full max-w-xs flex-col gap-1.5"
            role="group"
            aria-labelledby=label_id.clone()
        >
            <Label attr:id=label_id.clone()>"Price range"</Label>
            <div class=GROUP>
                <InputPrimitive
                    class=NUMBER_INPUT
                    attr:r#type="number"
                    attr:inputmode="decimal"
                    attr:placeholder="From"
                    attr:aria-label="Minimum price"
                />
                <span
                    class="bg-foreground/12 dark:bg-foreground/15 w-(--hairline) shrink-0"
                    aria-hidden="true"
                />
                <InputPrimitive
                    class=NUMBER_INPUT
                    attr:r#type="number"
                    attr:inputmode="decimal"
                    attr:placeholder="To"
                    attr:aria-label="Maximum price"
                />
            </div>
        </div>
    }
}
