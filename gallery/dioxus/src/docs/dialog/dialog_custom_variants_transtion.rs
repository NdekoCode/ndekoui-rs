//! A dialog that comes up from below, out of a blur.

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{Target, Transition};

use crate::components::core::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogHeader, DialogTitle,
    DialogTrigger, DialogVariants,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;

const VARIANTS: DialogVariants = DialogVariants {
    initial: Target {
        blur: Some(10.0),
        css: &[("transform", "translateY(100%) scale(0.9)")],
        ..Target::NONE
    },
    animate: Target {
        blur: Some(0.0),
        css: &[("transform", "translateY(0%) scale(1)")],
        ..Target::NONE
    },
    exit: None,
};

const TRANSITION: Transition = Transition::spring(0.4, 0.0);

#[component]
pub fn DialogCustomVariantsTransition() -> Element {
    let trigger_class = button_variants(ButtonVariant::default(), ButtonSize::default());

    rsx! {
        Dialog { variants: VARIANTS, transition: TRANSITION,
            DialogTrigger { class: trigger_class, "Join the waitlist" }
            DialogContent { class: "bg-card w-full max-w-md p-6",
                DialogHeader {
                    DialogTitle { class: "text-foreground", "Join the waitlist" }
                    DialogDescription { class: "text-muted-foreground text-[13px]",
                        "Tidewell opens to new teams in March. Leave your work email and we write once, on launch day."
                    }
                }
                div { class: "mt-6 flex flex-col space-y-4",
                    label { r#for: "dialog-custom-variants-email", class: "sr-only", "Work email" }
                    Input {
                        id: "dialog-custom-variants-email",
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
