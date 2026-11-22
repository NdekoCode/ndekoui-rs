use dioxus::prelude::*;
use ndekoui_dioxus::icons::Trash2Icon;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

/// An alert dialog with an error orb that names what gets deleted.
#[component]
pub fn Dialog02() -> Element {
    let class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    rsx! {
        AlertDialog {
            AlertDialogTrigger { class, "Delete account" }
            AlertDialogContent {
                div { class: "flex flex-col gap-4 max-sm:items-center max-sm:text-center sm:flex-row",
                    StatusOrb {
                        tone: StatusOrbTone::Error,
                        glyph: rsx! {
                            Trash2Icon { stroke_width: 2.25 }
                        },
                    }
                    AlertDialogHeader {
                        AlertDialogTitle { "Delete your account?" }
                        AlertDialogDescription {
                            "Your profile, your 3 workspaces and every file you uploaded are removed for good. This cannot be undone."
                        }
                    }
                }
                AlertDialogFooter {
                    AlertDialogCancel { "Cancel" }
                    AlertDialogAction { variant: ButtonVariant::Destructive, "Delete account" }
                }
            }
        }
    }
}
