pub mod cell_mark;
pub mod comparison;
pub mod comparison_table;
pub mod data;
pub mod differences_switch;
pub mod plan_accordions;

use dioxus::prelude::*;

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
pub fn Pricing06() -> Element {
    let mut is_only_differences = use_signal(|| false);
    let mut open_plans = use_signal(open_at_start);
    let mut announcement = use_signal(String::new);
    // Only a person's flip is said: the demonstration flips the same state
    // in silence.
    let mut change_only_differences = move |is_on: bool| {
        is_only_differences.set(is_on);
        announcement.set(filter_summary_of(is_on));
    };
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
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    let is_on = is_only_differences();
    let shown_plans = open_plans();
    let message = announcement();
    rsx! {
        section { class: "@container",
            div {
                class: "mx-auto flex max-w-5xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24",
                "data-ndekoui-autoplay": autoplay.mark(),
                "data-ndekoui-kept-height": kept.mark(),
                onmounted: move |event| {
                    autoplay.on_mounted(event.clone());
                    kept.on_mounted(event);
                },
                div { class: "flex max-w-2xl flex-col gap-3",
                    h2 { class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                        "{SECTION.title}"
                    }
                    p { class: "text-muted-foreground text-base text-pretty", "{SECTION.description}" }
                }
                div { class: "hidden @3xl:block",
                    ComparisonTable {
                        is_only_differences: is_on,
                        on_only_differences_change: move |next: bool| change_only_differences(next),
                    }
                }
                div { class: "flex flex-col gap-4 @3xl:hidden",
                    DifferencesSwitch {
                        is_on,
                        on_change: move |next: bool| change_only_differences(next),
                        class: "bg-foreground/[0.04] rounded-xl px-4 py-3",
                    }
                    PlanAccordions {
                        is_only_differences: is_on,
                        open_plans: shown_plans,
                        on_open_plans_change: move |plans: Vec<PlanId>| open_plans.set(plans),
                    }
                }
                p { class: "text-muted-foreground text-xs", "{SECTION.footnote}" }
            }
            LiveRegion { message }
        }
    }
}
