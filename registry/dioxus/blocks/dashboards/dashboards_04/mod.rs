pub mod cohort_model;
pub mod cohort_panel;
pub mod cohort_table;
pub mod data;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use self::cohort_model::shade_style_of;
use self::cohort_panel::CohortPanel;
use self::cohort_table::CohortTable;
use self::data::{COHORTS, DISPLAY_MODES, DisplayMode, INITIAL_SELECTION, REPORT};

const REPORT_SURFACE: &str = "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.03]";

const LEGEND_STOPS: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

/// The display mode a tab value names, if it names one.
fn mode_of(value: &str) -> Option<DisplayMode> {
    let option = DISPLAY_MODES.iter().find(|option| option.value == value)?;
    Some(option.id)
}

/// The tab value of a display mode.
fn value_of(mode: DisplayMode) -> &'static str {
    let option = DISPLAY_MODES.iter().find(|option| option.id == mode);
    let Some(option) = option else {
        return "";
    };
    option.value
}

fn cohort_count_label_of(count: usize) -> String {
    if count == 1 {
        return "1 weekly cohort".to_string();
    }
    format!("{count} weekly cohorts")
}

/// The scale of the shades, from none to all of the cohort still subscribed.
#[component]
fn ShadeLegend() -> Element {
    rsx! {
        div { class: "text-muted-foreground flex items-center gap-2 text-xs",
            span { "0%" }
            span { "aria-hidden": "true", class: "flex gap-0.5",
                for stop in LEGEND_STOPS {
                    span {
                        key: "{stop}",
                        style: shade_style_of(stop),
                        class: "hairline-ring ring-foreground/5 size-3 rounded-[3px]",
                    }
                }
            }
            span { "100% still subscribed" }
        }
    }
}

/// A retention report: weekly sign-up cohorts against the weeks since, shown as a share or as
/// customers, with the selected cell explained beside the grid.
#[component]
pub fn Dashboards04() -> Element {
    let mut mode = use_signal(|| DisplayMode::Percent);
    let mut selection = use_signal(|| INITIAL_SELECTION);
    let cohort_count = cohort_count_label_of(COHORTS.len());
    let mode_value = value_of(mode());
    let pick_mode = move |value: String| {
        let Some(picked) = mode_of(&value) else {
            return;
        };
        mode.set(picked);
    };
    let grid_class = cn(&[REPORT_SURFACE, "flex min-w-0 flex-col gap-3 p-3 sm:p-4"]);
    let panel_class = cn(&[REPORT_SURFACE, "p-4"]);
    rsx! {
        div { class: "bg-background text-foreground min-h-dvh w-full",
            div { class: "hairline-b border-border flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3 md:px-6",
                div { class: "flex min-w-0 flex-wrap items-baseline gap-x-2 gap-y-0.5",
                    h1 { class: "truncate text-lg font-semibold", "{REPORT.title}" }
                    span { class: "text-muted-foreground text-xs",
                        "{REPORT.workspace} · {cohort_count}"
                    }
                }
                div { class: "ms-auto",
                    Tabs { value: "{mode_value}", on_value_change: pick_mode,
                        TabsList {
                            variant: TabsListVariant::Segmented,
                            aria_label: "Show cells as",
                            for option in DISPLAY_MODES.iter() {
                                TabsTab {
                                    key: "{option.value}",
                                    value: option.value,
                                    "{option.label}"
                                }
                            }
                        }
                    }
                }
            }
            div { class: "mx-auto grid w-full max-w-6xl gap-4 px-4 py-5 md:px-6 lg:grid-cols-[minmax(0,1fr)_17rem]",
                section {
                    "aria-labelledby": "dashboards-04-grid-title",
                    class: grid_class,
                    div { class: "flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1 px-1",
                        h2 {
                            id: "dashboards-04-grid-title",
                            class: "text-sm font-medium",
                            "Still subscribed, by sign-up week"
                        }
                        span { class: "text-muted-foreground text-xs", "Illustrative figures" }
                    }
                    CohortTable {
                        mode: mode(),
                        selection: selection(),
                        on_select: move |next| selection.set(next),
                    }
                    div { class: "px-1", ShadeLegend {} }
                }
                section { "aria-label": "Selected cohort", class: panel_class,
                    CohortPanel { selection: selection() }
                }
            }
        }
    }
}
