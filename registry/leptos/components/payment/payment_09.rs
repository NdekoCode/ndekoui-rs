use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::toast;
use ndekoui_leptos::toast::ToastOptions;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::words::count_of;
use crate::components::payment::parts::money::{MONEY, money_of_cents};
use crate::components::payment::parts::panel::{DetailRow, Panel, morph_state_of, use_work};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::ButtonSize;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::slider::Slider;

const CHANGE_MS: u64 = 1200;

const CYCLE_DAYS: i64 = 30;

const STARTING_DAYS_LEFT: f64 = 18.0;

const ROW: &str = "bg-foreground/[0.03] has-data-checked:bg-foreground/[0.07] flex cursor-pointer items-center gap-3 rounded-lg p-3 transition-colors duration-150";

struct Plan {
    id: &'static str,
    name: &'static str,
    detail: &'static str,
    cents: i64,
}

static PLANS: [Plan; 3] = [
    Plan {
        id: "solo",
        name: "Solo",
        detail: "1 person, 5 projects",
        cents: 1_200,
    },
    Plan {
        id: "studio",
        name: "Studio",
        detail: "8 people, 40 projects",
        cents: 2_900,
    },
    Plan {
        id: "fleet",
        name: "Fleet",
        detail: "50 people, no project limit",
        cents: 7_900,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Proration {
    credit: i64,
    charge: i64,
}

impl Proration {
    fn due(self) -> i64 {
        let difference = self.charge - self.credit;
        difference.max(0)
    }

    fn kept_credit(self) -> i64 {
        let difference = self.credit - self.charge;
        difference.max(0)
    }
}

fn plan_of(id: &str) -> &'static Plan {
    let plan = PLANS.iter().find(|plan| plan.id == id);
    plan.unwrap_or(&PLANS[0])
}

fn part_of(cents: i64, days: i64) -> i64 {
    let whole = cents * days;
    (whole + CYCLE_DAYS / 2) / CYCLE_DAYS
}

fn proration_of(current: &str, next: &str, days: i64) -> Proration {
    Proration {
        credit: part_of(plan_of(current).cents, days),
        charge: part_of(plan_of(next).cents, days),
    }
}

fn day_words_of(days: i64) -> String {
    let count = usize::try_from(days).unwrap_or(0);
    count_of(count, "day", None)
}

fn next_bill_of(proration: Proration, next: &str) -> i64 {
    let bill = plan_of(next).cents - proration.kept_credit();
    bill.max(0)
}

fn action_of(current: &str, next: &str) -> String {
    if current == next {
        return "This is your plan".to_string();
    }
    format!("Change to {}", plan_of(next).name)
}

fn note_of(proration: Proration) -> String {
    let kept = proration.kept_credit();
    if kept > 0 {
        let kept = money_of_cents(kept);
        return format!("Nothing to pay today. {kept} is taken off your next bill.");
    }
    "You pay only for the days that are left.".to_string()
}

fn plan_row(plan: &'static Plan, current: RwSignal<&'static str>) -> impl IntoView {
    view! {
        <label class=ROW>
            <RadioGroupItem value=plan.id />
            <span class="flex min-w-0 flex-1 flex-col">
                <span class="flex items-center gap-2 text-[13px] font-medium">
                    {plan.name}
                    <Show when=move || plan.id == current.get()>
                        <Badge variant=BadgeVariant::Secondary>"Current"</Badge>
                    </Show>
                </span>
                <span class="text-muted-foreground text-xs text-pretty">{plan.detail}</span>
            </span>
            <span class="text-[13px] tabular-nums">
                {money_of_cents(plan.cents)} <span class="text-muted-foreground">" a month"</span>
            </span>
        </label>
    }
}

#[component]
pub fn Payment09() -> impl IntoView {
    let current = RwSignal::new("studio");
    let picked = RwSignal::new("fleet".to_string());
    let days = RwSignal::new(STARTING_DAYS_LEFT);
    let is_changing = RwSignal::new(false);
    let days_left = move || days.get() as i64;
    let proration = Memo::new(move |_| proration_of(current.get(), &picked.get(), days_left()));
    let is_same = Signal::derive(move || picked.get() == current.get());
    let is_other = Signal::derive(move || !is_same.get());
    let thumb = Signal::derive(move || vec![days.get()]);
    let due = Signal::derive(move || proration.get().due() as f64 / 100.0);
    let hint = Signal::derive(move || {
        let left = day_words_of(days_left());
        format!("Billed on the 1st, {left} left in this month")
    });
    let charge_label = Signal::derive(move || {
        let name = plan_of(&picked.get()).name;
        format!("{name}, {}", day_words_of(days_left()))
    });
    let credit_label = Signal::derive(move || {
        let name = plan_of(current.get()).name;
        format!("{name}, not used")
    });
    let state = Signal::derive(move || morph_state_of(is_changing.get()));
    let labels = Signal::derive(move || {
        let idle_label = action_of(current.get(), &picked.get());
        MorphLabels::new(idle_label, "Changing the plan", "Changed")
    });

    use_work(is_changing, CHANGE_MS, move || {
        let plan = plan_of(&picked.get_untracked());
        current.set(plan.id);
        toast::success("Plan changed", ToastOptions::new());
    });

    let change = Callback::new(move |_: ev::MouseEvent| is_changing.set(true));
    let change_days = move |next: Vec<f64>| {
        let first = next.first().copied();
        days.set(first.unwrap_or(STARTING_DAYS_LEFT));
    };
    let rows = PLANS.iter().map(move |plan| plan_row(plan, current));

    view! {
        <Panel title="Change the plan" hint=hint>
            <RadioGroup
                attr:aria-label="Plan"
                class="flex flex-col gap-1.5"
                value=picked
                disabled=is_changing
                on_value_change=move |next: String| picked.set(next)
            >
                {rows.collect_view()}
            </RadioGroup>
            <div class="flex flex-col gap-2.5">
                <div class="flex items-baseline justify-between text-[13px]">
                    <span class="text-muted-foreground">"Days left when you change"</span>
                    <span class="tabular-nums">{days_left} " of " {CYCLE_DAYS}</span>
                </div>
                <Slider
                    value=thumb
                    min=1.0
                    max=30.0
                    step=1.0
                    thumb_labels=vec!["Days left".to_string()]
                    disabled=is_changing
                    on_value_change=change_days
                />
            </div>
            <Fold open=is_other>
                <div class="bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3">
                    <DetailRow label=charge_label>
                        {move || money_of_cents(proration.get().charge)}
                    </DetailRow>
                    <DetailRow label=credit_label>
                        {move || money_of_cents(-proration.get().credit)}
                    </DetailRow>
                    <DetailRow label="Due today">
                        <MotionNumber value=due format=MONEY class="font-medium" />
                    </DetailRow>
                    <DetailRow label="Next bill, on the 1st">
                        {move || money_of_cents(next_bill_of(proration.get(), &picked.get()))}
                    </DetailRow>
                    <p class="text-muted-foreground pt-1 text-xs text-pretty">
                        {move || note_of(proration.get())}
                    </p>
                </div>
            </Fold>
            <MorphButton
                state=state
                labels=labels
                size=ButtonSize::Lg
                class="w-full"
                disabled=is_same
                on_click=change
            />
        </Panel>
    }
}
