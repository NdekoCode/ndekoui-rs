//! A dialog over a light, blurred backdrop.

use leptos::prelude::*;

use crate::components::core::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;

#[component]
pub fn DialogCustomBackdrop() -> impl IntoView {
    let trigger_class = button_variants(ButtonVariant::default(), ButtonSize::default());

    view! {
        <Dialog>
            <DialogTrigger class=trigger_class>"Join the waitlist"</DialogTrigger>
            <DialogContent class="bg-card backdrop:bg-background/80 w-full max-w-md p-6 shadow-xl shadow-black/8 backdrop:backdrop-blur-xs">
                <DialogHeader>
                    <DialogTitle class="text-foreground">"Join the waitlist"</DialogTitle>
                    <DialogDescription class="text-muted-foreground text-[13px]">
                        "Tidewell opens to new teams in March. Leave your work email and we write once, on launch day."
                    </DialogDescription>
                </DialogHeader>
                <div class="mt-6 flex flex-col space-y-4">
                    <label r#for="dialog-custom-backdrop-email" class="sr-only">
                        "Work email"
                    </label>
                    <Input
                        id="dialog-custom-backdrop-email"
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
