//! The demo of the toaster, as `ToasterDemo` in
//! `app/kit/_demos/feedback-live.tsx` draws it in ndekoui. The page's
//! `Toaster` shows the toasts.

use leptos::prelude::*;
use leptos::wasm_bindgen::JsValue;
use ndekoui_leptos::toast::{self, PromiseToasts, ToastAction, ToastOptions};
use wasm_bindgen_futures::JsFuture;

use crate::components::ui::button::{Button, ButtonVariant};

const EXPORT_DURATION_MS: i32 = 1600;

/// Resolves once `duration_ms` milliseconds have passed.
async fn wait_for(duration_ms: i32) -> Result<JsValue, JsValue> {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        let _ =
            window().set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, duration_ms);
    });
    JsFuture::from(promise).await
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
pub fn ToasterDemo() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Button variant=ButtonVariant::Outline on_click=move |_| show_saved()>
                "Save changes"
            </Button>
            <Button variant=ButtonVariant::Outline on_click=move |_| show_archived()>
                "Archive project"
            </Button>
            <Button variant=ButtonVariant::Outline on_click=move |_| show_export()>
                "Export report"
            </Button>
        </div>
    }
}

/// Draws the demo in the catalogue.
pub fn render() -> AnyView {
    view! { <ToasterDemo /> }.into_any()
}
