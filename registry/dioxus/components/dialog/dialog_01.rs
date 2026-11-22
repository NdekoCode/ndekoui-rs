use dioxus::prelude::*;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

/// An alert dialog that asks before an invoice goes out.
#[component]
pub fn Dialog01() -> Element {
    let class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    rsx! {
        AlertDialog {
            AlertDialogTrigger { class, "Send invoice" }
            AlertDialogContent {
                AlertDialogHeader {
                    AlertDialogTitle { "Send invoice INV-2041?" }
                    AlertDialogDescription {
                        "Fernhill Studio receives it by email and can pay online right away. You can still edit it until it is paid."
                    }
                }
                AlertDialogFooter {
                    AlertDialogCancel { "Cancel" }
                    AlertDialogAction { "Send invoice" }
                }
            }
        }
    }
}
