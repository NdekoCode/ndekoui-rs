//! The alert dialog's demo, as `AlertDialogDemo` in
//! `app/kit/_demos/overlays-demos.tsx` draws it in ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::TrashIcon;

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle, AlertDialogTrigger,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

/// A project that asks before it is deleted.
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

/// Draws the demo on its tile and its page.
pub fn render() -> Element {
    rsx! {
        AlertDialogDemo {}
    }
}
