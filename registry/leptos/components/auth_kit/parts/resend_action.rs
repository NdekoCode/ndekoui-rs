use leptos::prelude::*;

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
pub fn ResendAction(
    #[prop(into)] label: String,
    #[prop(into)] on_resend: Callback<()>,
) -> impl IntoView {
    let seconds = use_countdown();
    Effect::new(move |_| seconds.set(WAIT_SECONDS));
    let is_waiting = Signal::derive(move || seconds.get() > 0);
    let shown_label = move || resend_label_of(&label, seconds.get());
    let resend = move |_: ()| {
        seconds.set(WAIT_SECONDS);
        on_resend.run(());
    };
    view! {
        <StepAction disabled=is_waiting on_action=resend>
            <span class="tabular-nums">{shown_label}</span>
        </StepAction>
    }
}
