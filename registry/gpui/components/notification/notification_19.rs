use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::wait_ms;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::{PromiseToasts, ToastAction, ToastOptions};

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

pub struct Notification19 {
    key: Key,
}

component!(Notification19);
ndekoui_gpui::default_new!(Notification19);

#[allow(dead_code)]
impl Notification19 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notification19 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .variant(ButtonVariant::Outline)
            .on_click(move |_| show_failure())
            .child("Show error toast")
    }
}
