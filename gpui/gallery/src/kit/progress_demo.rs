use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::wait_ms;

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

async fn tick_upload(value: Signal<f64>) {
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

pub struct ProgressDemo {
    key: Key,
}

component!(ProgressDemo);
ndekoui_gpui::default_new!(ProgressDemo);

#[allow(dead_code)]
impl ProgressDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ProgressDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let value = use_signal(window, cx, || UPLOAD_COMPLETE);
        let has_started = use_signal(window, cx, || false);
        let is_complete = value() >= UPLOAD_COMPLETE;
        let is_uploading = has_started() && !is_complete;
        let label = upload_label_of(is_uploading);
        let action = upload_action_of(is_uploading);

        let start_upload = move |_| {
            value.set(0.0);
            has_started.set(true);
            spawn(tick_upload(value));
        };

        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_6())
            .child(
                Progress::new().value(value()).child(
                    div()
                        .look(Look::new().flex().items_center().justify_between().gap_3())
                        .child(ProgressLabel::new().child(label))
                        .child(ProgressValue::new()),
                ),
            )
            .child(
                Progress::new()
                    .when_some(None, |parent, value| parent.value(value))
                    .child(ProgressLabel::new().child("Preparing the export")),
            )
            .child(
                Button::new()
                    .look(Look::new().self_start())
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .disabled(is_uploading)
                    .on_click(start_upload)
                    .child(action),
            )
    }
}
