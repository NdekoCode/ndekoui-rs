use leptos::prelude::*;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::wash::Wash;

use super::cell_mark::CellMark;
use super::comparison::{action_variant_of, format_price, visible_rows_of};
use super::data::{GROUPS, Group, PLANS, Plan, PlanId, Row};

const ACCORDION: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The value an accordion item takes for a plan.
fn plan_value_of(plan: PlanId) -> &'static str {
    match plan {
        PlanId::Solo => "solo",
        PlanId::Studio => "studio",
        PlanId::Agency => "agency",
    }
}

fn plan_id_of(value: &str) -> Option<PlanId> {
    let plan = PLANS.iter().find(|plan| plan_value_of(plan.id) == value)?;
    Some(plan.id)
}

fn row_key_of(row: &&'static Row) -> &'static str {
    row.id
}

#[component]
fn PlanRow(
    row: &'static Row,
    plan: &'static Plan,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let cell = row.cells.of(plan.id);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex items-center justify-between gap-3 py-1.5">
                <span class="min-w-0 text-pretty">{row.feature}</span>
                <span class="shrink-0 text-end">
                    <CellMark cell=cell />
                </span>
            </div>
        </li>
    }
}

#[component]
fn PlanGroup(
    group: &'static Group,
    plan: &'static Plan,
    is_only_differences: Signal<bool>,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let rows = Signal::derive(move || visible_rows_of(group, is_only_differences.get()));
    let has_rows = Signal::derive(move || rows.with(|rows| !rows.is_empty()));
    let title = use_presence(has_rows, motion);
    let list = use_presence_list(rows, row_key_of, PresenceMode::Sync);
    view! {
        <Show when=move || title.is_mounted()>
            <h4
                class="text-foreground overflow-hidden text-[13px] font-medium"
                style=move || title.style()
                node_ref=title.node()
            >
                <span class="block pt-3 pb-1">{group.title}</span>
            </h4>
        </Show>
        <ul class="text-foreground flex flex-col">
            <For each=move || list.rows() key=|row| row.key let:row>
                <PlanRow row=row.item plan=plan presence=row.presence motion=motion />
            </For>
        </ul>
    }
}

#[component]
fn PlanItem(
    plan: &'static Plan,
    is_only_differences: Signal<bool>,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let price = format_price(plan.price);
    let price_note = plan.price_note;
    let price_line = format!("{price} {price_note}");
    let groups = move || {
        GROUPS
            .iter()
            .map(|group| {
                view! {
                    <PlanGroup
                        group=group
                        plan=plan
                        is_only_differences=is_only_differences
                        motion=motion
                    />
                }
            })
            .collect_view()
    };
    view! {
        <AccordionItem value=plan_value_of(plan.id) class="relative isolate px-4">
            {plan.is_featured.then(|| view! { <Wash /> })}
            <AccordionTrigger class="py-4">
                <span class="flex min-w-0 flex-col gap-0.5">
                    <span class="text-sm">{plan.name}</span>
                    <span class="text-muted-foreground text-xs font-normal tabular-nums">
                        {price_line}
                    </span>
                </span>
            </AccordionTrigger>
            <AccordionContent class="pb-4 text-[13px]">
                {groups}
                <Button
                    size=ButtonSize::Sm
                    variant=action_variant_of(plan)
                    href="#"
                    class="mt-4"
                >
                    {plan.action}
                </Button>
            </AccordionContent>
        </AccordionItem>
    }
}

/// On a narrow page each plan opens on its own, with the same rows folding
/// away on demand.
#[component]
pub fn PlanAccordions(
    #[prop(into)] is_only_differences: Signal<bool>,
    #[prop(into)] open_plans: Signal<Vec<PlanId>>,
    on_open_plans_change: Callback<Vec<PlanId>>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let value = Signal::derive(move || {
        let plans = open_plans.get();
        let values = plans.into_iter().map(plan_value_of);
        values.map(str::to_string).collect::<Vec<_>>()
    });
    let change_open_plans = Callback::new(move |values: Vec<String>| {
        let plans = values.iter().filter_map(|value| plan_id_of(value));
        let ids = plans.collect::<Vec<_>>();
        on_open_plans_change.run(ids);
    });
    let items = move || {
        PLANS
            .iter()
            .map(|plan| {
                view! {
                    <PlanItem plan=plan is_only_differences=is_only_differences motion=motion />
                }
            })
            .collect_view()
    };
    view! {
        <Accordion value=value on_value_change=change_open_plans class=ACCORDION>
            {items}
        </Accordion>
    }
}
