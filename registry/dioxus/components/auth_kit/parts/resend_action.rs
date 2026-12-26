use dioxus::prelude::*;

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

#[component]
pub fn ResendAction(#[props(into)] label: String, on_resend: EventHandler<()>) -> Element {
    let mut seconds = use_countdown();
    use_effect(move || seconds.set(WAIT_SECONDS));
    let left = seconds();
    let shown_label = resend_label_of(&label, left);
    let resend = move |_: ()| {
        seconds.set(WAIT_SECONDS);
        on_resend.call(());
    };
    rsx! {
        StepAction { disabled: left > 0, on_action: resend,
            span { class: "tabular-nums", "{shown_label}" }
        }
    }
}
