pub mod code_field;
pub mod data;
pub mod device_prompt;
pub mod home;
pub mod parts;
pub mod password_field;
pub mod rules;
pub mod session;
pub mod steps;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::HexagonIcon;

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
pub fn AuthFlow02() -> Element {
    let session = use_auth_session();
    let step = session.step.cloned();
    let shown_step = match step {
        Step::Start => rsx! {
            StartStep { session }
        },
        Step::SignIn => rsx! {
            SignInStep { session }
        },
        Step::SignUp => rsx! {
            SignUpStep { session }
        },
        Step::Verify => rsx! {
            VerifyStep { session }
        },
        Step::TwoFactor => rsx! {
            TwoFactorStep { session }
        },
        Step::Forgot => rsx! {
            ForgotStep { session }
        },
        Step::ResetSent => rsx! {
            ResetSentStep { session }
        },
        Step::NewPassword => rsx! {
            NewPasswordStep { session }
        },
        Step::AddPasskey => rsx! {
            AddPasskeyStep { session }
        },
        Step::Home => rsx! {
            HomeStep { session }
        },
    };
    rsx! {
        div {
            "data-auth-page": "true",
            class: "bg-sidebar text-foreground flex min-h-dvh w-full flex-col items-center gap-8 px-4 py-8",
            BrandLine { name: PRODUCT_NAME,
                HexagonIcon { class: "size-4" }
            }
            main { class: "flex w-full flex-1 flex-col items-center justify-center",
                AuthCard {
                    footer: rsx! {
                        SwapLabel { text: step.footer() }
                    },
                    StepSwap { step_key: step.key(), {shown_step} }
                }
            }
            DevicePrompt { session }
        }
    }
}
