//! The progress bar's demo, as `app/kit/_demos/feedback-live.tsx` draws it
//! in ndekoui.

use std::time::Duration;

use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::progress::{Progress, ProgressLabel, ProgressValue};

const UPLOAD_COMPLETE: f64 = 100.0;
const UPLOAD_STEP: f64 = 12.0;
const UPLOAD_TICK: Duration = Duration::from_millis(280);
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

fn stop_ticking(timer: Option<IntervalHandle>) {
    let Some(running) = timer else {
        return;
    };
    running.clear();
}

/// A file upload that fills its bar in steps, and an export of unknown
/// length below it.
#[component]
pub fn ProgressDemo() -> impl IntoView {
    let value = RwSignal::new(UPLOAD_COMPLETE);
    let has_started = RwSignal::new(false);
    let is_uploading = Memo::new(move |_| {
        let is_complete = value.get() >= UPLOAD_COMPLETE;
        let started = has_started.get();
        started && !is_complete
    });
    let label = move || upload_label_of(is_uploading.get());
    let action = move || upload_action_of(is_uploading.get());

    Effect::new(move |_| {
        if !is_uploading.get() {
            return;
        }
        let tick = move || {
            let current = value.get_untracked();
            let next = next_upload_value(current);
            value.set(next);
        };
        let timer = set_interval_with_handle(tick, UPLOAD_TICK).ok();
        on_cleanup(move || stop_ticking(timer));
    });

    let start_upload = move |_| {
        value.set(0.0);
        has_started.set(true);
    };
    let current_value = Signal::derive(move || Some(value.get()));
    let unknown_value: Option<f64> = None;

    view! {
        <div class="flex w-full max-w-xs flex-col gap-6">
            <Progress value=current_value>
                <div class="flex items-center justify-between gap-3">
                    <ProgressLabel>{label}</ProgressLabel>
                    <ProgressValue />
                </div>
            </Progress>
            <Progress value=unknown_value>
                <ProgressLabel>"Preparing the export"</ProgressLabel>
            </Progress>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                class="self-start"
                disabled=is_uploading
                on_click=start_upload
            >
                {action}
            </Button>
        </div>
    }
}

pub fn render() -> AnyView {
    view! { <ProgressDemo /> }.into_any()
}
