//! A dialog the page opens itself.

use dioxus::prelude::*;

use crate::components::core::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;

#[component]
pub fn DialogControlled() -> Element {
    let mut is_open = use_signal(|| false);

    rsx! {
        div {
            Button { variant: ButtonVariant::Outline, onclick: move |_| is_open.set(true),
                "Open the waitlist form"
            }
            Dialog { open: is_open(), on_open_change: move |open| is_open.set(open),
                DialogContent { class: "bg-card w-full max-w-md p-6",
                    DialogHeader {
                        DialogTitle { class: "text-foreground", "Join the waitlist" }
                        DialogDescription { class: "text-muted-foreground text-[13px]",
                            "Tidewell opens to new teams in March. Leave your work email and we write once, on launch day."
                        }
                    }
                    div { class: "mt-6 flex flex-col space-y-4",
                        label { r#for: "dialog-controlled-email", class: "sr-only", "Work email" }
                        Input {
                            id: "dialog-controlled-email",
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
}
