use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::{ToastAction, ToastOptions};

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

pub struct Notification21 {
    key: Key,
}

component!(Notification21);
ndekoui_gpui::default_new!(Notification21);

#[allow(dead_code)]
impl Notification21 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notification21 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .variant(ButtonVariant::Outline)
            .on_click(move |_| show_task_moved())
            .child("Show toast with undo")
    }
}
