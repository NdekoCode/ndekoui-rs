use dioxus::prelude::*;
use ndekoui_dioxus::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsTab as TabsTabPrimitive,
};

use crate::components::core::motion_number::MotionNumber;

use super::data::{METRICS, MetricId};
use super::overview_figures::MetricFigure;

const TAB: &str = "group/metric hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex min-w-0 cursor-pointer flex-col items-start gap-1 rounded-lg px-3 pt-2.5 pb-3.5 text-left transition-colors duration-150 outline-none focus-visible:ring-[3px] sm:px-4";

const LABEL: &str = "text-muted-foreground group-data-active/metric:text-foreground text-xs font-medium transition-colors duration-150";

const INDICATOR: &str = "bg-primary pointer-events-none absolute top-0 left-0 h-0.5 w-[calc(var(--active-tab-width)-1.5rem)] translate-x-[calc(var(--active-tab-left)+0.75rem)] translate-y-[calc(var(--active-tab-top)+var(--active-tab-height)-2px)] rounded-full transition-[translate,width] duration-300 ease-(--ease-out-quint) sm:w-[calc(var(--active-tab-width)-2rem)] sm:translate-x-[calc(var(--active-tab-left)+1rem)]";

fn metric_id_of(value: &str) -> Option<MetricId> {
    let metric = METRICS
        .iter()
        .find(|candidate| candidate.id.value() == value)?;
    Some(metric.id)
}

/// The figures band. Each cell is a tab that picks the figure the chart below draws.
#[component]
pub fn MetricStrip(
    figures: Vec<MetricFigure>,
    value: MetricId,
    on_value_change: EventHandler<MetricId>,
) -> Element {
    let tab_value = value.value();
    let change_value = move |next_value: String| {
        let Some(metric_id) = metric_id_of(&next_value) else {
            return;
        };
        on_value_change.call(metric_id);
    };
    rsx! {
        TabsPrimitive { value: "{tab_value}", on_value_change: change_value,
            TabsListPrimitive {
                aria_label: "Figure drawn in the chart",
                class: "relative grid grid-cols-2 gap-1 lg:grid-cols-4",
                for figure in figures.iter() {
                    TabsTabPrimitive {
                        key: "{figure.metric.label}",
                        value: figure.metric.id.value(),
                        class: TAB,
                        span { class: LABEL, "{figure.metric.label}" }
                        MotionNumber {
                            value: figure.total,
                            suffix: figure.metric.suffix,
                            class: "text-lg leading-7 font-semibold",
                        }
                        span { class: "text-muted-foreground text-xs text-pretty", "{figure.hint}" }
                    }
                }
                TabsIndicatorPrimitive { class: INDICATOR }
            }
        }
    }
}
