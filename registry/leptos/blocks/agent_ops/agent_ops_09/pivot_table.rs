use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronRightIcon;
use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};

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

/// `table.values[index % valueCount]`.
fn cycled_spec_of(values: &[ValueSpec], index: usize) -> Option<ValueSpec> {
    let count = values.len();
    if count == 0 {
        return None;
    }
    values.get(index % count).copied()
}

fn indexes_of(count: usize) -> Vec<usize> {
    (0..count).collect()
}

fn cell_at(cells: &[PivotCell], index: usize) -> PivotCell {
    let cell = cells.get(index);
    cell.copied().unwrap_or_default()
}

fn row_by_key(table: &PivotTable, key: &str) -> Option<PivotRow> {
    let found = table.rows.iter().find(|row| row.key == key);
    found.cloned()
}

#[component]
fn ValueLabel(label: &'static str) -> impl IntoView {
    let brand = value_brand_of(label);
    let tile = brand.map(|brand| view! { <BrandTile brand=brand size=BrandTileSize::Sm /> });

    view! {
        <span class="flex min-w-0 items-center gap-1.5">
            {tile}
            <span class="truncate">{label}</span>
        </span>
    }
}

#[component]
fn FigureCell(
    #[prop(into)] cell: Signal<PivotCell>,
    #[prop(into)] spec: Signal<Option<ValueSpec>>,
    #[prop(into)] is_strong: Signal<bool>,
) -> impl IntoView {
    let text = move || figure_text_of(cell.get(), spec.get());
    let is_empty = move || cell.get().value.is_none();
    let class = move || {
        let heat = heat_class_of(cell.get());
        let strong = strong_of(is_strong.get());
        cn(&[FIGURE, heat, strong])
    };

    view! {
        <td class="p-px">
            <span class=class>
                {text}
                <Show when=is_empty>
                    <span class="sr-only">"No run"</span>
                </Show>
            </span>
        </td>
    }
}

/// The figure cells of one line, kept in place by their index so their
/// shade eases when the figures change.
fn figure_cells(
    cells: Signal<Vec<PivotCell>>,
    values: Signal<Vec<ValueSpec>>,
    is_strong: Signal<bool>,
) -> impl IntoView {
    let indexes = move || cells.with(|current| indexes_of(current.len()));
    view! {
        <For each=indexes key=|index| *index let:index>
            <FigureCell
                cell=Signal::derive(move || cells.with(|current| cell_at(current, index)))
                spec=Signal::derive(move || values.with(|current| cycled_spec_of(current, index)))
                is_strong=is_strong
            />
        </For>
    }
}

/// The totals of one line, one per value, after its cells.
fn total_cells(totals: Signal<Vec<PivotCell>>, values: Signal<Vec<ValueSpec>>) -> impl IntoView {
    let indexes = move || totals.with(|current| indexes_of(current.len()));
    view! {
        <For each=indexes key=|index| *index let:index>
            <FigureCell
                cell=Signal::derive(move || totals.with(|current| cell_at(current, index)))
                spec=Signal::derive(move || values.with(|current| current.get(index).copied()))
                is_strong=true
            />
        </For>
    }
}

/// One line of the body, kept while its key stays in the table: a group
/// row folds its children with its button.
#[component]
fn BodyRow(
    first: PivotRow,
    table: Signal<PivotTable>,
    collapsed: Signal<Vec<String>>,
    pressed: Signal<Option<&'static str>>,
    on_action: Callback<PivotAction>,
) -> impl IntoView {
    let key = first.key.clone();
    let label = first.label;
    let depth = first.depth;
    let press_key = format!("group-{key}");
    let folded_key = key.clone();
    let toggled_key = key.clone();
    // A row keeps its first line: read it anew, and keep the last one once
    // the row leaves.
    let row = Memo::new(move |previous: Option<&PivotRow>| {
        let found = table.with(|current| row_by_key(current, &key));
        let kept = previous.cloned().unwrap_or_else(|| first.clone());
        found.unwrap_or(kept)
    });
    let is_group = Signal::derive(move || row.with(|current| current.is_group));
    let is_folded = Memo::new(move |_| collapsed.with(|keys| keys.contains(&folded_key)));
    let has_columns = Signal::derive(move || table.with(|current| current.has_columns));
    let values = Signal::derive(move || table.with(|current| current.values.clone()));
    let cells = Signal::derive(move || row.with(|current| current.cells.clone()));
    let totals = Signal::derive(move || row.with(|current| current.totals.clone()));
    let head_class = move || cn(&[ROW_HEAD, indent_of(depth), plain_of(is_group.get())]);
    let button_class = move || {
        let is_pressed = pressed.get() == Some(press_key.as_str());
        cn(&[GROUP_BUTTON, pressed_of(is_pressed)])
    };
    let chevron_class = Signal::derive(move || cn(&[CHEVRON, chevron_turn_of(!is_folded.get())]));
    let is_expanded = move || (!is_folded.get()).to_string();
    let is_leaf = move || !is_group.get();
    let toggle =
        move |_: ev::MouseEvent| on_action.run(PivotAction::GroupToggled(toggled_key.clone()));

    view! {
        <tr class="transition-opacity duration-300 starting:opacity-0">
            <th scope="row" class=head_class>
                <Show when=move || is_group.get()>
                    <button
                        type="button"
                        aria-expanded=is_expanded
                        on:click=toggle.clone()
                        class=button_class.clone()
                    >
                        <ChevronRightIcon class=chevron_class />
                        <ValueLabel label=label />
                    </button>
                </Show>
                <Show when=is_leaf>
                    <ValueLabel label=label />
                </Show>
            </th>
            {figure_cells(cells, values, is_group)}
            <Show when=move || has_columns.get()>{total_cells(totals, values)}</Show>
        </tr>
    }
}

/// The value labels of the table's figures.
fn value_labels_of(table: &PivotTable) -> Vec<String> {
    table.values.iter().map(value_label_of).collect()
}

fn head_cell_of(label: String) -> impl IntoView {
    view! {
        <th scope="col" class=HEAD_CELL>
            {label}
        </th>
    }
}

fn column_cell_of(column_key: &'static str, value_count: usize) -> impl IntoView {
    view! {
        <th scope="col" colspan=value_count class=HEAD_CELL>
            {column_key}
        </th>
    }
}

fn value_cell_of(label: String) -> impl IntoView {
    let class = cn(&[HEAD_CELL, "font-normal"]);
    view! {
        <th scope="col" class=class>
            {label}
        </th>
    }
}

/// The head of the table: the row field, then a column per value of the
/// column field with its total, and a second line of value labels when a
/// column holds more than one figure.
fn head_rows_of(table: &PivotTable) -> impl IntoView + use<> {
    let value_count = table.values.len();
    let has_columns = table.has_columns;
    let has_value_row = has_columns && value_count > 1;
    let value_labels = value_labels_of(table);
    let mut row_span = 1;
    if has_value_row {
        row_span = 2;
    }
    let row_head_class = cn(&[ROW_HEAD, "text-muted-foreground align-bottom font-medium"]);
    let total_class = cn(&[HEAD_CELL, "text-foreground"]);
    let label_cells = (!has_columns).then(|| {
        let cells = value_labels.iter().cloned().map(head_cell_of);
        cells.collect_view()
    });
    let column_cells = has_columns.then(|| {
        let column_keys = table.column_keys.iter().copied();
        let cells = column_keys.map(|column_key| column_cell_of(column_key, value_count));
        cells.collect_view()
    });
    let total_cell = has_columns.then(|| {
        view! {
            <th scope="col" colspan=value_count class=total_class>
                "Total"
            </th>
        }
    });
    let value_row = has_value_row.then(|| {
        let column_labels = table
            .column_keys
            .iter()
            .flat_map(|_| value_labels.iter().cloned());
        let per_column = column_labels.map(value_cell_of).collect_view();
        let totals = value_labels.into_iter().map(value_cell_of).collect_view();
        view! { <tr>{per_column} {totals}</tr> }
    });

    view! {
        <thead>
            <tr>
                <th scope="col" rowspan=row_span class=row_head_class>
                    {table.row_header}
                </th>
                {label_cells}
                {column_cells}
                {total_cell}
            </tr>
            {value_row}
        </thead>
    }
}

fn heat_legend() -> impl IntoView {
    let swatches = HEAT_CLASS.into_iter().map(|heat| {
        let class = cn(&["size-3 rounded-[3px]", heat]);
        view! { <span class=class></span> }
    });
    let swatches = swatches.collect_view();

    view! {
        <p class="text-muted-foreground flex items-center gap-1.5 text-[11px]">
            "Low"
            <span aria-hidden="true" class="flex gap-0.5">
                {swatches}
            </span>
            "High"
        </p>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TableLook {
    /// No figure in Values.
    NeedsFigure,
    /// The filters keep no run.
    NoRun,
    Grid,
}

fn look_of(table: &PivotTable) -> TableLook {
    if table.values.is_empty() {
        return TableLook::NeedsFigure;
    }
    if table.record_count == 0 {
        return TableLook::NoRun;
    }
    TableLook::Grid
}

fn empty_view(
    line: &'static str,
    button: &'static str,
    action: PivotAction,
    on_action: Callback<PivotAction>,
) -> impl IntoView {
    let class = cn(&[SURFACE, "flex flex-col items-start gap-3 p-4"]);
    view! {
        <div class=class>
            <p class="text-muted-foreground text-[13px]">{line}</p>
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on_click=move |_| on_action.run(action.clone())
            >
                {button}
            </Button>
        </div>
    }
}

fn grid_view(
    table: Signal<PivotTable>,
    title: Signal<String>,
    collapsed: Signal<Vec<String>>,
    pressed: Signal<Option<&'static str>>,
    on_action: Callback<PivotAction>,
) -> impl IntoView {
    let frame_class = cn(&[SURFACE, "relative overflow-x-auto p-1.5"]);
    let total_class = cn(&[ROW_HEAD, "font-medium"]);
    let rows = move || table.with(|current| current.rows.clone());
    let head = move || table.with(head_rows_of);
    let has_columns = Signal::derive(move || table.with(|current| current.has_columns));
    let values = Signal::derive(move || table.with(|current| current.values.clone()));
    let grand_cells = Signal::derive(move || table.with(|current| current.grand_cells.clone()));
    let grand_totals = Signal::derive(move || table.with(|current| current.grand_totals.clone()));

    view! {
        <div class="flex flex-col gap-2">
            <div class=frame_class>
                <table class="w-full border-separate border-spacing-0">
                    <caption class="sr-only">{move || title.get()}</caption>
                    {head}
                    <tbody>
                        <For each=rows key=|row| row.key.clone() let:row>
                            <BodyRow
                                first=row
                                table=table
                                collapsed=collapsed
                                pressed=pressed
                                on_action=on_action
                            />
                        </For>
                    </tbody>
                    <tfoot>
                        <tr>
                            <th scope="row" class=total_class>
                                "Total"
                            </th>
                            {figure_cells(grand_cells, values, Signal::stored(true))}
                            <Show when=move || has_columns.get()>
                                {total_cells(grand_totals, values)}
                            </Show>
                        </tr>
                    </tfoot>
                </table>
            </div>
            {heat_legend()}
        </div>
    }
}

const NEEDS_FIGURE_LINE: &str =
    "The table needs a figure. Drop Runs, Cost, Tokens or Duration in Values.";

/// A long table scrolls inside its own frame and its first column stays
/// in place.
#[component]
pub fn PivotTableView(
    table: Signal<PivotTable>,
    title: Signal<String>,
    collapsed: Signal<Vec<String>>,
    pressed: Signal<Option<&'static str>>,
    on_action: Callback<PivotAction>,
) -> impl IntoView {
    let look = Memo::new(move |_| table.with(look_of));
    let count_runs = PivotAction::Placed {
        field: FieldId::Measure(MeasureId::Runs),
        well: WellId::Values,
        is_drop: false,
    };

    move || match look.get() {
        TableLook::NeedsFigure => empty_view(
            NEEDS_FIGURE_LINE,
            "Count the runs",
            count_runs.clone(),
            on_action,
        )
        .into_any(),
        TableLook::NoRun => empty_view(
            "No run matches these filters",
            "Remove the filters",
            PivotAction::FiltersCleared,
            on_action,
        )
        .into_any(),
        TableLook::Grid => grid_view(table, title, collapsed, pressed, on_action).into_any(),
    }
}
