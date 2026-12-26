use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::MonitorIcon;

use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{
    AuthCard, AuthHead, AuthMark, ErrorPresence, StepSwap, SubmitButton,
};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::otp_field::{OtpField, OtpFieldInput, OtpFieldSeparator, OtpValidation};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const CHECK_MS: u64 = 1000;

const CODE_LENGTH: usize = 8;

const SEPARATOR_AFTER: usize = 3;

const DEVICE_CODE: &str = "HLDN7K4P";

const DEVICE_CODE_LABEL: &str = "HLDN-7K4P";

const SCREEN: &str = "bg-foreground text-background flex flex-col items-center gap-1 rounded-lg px-4 py-5 text-center";

const DETAILS: [(&str, &str); 3] = [
    ("Device", "Living room TV"),
    ("Place", "Goma, DR Congo"),
    ("Asks for", "Watching your shared boards"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Code,
    Confirm,
    Allowed,
    Refused,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Code => "code",
        Step::Confirm => "confirm",
        Step::Allowed => "allowed",
        Step::Refused => "refused",
    }
}

fn slot_label_of(index: usize) -> String {
    let position = index + 1;
    format!("Character {position} of {CODE_LENGTH}")
}

fn code_problem_of(code: &str) -> Option<String> {
    if code.len() < CODE_LENGTH {
        return Some("Enter the eight characters on the screen".to_string());
    }
    if code != DEVICE_CODE {
        return Some("No device is waiting with this code".to_string());
    }
    None
}

fn slots_view() -> impl IntoView {
    let slots = (0..CODE_LENGTH).map(|index| {
        let is_separated = index == SEPARATOR_AFTER;
        view! {
            <OtpFieldInput aria_label=slot_label_of(index) class="size-7.5 sm:size-9" />
            {is_separated.then(|| view! { <OtpFieldSeparator /> })}
        }
    });
    slots.collect_view()
}

#[component]
pub fn AuthKit17() -> impl IntoView {
    let step = RwSignal::new(Step::Code);
    let code = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let is_checking = RwSignal::new(false);
    let finish = move || {
        is_checking.set(false);
        let problem = code.with_untracked(|code| code_problem_of(code));
        let is_right = problem.is_none();
        error.set(problem);
        if is_right {
            step.set(Step::Confirm);
        }
    };
    use_after(move || is_checking.get(), CHECK_MS, finish);

    let change_code = move |text: String| {
        code.set(text);
        error.set(None);
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let typed = code.get_untracked();
        let is_short = typed.len() < CODE_LENGTH;
        if is_short {
            error.set(code_problem_of(&typed));
            return;
        }
        is_checking.set(true);
    };
    let start_over = move |_: ()| {
        code.set(String::new());
        error.set(None);
        step.set(Step::Code);
    };
    let uppercase = Callback::new(move |text: String| text.to_ascii_uppercase());

    let has_error = Signal::derive(move || error.with(Option::is_some));
    let code_step = move || {
        view! {
            <AuthHead
                mark=|| view! { <AuthMark><MonitorIcon /></AuthMark> }
                title="Connect a device"
            >
                "Type the code it shows. You will not need your password on it."
            </AuthHead>
            <div class=SCREEN>
                <span class="text-xs opacity-70">"On the TV in this preview"</span>
                <span class="font-mono text-xl font-medium">{DEVICE_CODE_LABEL}</span>
            </div>
            <form novalidate=true on:submit=submit class="flex flex-col gap-4">
                <Field invalid=has_error class="gap-0">
                    <FieldLabel class="mb-1.5">"Code on the screen"</FieldLabel>
                    <OtpField
                        length=CODE_LENGTH
                        value=code
                        validation_type=OtpValidation::Alphanumeric
                        normalize_value=uppercase
                        autocomplete="off"
                        read_only=is_checking
                        on_value_change=change_code
                        on_value_complete=move |_: String| is_checking.set(true)
                        class="justify-between gap-1"
                    >
                        {slots_view()}
                    </OtpField>
                    <ErrorPresence error=error />
                </Field>
                <SubmitButton
                    label="Find the device"
                    working_label="Looking for it"
                    is_working=is_checking
                />
            </form>
        }
        .into_any()
    };
    let confirm_step = move || {
        let details = DETAILS.into_iter().map(|(term, detail)| {
            view! {
                <div class="flex items-start justify-between gap-4 px-3 py-2.5">
                    <dt class="text-muted-foreground shrink-0">{term}</dt>
                    <dd class="min-w-0 text-end font-medium text-pretty">{detail}</dd>
                </div>
            }
        });
        view! {
            <AuthHead title="Is this your device">
                "Allow it only if you are looking at it right now."
            </AuthHead>
            <dl class="hairline-ring ring-border divide-border divide-y rounded-lg text-[13px]">
                {details.collect_view()}
            </dl>
            <div class="flex flex-col gap-2">
                <Button
                    r#type="button"
                    size=ButtonSize::Lg
                    class="w-full"
                    on_click=move |_: ev::MouseEvent| step.set(Step::Allowed)
                >
                    "Allow this device"
                </Button>
                <StepAction on_action=move |_: ()| step.set(Step::Refused)>
                    "It is not mine"
                </StepAction>
            </div>
        }
        .into_any()
    };
    let allowed_step = move || {
        view! {
            <DoneStep
                title="Look at your TV"
                action="Connect another device"
                on_action=start_over
            >
                "It is signed in. You can disconnect it from your account at any time."
            </DoneStep>
        }
        .into_any()
    };
    let refused_step = move || {
        view! {
            <div role="status">
                <AuthHead
                    mark=|| view! { <StatusOrb tone=StatusOrbTone::Error /> }
                    title="Device refused"
                >
                    "The code no longer works. If somebody sent it to you, they wanted access to your account."
                </AuthHead>
            </div>
            <StepAction on_action=start_over>"Enter another code"</StepAction>
        }
        .into_any()
    };
    let shown_step = move || match step.get() {
        Step::Code => code_step(),
        Step::Confirm => confirm_step(),
        Step::Allowed => allowed_step(),
        Step::Refused => refused_step(),
    };
    let step_key = Signal::derive(move || key_of(step.get()));

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthCard>
    }
}
