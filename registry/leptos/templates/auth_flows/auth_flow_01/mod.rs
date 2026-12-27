pub mod aside;
pub mod code_field;
pub mod data;
pub mod home;
pub mod parts;
pub mod password_field;
pub mod rules;
pub mod session;
pub mod steps;

use leptos::prelude::*;
use ndekoui_leptos::icons::ArchiveIcon;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::StepSwap;

use self::aside::FlowAside;
use self::data::{PRODUCT_NAME, Step};
use self::home::HomeScreen;
use self::parts::BrandLine;
use self::session::{Session, use_auth_session};
use self::steps::{
    ForgotStep, NewPasswordStep, ResetSentStep, SignInStep, SignUpStep, TwoFactorStep, VerifyStep,
};

#[component]
fn SignedOut(session: Session) -> impl IntoView {
    let step_key = Signal::derive(move || session.step.get().key());
    let shown_step = move || match session.step.get() {
        Step::SignIn | Step::Home => view! { <SignInStep session=session /> }.into_any(),
        Step::SignUp => view! { <SignUpStep session=session /> }.into_any(),
        Step::Verify => view! { <VerifyStep session=session /> }.into_any(),
        Step::TwoFactor => view! { <TwoFactorStep session=session /> }.into_any(),
        Step::Forgot => view! { <ForgotStep session=session /> }.into_any(),
        Step::ResetSent => view! { <ResetSentStep session=session /> }.into_any(),
        Step::NewPassword => view! { <NewPasswordStep session=session /> }.into_any(),
    };
    view! {
        <div
            data-auth-page="true"
            class="bg-background text-foreground grid min-h-dvh w-full p-2 lg:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]"
        >
            <main class="flex flex-col gap-10 px-4 py-4 sm:px-8 sm:py-6">
                <BrandLine name=PRODUCT_NAME>
                    <ArchiveIcon class="size-4" />
                </BrandLine>
                <div class="flex flex-1 flex-col sm:items-center sm:justify-center">
                    <div class="w-full max-w-sm">
                        <AnimatedSize content_class="relative">
                            <StepSwap step_key=step_key>{shown_step}</StepSwap>
                        </AnimatedSize>
                    </div>
                </div>
            </main>
            <FlowAside step=session.step />
        </div>
    }
}

#[component]
pub fn AuthFlow01() -> impl IntoView {
    let session = use_auth_session();
    let is_home = Memo::new(move |_| session.step.get() == Step::Home);
    move || {
        if is_home.get() {
            return view! { <HomeScreen session=session /> }.into_any();
        }
        view! { <SignedOut session=session /> }.into_any()
    }
}
