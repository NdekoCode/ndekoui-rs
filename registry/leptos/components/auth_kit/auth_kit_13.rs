use leptos::ev;
use leptos::prelude::*;

use crate::components::auth_kit::parts::code_check::{CodeCheckField, use_code_check};
use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::ui::auth_card::{AuthCard, AuthHead, StepSwap, SubmitButton};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::qr_code::QrCode;

const PREVIEW_CODE: &str = "135790";

const SETUP_KEY: &str = "K7QXM2VD5TRB4HWC";

const SETUP_KEY_LABEL: &str = "K7QX M2VD 5TRB 4HWC";

const SETUP_URI: &str =
    "otpauth://totp/Halden:zola.mbeki@halden.example?secret=K7QXM2VD5TRB4HWC&issuer=Halden";

const STEP_NUMBER: &str = "bg-foreground/[0.06] flex size-6 shrink-0 items-center justify-center rounded-md text-xs font-medium tabular-nums";

fn key_of(is_done: bool) -> &'static str {
    if is_done {
        return "done";
    }
    "set-up"
}

#[component]
fn SetupStep(number: usize, #[prop(into)] title: String, children: Children) -> impl IntoView {
    view! {
        <li class="flex gap-3">
            <span aria-hidden="true" class=STEP_NUMBER>
                {number}
            </span>
            <div class="flex min-w-0 flex-1 flex-col gap-3 pt-0.5">
                <h3 class="text-[13px] font-medium text-pretty">{title}</h3>
                {children()}
            </div>
        </li>
    }
}

#[component]
pub fn AuthKit13() -> impl IntoView {
    let is_done = RwSignal::new(false);
    let check = use_code_check(PREVIEW_CODE, move || is_done.set(true));
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        check.submit();
    };
    let start_over = move |_: ()| {
        check.reset();
        is_done.set(false);
    };

    let done_step = move || {
        view! {
            <DoneStep
                title="Two-factor sign in is on"
                action="Set up again"
                on_action=start_over
            >
                "From now on we ask for a code from your app after your password."
            </DoneStep>
        }
        .into_any()
    };
    let set_up_step = move || {
        view! {
            <AuthHead title="Add an authenticator app">
                "It shows a new code every thirty seconds, even offline."
            </AuthHead>
            <form novalidate=true on:submit=submit class="flex flex-col gap-6">
                <ol class="flex flex-col gap-6">
                    <SetupStep number=1 title="Scan this code with your authenticator app">
                        <div class="flex flex-col gap-4 sm:flex-row sm:items-center">
                            <QrCode
                                value=SETUP_URI
                                label="QR code that adds Halden to your authenticator app"
                                class="hairline-ring ring-border size-44 self-center"
                            />
                            <div class="flex min-w-0 flex-1 flex-col gap-2">
                                <p class="text-muted-foreground text-xs text-pretty">
                                    "No camera at hand? Type this key in the app instead."
                                </p>
                                <div class="bg-foreground/[0.04] flex items-center gap-2 rounded-lg py-1.5 pr-1.5 pl-3">
                                    <code class="min-w-0 flex-1 font-mono text-xs break-words">
                                        {SETUP_KEY_LABEL}
                                    </code>
                                    <CopyButton text=SETUP_KEY label="Copy the setup key" />
                                </div>
                            </div>
                        </div>
                    </SetupStep>
                    <SetupStep number=2 title="Type the code the app shows now">
                        <div class="max-w-80">
                            <CodeCheckField check=check label="Six digit code" />
                        </div>
                    </SetupStep>
                </ol>
                <SubmitButton
                    label="Turn on two-factor sign in"
                    working_label="Checking the code"
                    is_working=Signal::derive(move || check.is_checking())
                />
            </form>
            <PreviewNote
                text="The setup key is made up. The code this preview accepts is"
                secret=PREVIEW_CODE
            />
        }
        .into_any()
    };
    let shown_step = move || match is_done.get() {
        true => done_step(),
        false => set_up_step(),
    };
    let step_key = Signal::derive(move || key_of(is_done.get()));

    view! {
        <AuthCard class="max-w-lg">
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthCard>
    }
}
