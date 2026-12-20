//! A dialog that rises in and sinks away.

use leptos::prelude::*;
use ndekoui_leptos::motion::{Target, Transition};

use crate::components::core::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogHeader, DialogTitle,
    DialogTrigger, DialogVariants,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;

const AWAY: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.95),
    y: Some(40.0),
    ..Target::NONE
};

const VARIANTS: DialogVariants = DialogVariants {
    initial: AWAY,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Some(AWAY),
};

const TRANSITION: Transition = Transition::spring(0.25, 0.0);

#[component]
pub fn DialogCustomExit() -> impl IntoView {
    let trigger_class = button_variants(ButtonVariant::default(), ButtonSize::default());

    view! {
        <Dialog variants=Signal::stored(VARIANTS) transition=Signal::stored(TRANSITION)>
            <DialogTrigger class=trigger_class>"Join the waitlist"</DialogTrigger>
            <DialogContent class="bg-card w-full max-w-md p-6">
                <DialogHeader>
                    <DialogTitle class="text-foreground">"Join the waitlist"</DialogTitle>
                    <DialogDescription class="text-muted-foreground text-[13px]">
                        "Tidewell opens to new teams in March. Leave your work email and we write once, on launch day."
                    </DialogDescription>
                </DialogHeader>
                <div class="mt-6 flex flex-col space-y-4">
                    <label r#for="dialog-custom-exit-email" class="sr-only">
                        "Work email"
                    </label>
                    <Input
                        id="dialog-custom-exit-email"
                        attr:r#type="email"
                        attr:placeholder="lea@harbor-studio.com"
                    />
                    <Button r#type="submit" class="self-end">
                        "Join the waitlist"
                    </Button>
                </div>
                <DialogClose />
            </DialogContent>
        </Dialog>
    }
}
