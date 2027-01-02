use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::CallStatus;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::{CallStatusMark, call_status_word_of};

const STATUSES: [CallStatus; 5] = [
    CallStatus::Queued,
    CallStatus::Running,
    CallStatus::Waiting,
    CallStatus::Done,
    CallStatus::Failed,
];

fn next_status_of(status: CallStatus) -> CallStatus {
    let found = STATUSES.iter().position(|candidate| *candidate == status);
    let index = found.unwrap_or_default();
    let next = index + 1;
    let wrapped = next % STATUSES.len();
    STATUSES[wrapped]
}

pub struct CallStatusDemo {
    key: Key,
}

component!(CallStatusDemo);
ndekoui_gpui::default_new!(CallStatusDemo);

#[allow(dead_code)]
impl CallStatusDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CallStatusDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let status = use_signal(window, cx, || CallStatus::Queued);
        let current = status();
        let word = call_status_word_of(current);
        let advance = move |_| {
            let current = status();
            let next = next_status_of(current);
            status.set(next);
        };

        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_3()
                    .text_size(px(13.0)),
            )
            .child(CallStatusMark::new().status(current))
            .child(div().look(Look::new().w_24()).child(word))
            .child(
                Button::new()
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(advance)
                    .child("Next state"),
            )
    }
}
