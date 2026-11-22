//! The progress bar's demo, as `app/kit/_demos/feedback-live.tsx` draws it
//! in ndekoui.

use dioxus::prelude::*;
use ndekoui_dioxus::time::wait_ms;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::progress::{Progress, ProgressLabel, ProgressValue};

const UPLOAD_COMPLETE: f64 = 100.0;
const UPLOAD_STEP: f64 = 12.0;
const UPLOAD_TICK_MS: u64 = 280;
const FILE_NAME: &str = "brand-guide.pdf";

fn next_upload_value(value: f64) -> f64 {
    let next_value = value + UPLOAD_STEP;
    next_value.min(UPLOAD_COMPLETE)
}

fn upload_label_of(is_uploading: bool) -> String {
    if is_uploading {
        return format!("Uploading {FILE_NAME}");
    }
    format!("{FILE_NAME} uploaded")
}

fn upload_action_of(is_uploading: bool) -> &'static str {
    if is_uploading {
        return "Uploading";
    }
    "Upload again"
}

/// Moves the upload one step every tick until it is complete, as the
/// React demo's interval does while the upload runs.
async fn tick_upload(mut value: Signal<f64>) {
    loop {
        wait_ms(UPLOAD_TICK_MS).await;
        let current = *value.peek();
        let next = next_upload_value(current);
        value.set(next);
        let is_complete = next >= UPLOAD_COMPLETE;
        if is_complete {
            return;
        }
    }
}

/// A file upload that fills its bar in steps, and an export of unknown
/// length below it.
#[component]
pub fn ProgressDemo() -> Element {
    let mut value = use_signal(|| UPLOAD_COMPLETE);
    let mut has_started = use_signal(|| false);
    let is_complete = value() >= UPLOAD_COMPLETE;
    let is_uploading = has_started() && !is_complete;
    let label = upload_label_of(is_uploading);
    let action = upload_action_of(is_uploading);

    let start_upload = move |_| {
        value.set(0.0);
        has_started.set(true);
        spawn(tick_upload(value));
    };

    rsx! {
        div { class: "flex w-full max-w-xs flex-col gap-6",
            Progress { value: value(),
                div { class: "flex items-center justify-between gap-3",
                    ProgressLabel { "{label}" }
                    ProgressValue {}
                }
            }
            Progress { value: None,
                ProgressLabel { "Preparing the export" }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                class: "self-start",
                disabled: is_uploading,
                onclick: start_upload,
                "{action}"
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        ProgressDemo {}
    }
}
