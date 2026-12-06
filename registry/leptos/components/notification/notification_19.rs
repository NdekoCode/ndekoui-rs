use leptos::prelude::*;
use ndekoui_leptos::time::wait_ms;
use ndekoui_leptos::toast::{self, PromiseToasts, ToastAction, ToastOptions};

use crate::components::ui::button::{Button, ButtonVariant};

const RETRY_DURATION_MS: u64 = 1200;

async fn wait_for_retry() -> Result<(), ()> {
    wait_ms(RETRY_DURATION_MS).await;
    Ok(())
}

fn retry_invite() {
    let toasts = PromiseToasts::new()
        .loading("Sending the invite again")
        .success("Invite sent to amara@example.com")
        .error("The invite could not be sent");
    toast::promise(wait_for_retry(), toasts);
}

fn show_failure() {
    let try_again = ToastAction::new("Try again", |_| retry_invite());
    let options = ToastOptions::new()
        .description("The server did not answer. Check your connection, then try again.")
        .action(try_again);
    toast::error("We could not send the invite", options);
}

/// A failed send whose retry turns the toast into loading, then success.
#[component]
pub fn Notification19() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline on_click=move |_| show_failure()>
            "Show error toast"
        </Button>
    }
}
