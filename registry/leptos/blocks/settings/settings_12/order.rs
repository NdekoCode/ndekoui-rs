use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{MinusIcon, PlusIcon};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::segments::{Segment, Segments};

use super::model::{Billing, Order, PLANS, Plan, money_of};

const PLAN: &str = "has-[:focus-visible]:ring-ring/25 flex cursor-pointer items-center gap-3 rounded-lg px-3 py-3 transition-colors duration-150 has-[:focus-visible]:ring-[3px]";

fn plan_look_of(is_chosen: bool) -> &'static str {
    if is_chosen {
        return "bg-primary/10";
    }
    "hover:bg-foreground/[0.04]"
}

fn cycle_of(is_yearly: bool) -> &'static str {
    if is_yearly {
        return "yearly";
    }
    "monthly"
}

#[component]
fn PlanRow(plan: Plan, billing: RwSignal<Billing>) -> impl IntoView {
    let draft = Memo::new(move |_| billing.with(|billing| billing.draft));
    let is_current = Memo::new(move |_| billing.with(|billing| billing.is_current(plan)));
    let is_chosen = move || draft.get().plan == plan;
    let price = move || {
        let order = Order {
            plan,
            ..draft.get()
        };
        money_of(order.seat_cents())
    };
    view! {
        <label class=move || cn(&[PLAN, plan_look_of(is_chosen())])>
            <RadioGroupItem value=plan.label() attr:aria-label=plan.label() />
            <span class="min-w-0 flex-1">
                <span class="flex items-center gap-2 text-[13px] font-medium">
                    {plan.label()} <Show when=move || is_current.get()>
                        <Badge variant=BadgeVariant::Secondary>"Yours"</Badge>
                    </Show>
                </span>
                <span class="text-muted-foreground block truncate text-xs">{plan.hint()}</span>
            </span>
            <span class="shrink-0 text-right text-[13px] font-medium tabular-nums">
                {price}
                <span class="text-muted-foreground block text-xs font-normal">"each seat"</span>
            </span>
        </label>
    }
}

fn cycle_segments() -> Vec<Segment> {
    vec![
        Segment::new("monthly", "Monthly"),
        Segment::new("yearly", "Yearly, 20% less"),
    ]
}

#[component]
pub fn OrderForm(billing: RwSignal<Billing>) -> impl IntoView {
    let draft = Memo::new(move |_| billing.with(|billing| billing.draft));
    let cycle = Signal::derive(move || cycle_of(draft.get().is_yearly).to_string());
    let plan = Signal::derive(move || draft.get().plan.label().to_string());
    let cannot_add = Signal::derive(move || !billing.with(Billing::can_add_seat));
    let cannot_remove = Signal::derive(move || !billing.with(Billing::can_remove_seat));
    let is_paying = move || billing.with(|billing| billing.is_paying);
    let change_cycle = move |id: String| {
        billing.update(|billing| billing.draft.is_yearly = id == "yearly");
    };
    let change_plan = move |label: String| {
        if let Some(plan) = Plan::named(&label) {
            billing.update(|billing| billing.draft.plan = plan);
        }
    };
    let rows = move || {
        PLANS
            .into_iter()
            .map(|plan| view! { <PlanRow plan=plan billing=billing /> })
            .collect_view()
    };
    view! {
        <div inert=is_paying class="flex flex-col gap-5">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h2 class="text-sm font-medium">"Plan"</h2>
                <Segments
                    label="Paid"
                    value=cycle
                    segments=cycle_segments()
                    on_value_change=change_cycle
                />
            </div>
            <RadioGroup
                value=plan
                attr:aria-label="Plan"
                class="-mx-3 flex flex-col gap-0.5"
                on_value_change=change_plan
            >
                {rows()}
            </RadioGroup>
            <div class="flex items-center justify-between gap-3">
                <div>
                    <p class="text-[13px] font-medium">"Seats"</p>
                    <p class="text-muted-foreground text-xs">"6 people use one today"</p>
                </div>
                <div role="group" aria-label="Seats" class="flex items-center gap-1">
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::IconSm
                        disabled=cannot_remove
                        attr:aria-label="Remove a seat"
                        on_click=move |_| billing.update(Billing::remove_seat)
                    >
                        <MinusIcon />
                    </Button>
                    <output
                        aria-live="polite"
                        class="w-10 text-center text-sm font-semibold tabular-nums"
                    >
                        {move || draft.get().seats}
                    </output>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::IconSm
                        disabled=cannot_add
                        attr:aria-label="Add a seat"
                        on_click=move |_| billing.update(Billing::add_seat)
                    >
                        <PlusIcon />
                    </Button>
                </div>
            </div>
        </div>
    }
}

#[component]
fn Due(billing: RwSignal<Billing>) -> impl IntoView {
    let is_paying = Signal::derive(move || billing.with(|billing| billing.is_paying));
    let due = move || money_of(billing.with(Billing::due));
    let lines = move || {
        let lines = billing.with(Billing::lines).into_iter();
        lines
            .map(|(label, cents)| {
                view! {
                    <div class="flex justify-between gap-3">
                        <dt class="text-muted-foreground">{label}</dt>
                        <dd class="tabular-nums">{money_of(cents)}</dd>
                    </div>
                }
            })
            .collect_view()
    };
    view! {
        <dl class="flex flex-col gap-2 text-[13px] transition-opacity duration-200 starting:opacity-0">
            {lines} <div class="flex justify-between gap-3 font-medium">
                <dt>"Due today"</dt>
                <dd class="tabular-nums">{due}</dd>
            </div>
        </dl>
        <div class="flex flex-col gap-1.5">
            <Button
                disabled=is_paying
                attr:aria-busy=move || is_paying.get().to_string()
                on_click=move |_| billing.update(Billing::pay)
            >
                {move || billing.with(Billing::pay_label)}
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                disabled=is_paying
                on_click=move |_| billing.update(Billing::discard)
            >
                "Keep my plan"
            </Button>
        </div>
    }
}

#[component]
pub fn Summary(billing: RwSignal<Billing>) -> impl IntoView {
    let is_changed = Memo::new(move |_| billing.with(Billing::is_changed));
    let month = move || money_of(billing.with(|billing| billing.draft.month_cents()));
    let calm = || {
        view! {
            <p class="text-muted-foreground text-xs text-pretty">
                "Next payment on 1 January. Change the plan or the seats to see what is due today."
            </p>
        }
    };
    view! {
        <div class="bg-foreground/[0.03] flex flex-col gap-4 rounded-lg p-4">
            <div>
                <p class="text-muted-foreground text-xs">"Each month"</p>
                <p class="text-2xl font-semibold tabular-nums">{month}</p>
            </div>
            <Show when=move || is_changed.get() fallback=calm>
                <Due billing=billing />
            </Show>
        </div>
    }
}
