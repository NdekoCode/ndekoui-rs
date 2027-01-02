use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};

const COPIED_FOR_MS: u64 = 1600;

fn show_blocked() {
    let options = ToastOptions::new()
        .description("The browser blocked the clipboard, copy it from the address bar instead");
    toast::error("Couldn’t copy", options);
}

fn show_menu_blocked() {
    let options = ToastOptions::new()
        .description("The browser blocked the clipboard, try again from the menu");
    toast::error("Couldn’t copy", options);
}

pub fn copy_with_toast(text: String, confirmation: String) {
    spawn(async move {
        let is_written = write_text(text).await;
        if !is_written {
            show_menu_blocked();
            return;
        }
        toast::success(confirmation, ToastOptions::new());
    });
}

#[derive(Clone, Copy)]
pub struct Copied {
    pub is_copied: Signal<bool>,
    timer: Timeouts,
}

impl Copied {
    pub fn copy(&self, text: String) {
        let copied = *self;
        spawn(async move {
            let is_written = write_text(text).await;
            if !is_written {
                show_blocked();
                return;
            }
            copied.show_copied();
        });
    }

    fn show_copied(&self) {
        let is_copied = self.is_copied;
        is_copied.set(true);
        self.timer.clear_all();
        self.timer
            .schedule(move || is_copied.set(false), COPIED_FOR_MS);
    }
}

#[track_caller]
pub fn use_copied(window: &mut Window, cx: &mut App) -> Copied {
    let is_copied = use_signal(window, cx, || false);
    let timer = use_timeouts(window, cx);
    Copied { is_copied, timer }
}
