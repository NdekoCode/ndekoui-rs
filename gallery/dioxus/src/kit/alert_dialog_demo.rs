use dioxus::prelude::*;
use ndekoui_dioxus::icons::TrashIcon;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

#[component]
pub fn AlertDialogDemo() -> Element {
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    rsx! {
        AlertDialog {
            AlertDialogTrigger { class: trigger_class,
                TrashIcon {}
                "Delete project"
            }
            AlertDialogContent {
                AlertDialogHeader {
                    AlertDialogTitle { "Delete Website redesign?" }
                    AlertDialogDescription { "Its tasks and files go with it. This cannot be undone." }
                }
                AlertDialogFooter {
                    AlertDialogCancel { "Keep project" }
                    AlertDialogAction { variant: ButtonVariant::Destructive, "Delete project" }
                }
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        AlertDialogDemo {}
    }
}
