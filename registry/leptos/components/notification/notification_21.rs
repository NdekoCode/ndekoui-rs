use leptos::prelude::*;
use ndekoui_leptos::toast::{self, ToastAction, ToastOptions};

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
pub fn Notification21() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline on_click=move |_| show_task_moved()>
            "Show toast with undo"
        </Button>
    }
}
