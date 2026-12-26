use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput};
use crate::components::ui::phone_input::{PhoneInput, PhoneNumber};

const CARD: &str = "bg-card hairline-ring ring-border w-full min-w-0 max-w-sm rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const CODE_LENGTH: usize = 6;

const EXPECTED: &str = "246810";

const SEND_MS: u64 = 900;

const TICK_MS: u64 = 1000;

const WAIT_SECONDS: u32 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Number,
    Sending,
    Code,
    Done,
}

fn send_label_of(is_sending: bool) -> &'static str {
    if is_sending {
        return "Sending the code";
    }
    "Text me a code"
}

fn resend_label_of(left: u32) -> String {
    match left {
        0 => "Send a new code".to_string(),
        1 => "New code in 1 second".to_string(),
        _ => format!("New code in {left} seconds"),
    }
}

fn number_error_of(phone: &PhoneNumber, was_left: bool) -> Option<&'static str> {
    let is_short = !phone.is_empty() && !phone.is_complete();
    if was_left && is_short {
        return Some("This number looks too short.");
    }
    None
}

#[component]
pub fn PhoneInput01() -> impl IntoView {
    let phone = RwSignal::new(PhoneNumber::new("GB", ""));
    let was_left = RwSignal::new(false);
    let step = RwSignal::new(Step::Number);
    let code = RwSignal::new(String::new());
    let is_wrong = RwSignal::new(false);
    let left = RwSignal::new(0_u32);
    Effect::new(move |_| {
        if step.get() != Step::Sending {
            return;
        }
        let timer = start_timeout(
            move || {
                left.set(WAIT_SECONDS);
                step.set(Step::Code);
            },
            SEND_MS,
        );
        on_cleanup(move || timer.clear());
    });
    Effect::new(move |_| {
        let seconds = left.get();
        if seconds == 0 {
            return;
        }
        let timer = start_timeout(move || left.set(seconds - 1), TICK_MS);
        on_cleanup(move || timer.clear());
    });
    let send = move |event: ev::SubmitEvent| {
        event.prevent_default();
        was_left.set(true);
        if phone.with_untracked(PhoneNumber::is_complete) {
            step.set(Step::Sending);
        }
    };
    let check = move |entered: String| {
        if entered == EXPECTED {
            step.set(Step::Done);
            return;
        }
        is_wrong.set(true);
    };
    let restart = move |_: ev::MouseEvent| {
        code.set(String::new());
        is_wrong.set(false);
        step.set(Step::Number);
    };
    let is_sending = Signal::derive(move || step.get() == Step::Sending);
    let is_blocked = Signal::derive(move || is_sending.get() || phone.with(PhoneNumber::is_empty));
    let shown_number = move || phone.with(PhoneNumber::international);
    let number_error = MaybeProp::derive(move || {
        let error = phone.with(|phone| number_error_of(phone, was_left.get()));
        error.map(str::to_string)
    });
    let number_step = move || {
        view! {
            <form class="flex flex-col gap-4" novalidate=true on:submit=send>
                <div>
                    <h3 class="text-sm font-medium">"Add your phone number"</h3>
                    <p class="text-muted-foreground mt-1 text-[13px] text-pretty">
                        "The courier calls it only when nobody opens the door."
                    </p>
                </div>
                <PhoneInput
                    label="Phone number"
                    value=phone
                    error=number_error
                    disabled=is_sending
                    on_value_change=move |next: PhoneNumber| {
                        was_left.set(false);
                        phone.set(next);
                    }
                    on_blur=move |_: ev::FocusEvent| was_left.set(true)
                />
                <Button r#type="submit" size=ButtonSize::Lg disabled=is_blocked>
                    {move || send_label_of(is_sending.get())}
                </Button>
            </form>
        }
        .into_any()
    };
    let code_step = move || {
        let digits = (0..CODE_LENGTH).map(|position| {
            view! { <OtpFieldInput aria_label=format!("Digit {}", position + 1) /> }
        });
        view! {
            <div class="flex flex-col gap-4">
                <div>
                    <h3 class="text-sm font-medium">"Enter the code"</h3>
                    <p class="text-muted-foreground mt-1 text-[13px] text-pretty tabular-nums">
                        {move || {
                            format!(
                                "Sent to {}. In this demo the code is {EXPECTED}.",
                                shown_number(),
                            )
                        }}
                    </p>
                </div>
                <OtpField
                    length=CODE_LENGTH
                    value=code
                    on_value_change=move |next: String| {
                        is_wrong.set(false);
                        code.set(next);
                    }
                    on_value_complete=check
                    attr:aria-label="Code"
                >
                    {digits.collect_view()}
                </OtpField>
                <p role="alert" class="text-destructive-ink text-xs empty:hidden">
                    {move || is_wrong.get().then_some("This is not the code we sent.")}
                </p>
                <div class="flex flex-wrap gap-2">
                    <Button
                        variant=ButtonVariant::Outline
                        disabled=Signal::derive(move || left.get() != 0)
                        on_click=move |_: ev::MouseEvent| {
                            code.set(String::new());
                            left.set(WAIT_SECONDS);
                        }
                    >
                        {move || resend_label_of(left.get())}
                    </Button>
                    <Button variant=ButtonVariant::Ghost on_click=restart>
                        "Change the number"
                    </Button>
                </div>
            </div>
        }
        .into_any()
    };
    let done_step = move || {
        view! {
            <div class="flex flex-col items-center gap-3 text-center">
                <DrawnCheck tone=DrawnCheckTone::Success class="size-9" />
                <h3 class="text-sm font-medium tabular-nums">
                    {move || format!("{} is confirmed", shown_number())}
                </h3>
                <Button variant=ButtonVariant::Outline on_click=restart>
                    "Use another number"
                </Button>
            </div>
        }
        .into_any()
    };
    let page = Memo::new(move |_| match step.get() {
        Step::Sending => Step::Number,
        other => other,
    });
    let content = move || match page.get() {
        Step::Number | Step::Sending => number_step(),
        Step::Code => code_step(),
        Step::Done => done_step(),
    };
    view! {
        <section aria-label="Confirm your number" class=CARD>
            <AnimatedSize>{content}</AnimatedSize>
        </section>
    }
}
