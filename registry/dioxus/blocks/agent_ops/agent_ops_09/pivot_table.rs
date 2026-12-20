use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronRightIcon;
use ndekoui_dioxus::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};

use crate::components::lib::agent_run::{format_cost, format_duration, format_tokens};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{FieldId, MeasureId, value_brand_of};
use super::pivot::{
    Aggregation, PivotCell, PivotRow, PivotTable, ValueSpec, WellId, value_label_of,
};
use super::session::PivotAction;

/// One hue from pale to full, low to high.
const HEAT_CLASS: [&str; 4] = [
    "bg-chart-4/45 dark:bg-chart-4/10",
    "bg-chart-3/55 dark:bg-chart-3/15",
    "bg-chart-2/55 dark:bg-chart-2/25",
    "bg-chart-1/55 dark:bg-chart-1/35",
];

const COUNT_FORMAT: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

const SURFACE: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const HEAD_CELL: &str =
    "text-muted-foreground h-8 px-2.5 text-end text-xs font-medium whitespace-nowrap";

const ROW_HEAD: &str =
    "bg-card sticky left-0 z-10 h-8 max-w-44 ps-2.5 pe-3 text-start text-xs whitespace-nowrap";

const FIGURE: &str = "flex h-7 min-w-14 items-center justify-end rounded-[5px] px-2 text-xs tabular-nums transition-colors duration-300";

const GROUP_BUTTON: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.05] -ms-1.5 flex h-7 max-w-full cursor-pointer items-center gap-1 rounded-md ps-1 pe-2 font-medium transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px]";

const CHEVRON: &str = "text-muted-foreground size-3.5 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

const NEEDS_FIGURE_LINE: &str =
    "The table needs a figure. Drop Runs, Cost, Tokens or Duration in Values.";

fn count_text_of(value: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &COUNT_FORMAT);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

/// 12, $4.20, 48k, 1m 34s: each figure in the format of its measure.
pub fn format_value(spec: &ValueSpec, value: Option<f64>) -> String {
    let Some(value) = value else {
        return String::new();
    };
    if spec.aggregation == Aggregation::Count {
        return count_text_of(value);
    }
    match spec.measure {
        MeasureId::Cost => format_cost(value),
        MeasureId::Tokens => format_tokens(value),
        MeasureId::Duration => format_duration(value),
        MeasureId::Runs => count_text_of(value),
    }
}

fn heat_class_of(cell: PivotCell) -> &'static str {
    let Some(heat) = cell.heat else {
        return "";
    };
    let class = HEAT_CLASS.get(heat);
    class.copied().unwrap_or_default()
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-90";
    }
    "rotate-0"
}

fn indent_of(depth: usize) -> &'static str {
    if depth > 0 {
        return "ps-9";
    }
    ""
}

fn pressed_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.97] bg-foreground/[0.07]";
    }
    ""
}

fn strong_of(is_strong: bool) -> &'static str {
    if is_strong {
        return "font-medium";
    }
    ""
}

/// A leaf row's label is plain; a group row's is its button's.
fn plain_of(is_group: bool) -> &'static str {
    if is_group {
        return "";
    }
    "font-normal"
}

/// The figure of a cell, in the format of the value its column shows.
fn figure_text_of(cell: PivotCell, spec: Option<ValueSpec>) -> String {
    let Some(spec) = spec else {
        return String::new();
    };
    format_value(&spec, cell.value)
}

fn is_group_pressed(pressed: Option<&'static str>, key: &str) -> bool {
    let press_key = format!("group-{key}");
    pressed == Some(press_key.as_str())
}

/// `table.values[index % valueCount]`.
fn cycled_spec_of(values: &[ValueSpec], index: usize) -> Option<ValueSpec> {
    let count = values.len();
    if count == 0 {
        return None;
    }
    values.get(index % count).copied()
}

#[component]
fn ValueLabel(label: &'static str) -> Element {
    let brand = value_brand_of(label);

    rsx! {
        span { class: "flex min-w-0 items-center gap-1.5",
            if let Some(brand) = brand {
                BrandTile { brand, size: BrandTileSize::Sm }
            }
            span { class: "truncate", "{label}" }
        }
    }
}

#[component]
fn FigureCell(
    cell: PivotCell,
    #[props(!optional)] spec: Option<ValueSpec>,
    is_strong: bool,
) -> Element {
    let text = figure_text_of(cell, spec);
    let is_empty = cell.value.is_none();
    let class = cn(&[FIGURE, heat_class_of(cell), strong_of(is_strong)]);

    rsx! {
        td { class: "p-px",
            span { class,
                "{text}"
                if is_empty {
                    span { class: "sr-only", "No run" }
                }
            }
        }
    }
}

#[component]
fn BodyRow(
    row: PivotRow,
    values: Vec<ValueSpec>,
    has_columns: bool,
    is_folded: bool,
    is_pressed: bool,
    on_toggle_group: EventHandler<String>,
) -> Element {
    let head_class = cn(&[ROW_HEAD, indent_of(row.depth), plain_of(row.is_group)]);
    let button_class = cn(&[GROUP_BUTTON, pressed_of(is_pressed)]);
    let chevron_class = cn(&[CHEVRON, chevron_turn_of(!is_folded)]);
    let is_expanded = (!is_folded).to_string();
    let key = row.key.clone();
    let label = row.label;
    let cells = row.cells.iter().copied().enumerate();
    let totals = row.totals.iter().copied().enumerate();

    rsx! {
        tr { class: "transition-opacity duration-300 starting:opacity-0",
            th { scope: "row", class: head_class,
                if row.is_group {
                    button {
                        r#type: "button",
                        aria_expanded: is_expanded,
                        onclick: move |_| on_toggle_group.call(key.clone()),
                        class: button_class,
                        ChevronRightIcon { class: chevron_class }
                        ValueLabel { label }
                    }
                }
                if !row.is_group {
                    ValueLabel { label }
                }
            }
            for (index, cell) in cells {
                FigureCell {
                    key: "{index}",
                    cell,
                    spec: cycled_spec_of(&values, index),
                    is_strong: row.is_group,
                }
            }
            if has_columns {
                for (index, cell) in totals {
                    FigureCell {
                        key: "total-{index}",
                        cell,
                        spec: values.get(index).copied(),
                        is_strong: true,
                    }
                }
            }
        }
    }
}

#[component]
fn HeadRows(table: PivotTable) -> Element {
    let value_count = table.values.len();
    let has_value_row = table.has_columns && value_count > 1;
    let value_labels: Vec<String> = table.values.iter().map(value_label_of).collect();
    let mut row_span = 1;
    if has_value_row {
        row_span = 2;
    }
    let row_head_class = cn(&[ROW_HEAD, "text-muted-foreground align-bottom font-medium"]);
    let total_class = cn(&[HEAD_CELL, "text-foreground"]);
    let value_class = cn(&[HEAD_CELL, "font-normal"]);

    rsx! {
        thead {
            tr {
                th {
                    scope: "col",
                    rowspan: "{row_span}",
                    class: row_head_class,
                    "{table.row_header}"
                }
                if !table.has_columns {
                    for label in value_labels.iter() {
                        th { key: "{label}", scope: "col", class: HEAD_CELL, "{label}" }
                    }
                }
                if table.has_columns {
                    for column_key in table.column_keys.iter() {
                        th {
                            key: "{column_key}",
                            scope: "col",
                            colspan: "{value_count}",
                            class: HEAD_CELL,
                            "{column_key}"
                        }
                    }
                    th {
                        scope: "col",
                        colspan: "{value_count}",
                        class: total_class,
                        "Total"
                    }
                }
            }
            if has_value_row {
                tr {
                    for column_key in table.column_keys.iter() {
                        for label in value_labels.iter() {
                            th {
                                key: "{column_key}-{label}",
                                scope: "col",
                                class: value_class.clone(),
                                "{label}"
                            }
                        }
                    }
                    for label in value_labels.iter() {
                        th {
                            key: "total-{label}",
                            scope: "col",
                            class: value_class.clone(),
                            "{label}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn HeatLegend() -> Element {
    rsx! {
        p { class: "text-muted-foreground flex items-center gap-1.5 text-[11px]",
            "Low"
            span { "aria-hidden": "true", class: "flex gap-0.5",
                for heat in HEAT_CLASS {
                    span {
                        key: "{heat}",
                        class: cn(&["size-3 rounded-[3px]", heat]),
                    }
                }
            }
            "High"
        }
    }
}

/// A long table scrolls inside its own frame and its first column stays
/// in place.
#[component]
pub fn PivotTableView(
    table: PivotTable,
    title: String,
    collapsed: Vec<String>,
    #[props(!optional)] pressed: Option<&'static str>,
    on_action: EventHandler<PivotAction>,
) -> Element {
    let has_values = !table.values.is_empty();
    let has_records = table.record_count > 0;
    let empty_class = cn(&[SURFACE, "flex flex-col items-start gap-3 p-4"]);

    if !has_values {
        return rsx! {
            div { class: empty_class,
                p { class: "text-muted-foreground text-[13px]", {NEEDS_FIGURE_LINE} }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| {
                        on_action
                            .call(PivotAction::Placed {
                                field: FieldId::Measure(MeasureId::Runs),
                                well: WellId::Values,
                                is_drop: false,
                            })
                    },
                    "Count the runs"
                }
            }
        };
    }

    if !has_records {
        return rsx! {
            div { class: empty_class,
                p { class: "text-muted-foreground text-[13px]", "No run matches these filters" }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_action.call(PivotAction::FiltersCleared),
                    "Remove the filters"
                }
            }
        };
    }

    let frame_class = cn(&[SURFACE, "relative overflow-x-auto p-1.5"]);
    let total_class = cn(&[ROW_HEAD, "font-medium"]);
    let grand_cells = table.grand_cells.iter().copied().enumerate();
    let grand_totals = table.grand_totals.iter().copied().enumerate();

    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: frame_class,
                table { class: "w-full border-separate border-spacing-0",
                    caption { class: "sr-only", "{title}" }
                    HeadRows { table: table.clone() }
                    tbody {
                        for row in table.rows.iter() {
                            BodyRow {
                                key: "{row.key}",
                                row: row.clone(),
                                values: table.values.clone(),
                                has_columns: table.has_columns,
                                is_folded: collapsed.contains(&row.key),
                                is_pressed: is_group_pressed(pressed, &row.key),
                                on_toggle_group: move |key: String| on_action.call(PivotAction::GroupToggled(key)),
                            }
                        }
                    }
                    tfoot {
                        tr {
                            th { scope: "row", class: total_class, "Total" }
                            for (index, cell) in grand_cells {
                                FigureCell {
                                    key: "{index}",
                                    cell,
                                    spec: cycled_spec_of(&table.values, index),
                                    is_strong: true,
                                }
                            }
                            if table.has_columns {
                                for (index, cell) in grand_totals {
                                    FigureCell {
                                        key: "total-{index}",
                                        cell,
                                        spec: table.values.get(index).copied(),
                                        is_strong: true,
                                    }
                                }
                            }
                        }
                    }
                }
            }
            HeatLegend {}
        }
    }
}
