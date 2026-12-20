//! A dialog over a light, blurred backdrop.

use dioxus::prelude::*;

use crate::components::core::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;

#[component]
pub fn DialogCustomBackdrop() -> Element {
    let trigger_class = button_variants(ButtonVariant::default(), ButtonSize::default());

    rsx! {
        Dialog {
            DialogTrigger { class: trigger_class, "Join the waitlist" }
            DialogContent { class: "bg-card backdrop:bg-background/80 w-full max-w-md p-6 shadow-xl shadow-black/8 backdrop:backdrop-blur-xs",
                DialogHeader {
                    DialogTitle { class: "text-foreground", "Join the waitlist" }
                    DialogDescription { class: "text-muted-foreground text-[13px]",
                        "Tidewell opens to new teams in March. Leave your work email and we write once, on launch day."
                    }
                }
                div { class: "mt-6 flex flex-col space-y-4",
                    label { r#for: "dialog-custom-backdrop-email", class: "sr-only", "Work email" }
                    Input {
                        id: "dialog-custom-backdrop-email",
                        r#type: "email",
                        placeholder: "lea@harbor-studio.com",
                    }
                    Button { r#type: "submit", class: "self-end", "Join the waitlist" }
                }
                DialogClose {}
            }
        }
    }
}
