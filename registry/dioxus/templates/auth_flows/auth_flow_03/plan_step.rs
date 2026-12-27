use dioxus::prelude::*;
use ndekoui_dioxus::icons::CheckIcon;

use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::switch::Switch;

use super::data::{PLANS, Plan, Step, bill_line_of, filled_count_of, plan_of, price_of};
use super::parts::StepTitle;
use super::session::Session;
use super::steps::BackButton;

const PLAN: &str = "bg-card hairline-ring ring-border hover:ring-foreground/20 has-data-checked:bg-primary/[0.05] has-data-checked:ring-primary/50 has-focus-visible:ring-ring/25 flex cursor-pointer flex-col gap-4 rounded-xl p-4 transition-[background-color,box-shadow,scale] duration-150 has-focus-visible:ring-[3px] active:scale-[0.99] motion-reduce:active:scale-100";

#[component]
fn PlanCard(plan: &'static Plan, is_yearly: bool) -> Element {
    let price = price_of(plan, is_yearly);
    rsx! {
        label { class: PLAN,
            span { class: "flex items-start justify-between gap-3",
                span { class: "flex flex-col gap-0.5",
                    span { class: "text-sm font-medium", "{plan.name}" }
                    span { class: "text-muted-foreground text-xs text-pretty", "{plan.line}" }
                }
                RadioGroupItem { value: plan.id }
            }
            span { class: "flex items-baseline gap-1.5",
                span { class: "text-2xl font-semibold tabular-nums",
                    Swap { swap_key: price.to_string(), "${price}" }
                }
                span { class: "text-muted-foreground text-xs", "a person, a month" }
            }
            span { class: "flex flex-col gap-1.5",
                for feature in plan.features {
                    span { key: "{feature}", class: "flex items-center gap-2 text-xs",
                        CheckIcon { class: "text-muted-foreground size-3.5" }
                        "{feature}"
                    }
                }
            }
        }
    }
}

#[component]
pub fn PlanStep(session: Session) -> Element {
    let mut plan = session.plan;
    let mut is_yearly = session.is_yearly;
    let people = filled_count_of(&session.invites.read()) + 1;
    let chosen = plan_of(&plan.read());
    let bill_line = bill_line_of(chosen, is_yearly(), people);
    rsx! {
        StepTitle { title: "Pick a plan", takes_focus: true, "Illustrative prices. You can change plan at any time." }
        label { class: "flex w-fit cursor-pointer items-center gap-2.5 text-[13px]",
            Switch {
                checked: is_yearly(),
                on_checked_change: move |next: bool| is_yearly.set(next),
            }
            "Pay by the year and save on each month"
        }
        RadioGroup {
            aria_label: "Plan",
            value: plan(),
            on_value_change: move |next: String| plan.set(next),
            class: "grid gap-3 sm:grid-cols-2",
            for option in PLANS.iter() {
                PlanCard { key: "{option.id}", plan: option, is_yearly: is_yearly() }
            }
        }
        p { aria_live: "polite", class: "text-[13px] font-medium tabular-nums", "{bill_line}" }
        div { class: "flex gap-2",
            BackButton { session, step: Step::Invite }
            Button {
                size: ButtonSize::Lg,
                class: "min-w-0 flex-1",
                onclick: move |_| session.prepare(),
                "Start with {chosen.name}"
            }
        }
    }
}
