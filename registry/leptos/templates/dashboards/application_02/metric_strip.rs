use leptos::prelude::*;
use ndekoui_leptos::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsTab as TabsTabPrimitive,
};

use crate::components::core::motion_number::MotionNumber;

use super::data::{METRICS, MetricDefinition, MetricId};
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

fn total_at(figures: &[MetricFigure], index: usize) -> f64 {
    let figure = figures.get(index);
    let Some(figure) = figure else {
        return 0.0;
    };
    figure.total
}

fn hint_at(figures: &[MetricFigure], index: usize) -> String {
    let figure = figures.get(index);
    let Some(figure) = figure else {
        return String::new();
    };
    figure.hint.clone()
}

/// One cell of the band. The figures follow `METRICS`, so a cell keeps its place, and its
/// number rolls, when the period changes.
fn tab_of(
    index: usize,
    metric: &'static MetricDefinition,
    figures: Signal<Vec<MetricFigure>>,
) -> impl IntoView {
    let total = Signal::derive(move || figures.with(|current| total_at(current, index)));
    let hint = move || figures.with(|current| hint_at(current, index));
    view! {
        <TabsTabPrimitive value=metric.id.value() class=TAB>
            <span class=LABEL>{metric.label}</span>
            <MotionNumber
                value=total
                suffix=metric.suffix.to_string()
                class="text-lg leading-7 font-semibold"
            />
            <span class="text-muted-foreground text-xs text-pretty">{hint}</span>
        </TabsTabPrimitive>
    }
}

/// The figures band. Each cell is a tab that picks the figure the chart below draws.
#[component]
pub fn MetricStrip(
    #[prop(into)] figures: Signal<Vec<MetricFigure>>,
    #[prop(into)] value: Signal<MetricId>,
    on_value_change: Callback<MetricId>,
) -> impl IntoView {
    let tab_value = Signal::derive(move || {
        let current = value.get();
        current.value().to_string()
    });
    let change_value = move |next_value: String| {
        let Some(metric_id) = metric_id_of(&next_value) else {
            return;
        };
        on_value_change.run(metric_id);
    };
    let tabs = move || {
        let tabs = METRICS
            .iter()
            .enumerate()
            .map(|(index, metric)| tab_of(index, metric, figures));
        tabs.collect_view()
    };
    view! {
        <TabsPrimitive value=tab_value on_value_change=change_value>
            <TabsListPrimitive
                attr:aria-label="Figure drawn in the chart"
                class="relative grid grid-cols-2 gap-1 lg:grid-cols-4"
            >
                {tabs}
                <TabsIndicatorPrimitive class=INDICATOR />
            </TabsListPrimitive>
        </TabsPrimitive>
    }
}
