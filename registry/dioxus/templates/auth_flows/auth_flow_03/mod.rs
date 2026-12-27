pub mod choice_select;
pub mod choices;
pub mod data;
pub mod ending_steps;
pub mod invite_step;
pub mod parts;
pub mod plan_step;
pub mod rail;
pub mod rules;
pub mod session;
pub mod steps;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::Layers2Icon;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::StepSwap;

use self::data::{PRODUCT_NAME, Step};
use self::ending_steps::{DoneStep, PreparingStep};
use self::invite_step::InviteStep;
use self::parts::BrandLine;
use self::plan_step::PlanStep;
use self::rail::StageRail;
use self::session::use_onboarding;
use self::steps::{ChoiceStep, CodeStep, DetailsStep, OrganisationStep};

#[component]
pub fn AuthFlow03() -> Element {
    let session = use_onboarding();
    let step = session.step.cloned();
    let shown_step = match step {
        Step::Choice => rsx! {
            ChoiceStep { session }
        },
        Step::Details => rsx! {
            DetailsStep { session }
        },
        Step::Invite => rsx! {
            InviteStep { session }
        },
        Step::Plan => rsx! {
            PlanStep { session }
        },
        Step::Code => rsx! {
            CodeStep { session }
        },
        Step::Organisation => rsx! {
            OrganisationStep { session }
        },
        Step::Preparing => rsx! {
            PreparingStep { session }
        },
        Step::Done => rsx! {
            DoneStep { session }
        },
    };
    rsx! {
        div {
            "data-auth-page": "true",
            class: "bg-background text-foreground grid min-h-dvh w-full content-start lg:grid-cols-[17rem_minmax(0,1fr)] lg:content-stretch",
            header { class: "bg-sidebar flex items-center justify-between gap-6 px-4 py-4 lg:flex-col lg:items-start lg:justify-start lg:gap-12 lg:px-6 lg:py-6",
                BrandLine { name: PRODUCT_NAME,
                    Layers2Icon { class: "size-4" }
                }
                StageRail { step, way: session.way.cloned() }
            }
            main { class: "flex min-w-0 flex-col items-center px-4 py-10 sm:px-8 lg:justify-center",
                div { class: "w-full max-w-lg",
                    AnimatedSize { content_class: "relative",
                        StepSwap { step_key: step.key(), {shown_step} }
                    }
                }
            }
        }
    }
}
