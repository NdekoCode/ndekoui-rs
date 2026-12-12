use leptos::prelude::*;
use ndekoui_leptos::icons::CheckIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chip::Chip;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

/// A plan of the page.
struct Plan {
    id: &'static str,
    name: &'static str,
    price: &'static str,
    features: [&'static str; 3],
}

static PLANS: [Plan; 2] = [
    Plan {
        id: "team",
        name: "Team",
        price: "$12",
        features: ["Up to 25 seats", "Shared dashboards", "Email support"],
    },
    Plan {
        id: "business",
        name: "Business",
        price: "$29",
        features: ["Unlimited seats", "Single sign-on", "Priority support"],
    },
];

const NAV_LINKS: [&str; 3] = ["Product", "Pricing", "Docs"];

fn team_button_of(edit_count: usize) -> &'static str {
    if edit_count >= 2 {
        return "Start free trial";
    }
    "Start trial"
}

fn button_label_of(plan: &Plan, edit_count: usize) -> &'static str {
    if plan.id == "team" {
        return team_button_of(edit_count);
    }
    "Talk to us"
}

fn is_most_chosen(plan: &Plan, edit_count: usize) -> bool {
    let is_team = plan.id == "team";
    let has_edit = edit_count >= 1;
    is_team && has_edit
}

fn button_variant_of(is_featured: bool) -> ButtonVariant {
    if is_featured {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

const BADGE_CLASS: &str = "transition-[opacity,scale] duration-200 ease-(--ease-out-strong) starting:scale-95 starting:opacity-0";

#[component]
fn PlanCard(plan: &'static Plan, edit_count: Signal<usize>) -> impl IntoView {
    let label = Signal::derive(move || button_label_of(plan, edit_count.get()).to_string());
    let shows_badge = move || is_most_chosen(plan, edit_count.get());
    let variant = Signal::derive(move || button_variant_of(shows_badge()));
    let features = move || {
        let rows = plan.features.iter().map(|feature| {
            view! {
                <li class="flex items-center gap-1.5">
                    <CheckIcon class="text-success-foreground size-3 shrink-0" />
                    {*feature}
                </li>
            }
        });
        rows.collect_view()
    };
    view! {
        <li class="bg-card hairline-ring ring-border flex flex-col gap-2 rounded-lg p-3">
            <div class="flex items-center justify-between gap-2">
                <span class="text-[13px] font-medium">{plan.name}</span>
                <Show when=shows_badge>
                    <Chip class=BADGE_CLASS>"Most chosen"</Chip>
                </Show>
            </div>
            <p class="flex items-baseline gap-1">
                <span class="text-xl font-semibold tabular-nums">{plan.price}</span>
                <span class="text-muted-foreground text-xs">"per seat, per month"</span>
            </p>
            <ul class="text-muted-foreground flex flex-col gap-1 text-xs">{features}</ul>
            <Button r#type="button" size=ButtonSize::Sm variant=variant class="mt-1 self-start">
                <Swap swap_key=label>{move || label.get()}</Swap>
            </Button>
        </li>
    }
}

/// A small pricing page drawn in HTML, so the preview is something an
/// agent could be building.
#[component]
pub fn PricingPage(
    /// How many edits the agent has made to the page so far.
    #[prop(into)]
    edit_count: Signal<usize>,
) -> impl IntoView {
    let links = move || {
        let spans = NAV_LINKS.iter().map(|link| view! { <span>{*link}</span> });
        spans.collect_view()
    };
    let cards = move || {
        let cards = PLANS
            .iter()
            .map(|plan| view! { <PlanCard plan=plan edit_count=edit_count /> });
        cards.collect_view()
    };
    view! {
        <div class="bg-background text-foreground flex h-full flex-col gap-4 p-3">
            <nav class="flex items-center gap-3">
                <CompanyMark seed="Larkfield" size=CompanyMarkSize::Sm />
                <span class="text-[13px] font-medium">"Larkfield"</span>
                <span class="text-muted-foreground ms-2 hidden items-center gap-3 text-xs @md:flex">
                    {links}
                </span>
                <span class="text-muted-foreground ms-auto text-xs">"Sign in"</span>
            </nav>
            <header class="flex flex-col gap-1">
                <h4 class="text-[15px] font-semibold text-balance @lg:text-lg">
                    "Simple pricing for small teams"
                </h4>
                <p class="text-muted-foreground text-xs">
                    "Change plans any time. Illustrative prices."
                </p>
            </header>
            <ul class="grid grid-cols-1 gap-2 @lg:grid-cols-2">{cards}</ul>
        </div>
    }
}
