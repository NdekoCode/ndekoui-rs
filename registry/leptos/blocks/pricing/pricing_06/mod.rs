pub mod cell_mark;
pub mod comparison;
pub mod comparison_table;
pub mod data;
pub mod differences_switch;
pub mod plan_accordions;

use leptos::html::Div;
use leptos::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::ui::live_region::LiveRegion;

use self::comparison::filter_summary_of;
use self::comparison_table::ComparisonTable;
use self::data::{PlanId, SECTION};
use self::differences_switch::DifferencesSwitch;
use self::plan_accordions::PlanAccordions;

/// On a narrow page the featured plan starts open, so its rows are there
/// when the page is reached.
const OPEN_AT_START: [PlanId; 1] = [PlanId::Studio];

const LOOP_AFTER_MS: f64 = 2600.0;

fn open_at_start() -> Vec<PlanId> {
    OPEN_AT_START.to_vec()
}

/// A comparison of every plan, feature by feature: a table with a sticky
/// header on a wide page, one accordion per plan on a narrow one, and an
/// Only differences switch that folds away the rows every plan shares.
#[component]
pub fn Pricing06() -> impl IntoView {
    let is_only_differences = RwSignal::new(false);
    let open_plans = RwSignal::new(open_at_start());
    let announcement = RwSignal::new(String::new());
    // Only a person's flip is said: the demonstration flips the same state
    // in silence.
    let change_only_differences = Callback::new(move |is_on: bool| {
        is_only_differences.set(is_on);
        announcement.set(filter_summary_of(is_on));
    });
    let change_open_plans = Callback::new(move |plans: Vec<PlanId>| open_plans.set(plans));
    let start_over = move || {
        is_only_differences.set(false);
        open_plans.set(open_at_start());
    };
    let steps = vec![
        AutoplayStep::new(2200.0, move || is_only_differences.set(true)),
        AutoplayStep::new(1700.0, move || open_plans.set(vec![PlanId::Agency])),
        AutoplayStep::new(2600.0, move || is_only_differences.set(false)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(start_over);
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    view! {
        <section class="@container">
            <div
                node_ref=autoplay.node_ref
                class="mx-auto flex max-w-5xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24"
            >
                <div class="flex max-w-2xl flex-col gap-3">
                    <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">
                        {SECTION.title}
                    </h2>
                    <p class="text-muted-foreground text-base text-pretty">{SECTION.description}</p>
                </div>
                <div class="hidden @3xl:block">
                    <ComparisonTable
                        is_only_differences=is_only_differences
                        on_only_differences_change=change_only_differences
                    />
                </div>
                <div class="flex flex-col gap-4 @3xl:hidden">
                    <DifferencesSwitch
                        is_on=is_only_differences
                        on_change=change_only_differences
                        class="bg-foreground/[0.04] rounded-xl px-4 py-3"
                    />
                    <PlanAccordions
                        is_only_differences=is_only_differences
                        open_plans=open_plans
                        on_open_plans_change=change_open_plans
                    />
                </div>
                <p class="text-muted-foreground text-xs">{SECTION.footnote}</p>
            </div>
            <LiveRegion message=announcement />
        </section>
    }
}
