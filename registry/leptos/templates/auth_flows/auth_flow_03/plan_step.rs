use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::CheckIcon;

use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::switch::Switch;

use super::data::{PLANS, Plan, Step, bill_line_of, filled_count_of, plan_of, price_of};
use super::parts::StepTitle;
use super::session::Session;
use super::steps::BackButton;

const PLAN: &str = "bg-card hairline-ring ring-border hover:ring-foreground/20 has-data-checked:bg-primary/[0.05] has-data-checked:ring-primary/50 has-focus-visible:ring-ring/25 flex cursor-pointer flex-col gap-4 rounded-xl p-4 transition-[background-color,box-shadow,scale] duration-150 has-focus-visible:ring-[3px] active:scale-[0.99] motion-reduce:active:scale-100";

fn feature_view(feature: &'static str) -> impl IntoView {
    view! {
        <span class="flex items-center gap-2 text-xs">
            <CheckIcon class="text-muted-foreground size-3.5" />
            {feature}
        </span>
    }
}

#[component]
fn PlanCard(plan: &'static Plan, is_yearly: RwSignal<bool>) -> impl IntoView {
    let price = Signal::derive(move || price_of(plan, is_yearly.get()));
    let price_key = Signal::derive(move || price.get().to_string());
    view! {
        <label class=PLAN>
            <span class="flex items-start justify-between gap-3">
                <span class="flex flex-col gap-0.5">
                    <span class="text-sm font-medium">{plan.name}</span>
                    <span class="text-muted-foreground text-xs text-pretty">{plan.line}</span>
                </span>
                <RadioGroupItem value=plan.id />
            </span>
            <span class="flex items-baseline gap-1.5">
                <span class="text-2xl font-semibold tabular-nums">
                    <Swap swap_key=price_key>{move || format!("${}", price.get())}</Swap>
                </span>
                <span class="text-muted-foreground text-xs">"a person, a month"</span>
            </span>
            <span class="flex flex-col gap-1.5">
                {plan.features.map(feature_view).collect_view()}
            </span>
        </label>
    }
}

#[component]
pub fn PlanStep(session: Session) -> impl IntoView {
    let plan = session.plan;
    let is_yearly = session.is_yearly;
    let chosen = Signal::derive(move || plan.with(|id| plan_of(id)));
    let bill_line = move || {
        let people = session.invites.with(|invites| filled_count_of(invites)) + 1;
        bill_line_of(chosen.get(), is_yearly.get(), people)
    };
    let cards = PLANS
        .iter()
        .map(move |option| view! { <PlanCard plan=option is_yearly=is_yearly /> });
    view! {
        <StepTitle title="Pick a plan" takes_focus=true>
            "Illustrative prices. You can change plan at any time."
        </StepTitle>
        <label class="flex w-fit cursor-pointer items-center gap-2.5 text-[13px]">
            <Switch checked=is_yearly on_checked_change=move |next: bool| is_yearly.set(next) />
            "Pay by the year and save on each month"
        </label>
        <RadioGroup
            attr:aria-label="Plan"
            value=plan
            on_value_change=move |next: String| plan.set(next)
            class="grid gap-3 sm:grid-cols-2"
        >
            {cards.collect_view()}
        </RadioGroup>
        <p aria-live="polite" class="text-[13px] font-medium tabular-nums">
            {bill_line}
        </p>
        <div class="flex gap-2">
            <BackButton session=session step=Step::Invite />
            <Button
                size=ButtonSize::Lg
                class="min-w-0 flex-1"
                on_click=move |_: ev::MouseEvent| session.prepare()
            >
                {move || format!("Start with {}", chosen.get().name)}
            </Button>
        </div>
    }
}
