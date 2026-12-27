pub mod aside;
pub mod code_field;
pub mod data;
pub mod home;
pub mod parts;
pub mod password_field;
pub mod rules;
pub mod session;
pub mod steps;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArchiveIcon;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::StepSwap;

use self::aside::FlowAside;
use self::data::{PRODUCT_NAME, Step};
use self::home::HomeScreen;
use self::parts::BrandLine;
use self::session::use_auth_session;
use self::steps::{
    ForgotStep, NewPasswordStep, ResetSentStep, SignInStep, SignUpStep, TwoFactorStep, VerifyStep,
};

#[component]
pub fn AuthFlow01() -> Element {
    let session = use_auth_session();
    let step = session.step.cloned();
    if step == Step::Home {
        return rsx! {
            HomeScreen { session }
        };
    }
    let shown_step = match step {
        Step::SignIn | Step::Home => rsx! {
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
    };
    rsx! {
        div {
            "data-auth-page": "true",
            class: "bg-background text-foreground grid min-h-dvh w-full p-2 lg:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]",
            main { class: "flex flex-col gap-10 px-4 py-4 sm:px-8 sm:py-6",
                BrandLine { name: PRODUCT_NAME,
                    ArchiveIcon { class: "size-4" }
                }
                div { class: "flex flex-1 flex-col sm:items-center sm:justify-center",
                    div { class: "w-full max-w-sm",
                        AnimatedSize { content_class: "relative",
                            StepSwap { step_key: step.key(), {shown_step} }
                        }
                    }
                }
            }
            FlowAside { step }
        }
    }
}
