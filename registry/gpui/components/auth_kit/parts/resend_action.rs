use ndekoui_gpui::prelude::*;

use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::ui::auth_card::{clock_of, use_countdown};

const WAIT_SECONDS: u32 = 30;

fn resend_label_of(label: &str, seconds: u32) -> String {
    if seconds == 0 {
        return label.to_string();
    }
    let clock = clock_of(seconds);
    format!("{label} in {clock}")
}

pub struct ResendAction {
    key: Key,
    label: String,
    on_resend: EventHandler<()>,
}

component!(ResendAction);
ndekoui_gpui::default_new!(ResendAction);

#[allow(dead_code)]
impl ResendAction {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            on_resend: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn on_resend(mut self, on_resend: impl Fn(()) + 'static) -> Self {
        self.on_resend = Callback::new(on_resend);
        self
    }
}

impl RenderOnce for ResendAction {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label, on_resend, ..
        } = self;

        let seconds = use_countdown(window, cx);
        use_effect(window, cx, {
            let seconds = seconds.clone();
            move || seconds.set(WAIT_SECONDS)
        });
        let left = seconds();
        let shown_label = resend_label_of(&label, left);
        let resend = move |_: ()| {
            seconds.set(WAIT_SECONDS);
            on_resend.call(());
        };
        StepAction::new()
            .disabled(left > 0)
            .on_action(resend)
            .child(div().look(Look::new().tabular()).child(shown_label))
    }
}
