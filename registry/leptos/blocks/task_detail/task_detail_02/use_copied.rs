use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};

const COPIED_FOR_MS: u64 = 1600;

/// Says that the browser refused the copy.
fn show_blocked() {
    let options = ToastOptions::new()
        .description("The browser blocked the clipboard, copy it from the address bar instead");
    toast::error("Couldn’t copy", options);
}

/// Says that the browser refused a copy made from the menu.
fn show_menu_blocked() {
    let options = ToastOptions::new()
        .description("The browser blocked the clipboard, try again from the menu");
    toast::error("Couldn’t copy", options);
}

/// Copies `text`, then confirms it in a toast, or says the browser refused.
pub fn copy_with_toast(text: String, confirmation: String) {
    spawn_local(async move {
        let is_written = write_text(&text).await;
        if !is_written {
            show_menu_blocked();
            return;
        }
        toast::success(confirmation, ToastOptions::new());
    });
}

/// A copy that says for a moment that it worked.
#[derive(Clone, Copy)]
pub struct Copied {
    /// Whether the last copy worked, back to `false` after a moment.
    pub is_copied: RwSignal<bool>,
    timer: Timeouts,
}

impl Copied {
    /// Copies `text`; a refused copy says so in a toast.
    pub fn copy(&self, text: String) {
        let copied = *self;
        spawn_local(async move {
            let is_written = write_text(&text).await;
            if !is_written {
                show_blocked();
                return;
            }
            copied.show_copied();
        });
    }

    fn show_copied(&self) {
        let is_copied = self.is_copied;
        is_copied.try_set(true);
        self.timer.clear_all();
        self.timer
            .schedule(move || is_copied.set(false), COPIED_FOR_MS);
    }
}

/// The copy and whether it just worked, as React's `useCopied`.
pub fn use_copied() -> Copied {
    let is_copied = RwSignal::new(false);
    let timer = use_timeouts();
    Copied { is_copied, timer }
}
