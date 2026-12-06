use dioxus::prelude::*;
use ndekoui_dioxus::toast::{self, ToastAction, ToastOptions};

use crate::components::ui::button::{Button, ButtonVariant};

fn undo_move() {
    toast::message("Task moved back to In review", ToastOptions::new());
}

fn show_task_moved() {
    let undo = ToastAction::new("Undo", |_| undo_move());
    let options = ToastOptions::new()
        .description("Design review, in Atlas Redesign")
        .action(undo);
    toast::message("Task moved to Done", options);
}

/// A toast with a description and an Undo action.
#[component]
pub fn Notification21() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            onclick: move |_| show_task_moved(),
            "Show toast with undo"
        }
    }
}
