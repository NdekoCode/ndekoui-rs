pub mod code_field;
pub mod data;
pub mod device_prompt;
pub mod home;
pub mod parts;
pub mod password_field;
pub mod rules;
pub mod session;
pub mod steps;

use leptos::prelude::*;
use ndekoui_leptos::icons::HexagonIcon;

use crate::components::ui::auth_card::{AuthCard, StepSwap, SwapLabel};

use self::data::{PRODUCT_NAME, Step};
use self::device_prompt::DevicePrompt;
use self::home::HomeStep;
use self::parts::BrandLine;
use self::session::use_auth_session;
use self::steps::{
    AddPasskeyStep, ForgotStep, NewPasswordStep, ResetSentStep, SignInStep, SignUpStep, StartStep,
    TwoFactorStep, VerifyStep,
};

#[component]
pub fn AuthFlow02() -> impl IntoView {
    let session = use_auth_session();
    let step_key = Signal::derive(move || session.step.get().key());
    let footer_text = Signal::derive(move || session.step.get().footer().to_string());
    let shown_step = move || match session.step.get() {
        Step::Start => view! { <StartStep session=session /> }.into_any(),
        Step::SignIn => view! { <SignInStep session=session /> }.into_any(),
        Step::SignUp => view! { <SignUpStep session=session /> }.into_any(),
        Step::Verify => view! { <VerifyStep session=session /> }.into_any(),
        Step::TwoFactor => view! { <TwoFactorStep session=session /> }.into_any(),
        Step::Forgot => view! { <ForgotStep session=session /> }.into_any(),
        Step::ResetSent => view! { <ResetSentStep session=session /> }.into_any(),
        Step::NewPassword => view! { <NewPasswordStep session=session /> }.into_any(),
        Step::AddPasskey => view! { <AddPasskeyStep session=session /> }.into_any(),
        Step::Home => view! { <HomeStep session=session /> }.into_any(),
    };
    view! {
        <div
            data-auth-page="true"
            class="bg-sidebar text-foreground flex min-h-dvh w-full flex-col items-center gap-8 px-4 py-8"
        >
            <BrandLine name=PRODUCT_NAME>
                <HexagonIcon class="size-4" />
            </BrandLine>
            <main class="flex w-full flex-1 flex-col items-center justify-center">
                <AuthCard footer=move || view! { <SwapLabel text=footer_text /> }>
                    <StepSwap step_key=step_key>{shown_step}</StepSwap>
                </AuthCard>
            </main>
            <DevicePrompt session=session />
        </div>
    }
}
