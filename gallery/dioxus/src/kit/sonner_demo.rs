//! The demo of the toaster, as `ToasterDemo` in
//! `app/kit/_demos/feedback-live.tsx` draws it in ndekoui. The page's
//! `Toaster` shows the toasts.

use dioxus::prelude::*;
use ndekoui_dioxus::time::wait_ms;
use ndekoui_dioxus::toast::{self, PromiseToasts, ToastAction, ToastOptions};

use crate::components::ui::button::{Button, ButtonVariant};

const EXPORT_DURATION_MS: u64 = 1600;

/// Resolves once `duration_ms` milliseconds have passed.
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

#[component]
pub fn ToasterDemo() -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center justify-center gap-2",
            Button {
                variant: ButtonVariant::Outline,
                onclick: move |_| show_saved(),
                "Save changes"
            }
            Button {
                variant: ButtonVariant::Outline,
                onclick: move |_| show_archived(),
                "Archive project"
            }
            Button {
                variant: ButtonVariant::Outline,
                onclick: move |_| show_export(),
                "Export report"
            }
        }
    }
}

/// Draws the demo in the catalogue.
pub fn render() -> Element {
    rsx! {
        ToasterDemo {}
    }
}
