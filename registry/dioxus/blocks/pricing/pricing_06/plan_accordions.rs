use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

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

fn price_line_of(plan: &Plan) -> String {
    let price = format_price(plan.price);
    let price_note = plan.price_note;
    format!("{price} {price_note}")
}

fn values_of(plans: &[PlanId]) -> Vec<String> {
    let values = plans.iter().map(|plan| plan_value_of(*plan));
    values.map(str::to_string).collect()
}

#[component]
fn PlanRow(
    row: &'static Row,
    plan: &'static Plan,
    presence: PresenceRow,
    motion: PresenceMotion,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let cell = row.cells.of(plan.id);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex items-center justify-between gap-3 py-1.5",
                span { class: "min-w-0 text-pretty", "{row.feature}" }
                span { class: "shrink-0 text-end",
                    CellMark { cell }
                }
            }
        }
    }
}

#[component]
fn PlanGroup(
    group: &'static Group,
    plan: &'static Plan,
    is_only_differences: bool,
    motion: PresenceMotion,
) -> Element {
    let rows = visible_rows_of(group, is_only_differences);
    let has_rows = !rows.is_empty();
    let title = use_presence(has_rows, motion);
    let list = use_presence_list(&rows, row_key_of, PresenceMode::Sync);
    let shown_rows = list.rows();
    rsx! {
        if title.is_mounted() {
            h4 {
                class: "text-foreground overflow-hidden text-[13px] font-medium",
                style: title.style(),
                "data-ndekoui-presence": title.mark(),
                onmounted: move |event| title.on_mounted(event),
                span { class: "block pt-3 pb-1", "{group.title}" }
            }
        }
        ul { class: "text-foreground flex flex-col",
            for row in shown_rows {
                PlanRow {
                    key: "{row.key}",
                    row: row.item,
                    plan,
                    presence: row.presence,
                    motion,
                }
            }
        }
    }
}

/// On a narrow page each plan opens on its own, with the same rows folding
/// away on demand.
#[component]
pub fn PlanAccordions(
    is_only_differences: bool,
    open_plans: Vec<PlanId>,
    on_open_plans_change: EventHandler<Vec<PlanId>>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let value = values_of(&open_plans);
    let change_open_plans = move |values: Vec<String>| {
        let plans = values.iter().filter_map(|value| plan_id_of(value));
        let ids = plans.collect::<Vec<_>>();
        on_open_plans_change.call(ids);
    };
    rsx! {
        Accordion { value, on_value_change: change_open_plans, class: ACCORDION,
            for plan in PLANS {
                AccordionItem {
                    key: "{plan.name}",
                    value: plan_value_of(plan.id),
                    class: "relative isolate px-4",
                    if plan.is_featured {
                        Wash {}
                    }
                    AccordionTrigger { class: "py-4",
                        span { class: "flex min-w-0 flex-col gap-0.5",
                            span { class: "text-sm", "{plan.name}" }
                            span { class: "text-muted-foreground text-xs font-normal tabular-nums",
                                {price_line_of(plan)}
                            }
                        }
                    }
                    AccordionContent { class: "pb-4 text-[13px]",
                        for group in GROUPS {
                            PlanGroup {
                                key: "{group.id}",
                                group,
                                plan,
                                is_only_differences,
                                motion,
                            }
                        }
                        Button {
                            size: ButtonSize::Sm,
                            variant: action_variant_of(plan),
                            href: "#",
                            class: "mt-4",
                            "{plan.action}"
                        }
                    }
                }
            }
        }
    }
}
