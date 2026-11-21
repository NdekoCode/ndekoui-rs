use leptos::prelude::*;
use ndekoui_leptos::icons::ShuffleIcon;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::stepper::{
    Stepper, StepperIndicator, StepperItem, StepperSeparator, StepperTrigger,
};

const CONNECTOR: &str = concat!(
    "relative group-data-[state=completed]/step:bg-foreground/10 ",
    "after:bg-primary after:absolute after:inset-0 after:origin-left after:scale-x-0 after:rounded-full after:transition-[scale] after:duration-200 after:ease-out-strong rtl:after:origin-right ",
    "group-data-[state=completed]/step:after:scale-x-100 group-data-[state=completed]/step:after:duration-300",
);

/// Steps that hold an avatar, a spinner and an icon.
#[component]
pub fn Stepper06() -> impl IntoView {
    view! {
        <Stepper default_value=2 class="max-w-xl">
            <StepperItem step=1 class="not-last:flex-1">
                <StepperTrigger>
                    <StepperIndicator>
                        <Avatar
                            class="size-6"
                            seed="Mike Palmer"
                            attr:role="img"
                            attr:aria-label="Mike Palmer"
                        />
                    </StepperIndicator>
                </StepperTrigger>
                <StepperSeparator class=CONNECTOR />
            </StepperItem>
            <StepperItem step=2 class="not-last:flex-1" loading=true>
                <StepperTrigger>
                    <StepperIndicator />
                </StepperTrigger>
                <StepperSeparator class=CONNECTOR />
            </StepperItem>
            <StepperItem step=3 class="not-last:flex-1">
                <StepperTrigger>
                    <StepperIndicator>
                        <ShuffleIcon class="size-3.5" />
                        <span class="sr-only">"Shuffle"</span>
                    </StepperIndicator>
                </StepperTrigger>
            </StepperItem>
        </Stepper>
    }
}
