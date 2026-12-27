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

use leptos::prelude::*;
use ndekoui_leptos::icons::Layers2Icon;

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
pub fn AuthFlow03() -> impl IntoView {
    let session = use_onboarding();
    let step_key = Signal::derive(move || session.step.get().key());
    let shown_step = move || match session.step.get() {
        Step::Choice => view! { <ChoiceStep session=session /> }.into_any(),
        Step::Details => view! { <DetailsStep session=session /> }.into_any(),
        Step::Invite => view! { <InviteStep session=session /> }.into_any(),
        Step::Plan => view! { <PlanStep session=session /> }.into_any(),
        Step::Code => view! { <CodeStep session=session /> }.into_any(),
        Step::Organisation => view! { <OrganisationStep session=session /> }.into_any(),
        Step::Preparing => view! { <PreparingStep session=session /> }.into_any(),
        Step::Done => view! { <DoneStep session=session /> }.into_any(),
    };
    view! {
        <div
            data-auth-page="true"
            class="bg-background text-foreground grid min-h-dvh w-full content-start lg:grid-cols-[17rem_minmax(0,1fr)] lg:content-stretch"
        >
            <header class="bg-sidebar flex items-center justify-between gap-6 px-4 py-4 lg:flex-col lg:items-start lg:justify-start lg:gap-12 lg:px-6 lg:py-6">
                <BrandLine name=PRODUCT_NAME>
                    <Layers2Icon class="size-4" />
                </BrandLine>
                <StageRail step=session.step way=session.way />
            </header>
            <main class="flex min-w-0 flex-col items-center px-4 py-10 sm:px-8 lg:justify-center">
                <div class="w-full max-w-lg">
                    <AnimatedSize content_class="relative">
                        <StepSwap step_key=step_key>{shown_step}</StepSwap>
                    </AnimatedSize>
                </div>
            </main>
        </div>
    }
}
