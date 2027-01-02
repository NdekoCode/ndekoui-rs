use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::wait_ms;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::{PromiseToasts, ToastAction, ToastOptions};

use crate::components::ui::button::{Button, ButtonVariant};

const EXPORT_DURATION_MS: u64 = 1600;

async fn wait_for(duration_ms: u64) -> Result<(), ()> {
    wait_ms(duration_ms).await;
    Ok(())
}

fn show_restored() {
    toast::success("Project restored", ToastOptions::new());
}

fn show_saved() {
    let options = ToastOptions::new().description("Website redesign is up to date.");
    toast::success("Changes saved", options);
}

fn show_archived() {
    let undo = ToastAction::new("Undo", |_| show_restored());
    let options = ToastOptions::new()
        .description("It stays in Archive for 30 days.")
        .action(undo);
    toast::message("Project archived", options);
}

fn show_export() {
    let toasts = PromiseToasts::new()
        .loading("Exporting the report")
        .success("Report exported")
        .error("The export failed, try again");
    toast::promise(wait_for(EXPORT_DURATION_MS), toasts);
}

pub struct ToasterDemo {
    key: Key,
}

component!(ToasterDemo);
ndekoui_gpui::default_new!(ToasterDemo);

#[allow(dead_code)]
impl ToasterDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ToasterDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_center()
                    .gap_2(),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| show_saved())
                    .child("Save changes"),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| show_archived())
                    .child("Archive project"),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| show_export())
                    .child("Export report"),
            )
    }
}
