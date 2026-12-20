use super::data::{DimensionId, FieldId, MeasureId, RunRecord, dimension_values_of, field_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aggregation {
    Sum,
    Avg,
    Count,
}

impl Aggregation {
    /// The value of its radio item.
    pub fn value(self) -> &'static str {
        match self {
            Self::Sum => "sum",
            Self::Avg => "avg",
            Self::Count => "count",
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Sum => "Sum",
            Self::Avg => "Average",
            Self::Count => "Count",
        }
    }
}

pub const AGGREGATIONS: [Aggregation; 3] = [Aggregation::Sum, Aggregation::Avg, Aggregation::Count];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValueSpec {
    pub measure: MeasureId,
    pub aggregation: Aggregation,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FilterSpec {
    pub field: DimensionId,
    /// The values that are kept.
    pub values: Vec<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Wells {
    pub filters: Vec<FilterSpec>,
    pub columns: Vec<DimensionId>,
    pub rows: Vec<DimensionId>,
    pub values: Vec<ValueSpec>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WellId {
    Filters,
    Columns,
    Rows,
    Values,
}

impl WellId {
    /// The well's name, as its drop target's id.
    pub fn key(self) -> &'static str {
        match self {
            Self::Filters => "filters",
            Self::Columns => "columns",
            Self::Rows => "rows",
            Self::Values => "values",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Filters => "Filters",
            Self::Columns => "Columns",
            Self::Rows => "Rows",
            Self::Values => "Values",
        }
    }

    /// How many fields a well holds. One more replaces the last one.
    fn capacity(self) -> usize {
        match self {
            Self::Filters => 3,
            Self::Columns => 1,
            Self::Rows => 2,
            Self::Values => 2,
        }
    }
}

pub const WELL_IDS: [WellId; 4] = [
    WellId::Filters,
    WellId::Columns,
    WellId::Rows,
    WellId::Values,
];

pub const EMPTY_WELLS: Wells = Wells {
    filters: Vec::new(),
    columns: Vec::new(),
    rows: Vec::new(),
    values: Vec::new(),
};

/// Measures are figures and go to Values; everything else groups or
/// filters.
pub fn can_accept(well: WellId, field: FieldId) -> bool {
    let is_measure = field.is_measure();
    if well == WellId::Values {
        return is_measure;
    }
    !is_measure
}

fn is_filter_of(filter: &FilterSpec, field: FieldId) -> bool {
    FieldId::Dimension(filter.field) == field
}

fn is_dimension_of(dimension: DimensionId, field: FieldId) -> bool {
    FieldId::Dimension(dimension) == field
}

fn is_value_of(value: &ValueSpec, field: FieldId) -> bool {
    FieldId::Measure(value.measure) == field
}

pub fn well_of(wells: &Wells, field: FieldId) -> Option<WellId> {
    let is_filter = wells
        .filters
        .iter()
        .any(|filter| is_filter_of(filter, field));
    if is_filter {
        return Some(WellId::Filters);
    }
    let is_column = wells
        .columns
        .iter()
        .any(|dimension| is_dimension_of(*dimension, field));
    if is_column {
        return Some(WellId::Columns);
    }
    let is_row = wells
        .rows
        .iter()
        .any(|dimension| is_dimension_of(*dimension, field));
    if is_row {
        return Some(WellId::Rows);
    }
    let is_value = wells.values.iter().any(|value| is_value_of(value, field));
    if is_value {
        return Some(WellId::Values);
    }
    None
}

pub fn removed(wells: &Wells, field: FieldId) -> Wells {
    let filters = wells
        .filters
        .iter()
        .filter(|filter| !is_filter_of(filter, field));
    let columns = wells
        .columns
        .iter()
        .filter(|dimension| !is_dimension_of(**dimension, field));
    let rows = wells
        .rows
        .iter()
        .filter(|dimension| !is_dimension_of(**dimension, field));
    let values = wells
        .values
        .iter()
        .filter(|value| !is_value_of(value, field));
    Wells {
        filters: filters.cloned().collect(),
        columns: columns.copied().collect(),
        rows: rows.copied().collect(),
        values: values.copied().collect(),
    }
}

/// Keeps the first entries and gives the last place to the newcomer.
fn fitted<Entry: Clone>(entries: &[Entry], entry: Entry, capacity: usize) -> Vec<Entry> {
    let room = capacity.saturating_sub(1);
    let kept_count = room.min(entries.len());
    let mut fitted = entries[..kept_count].to_vec();
    fitted.push(entry);
    fitted
}

/// Only finished runs by default, the usual first question about a status.
fn default_filter_of(field: DimensionId) -> FilterSpec {
    if field == DimensionId::Status {
        return FilterSpec {
            field,
            values: vec!["Done"],
        };
    }
    let values = dimension_values_of(field);
    FilterSpec {
        field,
        values: values.to_vec(),
    }
}

fn placed_dimension(wells: Wells, field: DimensionId, well: WellId) -> Wells {
    if well == WellId::Filters {
        let filter = default_filter_of(field);
        let filters = fitted(&wells.filters, filter, WellId::Filters.capacity());
        return Wells { filters, ..wells };
    }
    if well == WellId::Columns {
        let columns = fitted(&wells.columns, field, WellId::Columns.capacity());
        return Wells { columns, ..wells };
    }
    let rows = fitted(&wells.rows, field, WellId::Rows.capacity());
    Wells { rows, ..wells }
}

/// A field sits in one well at a time: placing it takes it out of the well
/// it was in.
pub fn placed(wells: &Wells, field: FieldId, well: WellId) -> Wells {
    if !can_accept(well, field) {
        return wells.clone();
    }
    let current = well_of(wells, field);
    if current == Some(well) {
        return wells.clone();
    }
    let cleared = removed(wells, field);
    match field {
        FieldId::Measure(measure) => {
            let spec = ValueSpec {
                measure,
                aggregation: Aggregation::Sum,
            };
            let values = fitted(&cleared.values, spec, WellId::Values.capacity());
            Wells { values, ..cleared }
        }
        FieldId::Dimension(dimension) => placed_dimension(cleared, dimension, well),
    }
}

fn first_of(dimensions: &[DimensionId], capacity: usize) -> Vec<DimensionId> {
    let count = capacity.min(dimensions.len());
    dimensions[..count].to_vec()
}

pub fn swapped(wells: &Wells) -> Wells {
    let columns = first_of(&wells.rows, WellId::Columns.capacity());
    let rows = first_of(&wells.columns, WellId::Rows.capacity());
    Wells {
        filters: wells.filters.clone(),
        columns,
        rows,
        values: wells.values.clone(),
    }
}

fn with_measure_aggregation(
    value: ValueSpec,
    measure: MeasureId,
    aggregation: Aggregation,
) -> ValueSpec {
    if value.measure == measure {
        return ValueSpec {
            aggregation,
            ..value
        };
    }
    value
}

pub fn with_aggregation(wells: &Wells, measure: MeasureId, aggregation: Aggregation) -> Wells {
    let values = wells
        .values
        .iter()
        .map(|value| with_measure_aggregation(*value, measure, aggregation));
    Wells {
        values: values.collect(),
        ..wells.clone()
    }
}

fn toggled_filter(filter: &FilterSpec, field: DimensionId, value: &'static str) -> FilterSpec {
    if filter.field != field {
        return filter.clone();
    }
    let is_kept = filter.values.contains(&value);
    if is_kept {
        let values = filter
            .values
            .iter()
            .filter(|candidate| **candidate != value);
        return FilterSpec {
            field,
            values: values.copied().collect(),
        };
    }
    let mut values = filter.values.clone();
    values.push(value);
    FilterSpec { field, values }
}

pub fn with_filter_value(wells: &Wells, field: DimensionId, value: &'static str) -> Wells {
    let filters = wells
        .filters
        .iter()
        .map(|filter| toggled_filter(filter, field, value));
    Wells {
        filters: filters.collect(),
        ..wells.clone()
    }
}

pub fn value_label_of(spec: &ValueSpec) -> String {
    if spec.aggregation == Aggregation::Count {
        return String::from("Count of runs");
    }
    let label = field_of(FieldId::Measure(spec.measure)).label;
    let measure = label.to_lowercase();
    let word = spec.aggregation.word();
    format!("{word} of {measure}")
}

pub fn filter_label_of(filter: &FilterSpec) -> String {
    let label = field_of(FieldId::Dimension(filter.field)).label;
    let all_count = dimension_values_of(filter.field).len();
    let kept_count = filter.values.len();
    if kept_count == all_count {
        return format!("{label}: all");
    }
    if kept_count == 0 {
        return format!("{label}: none");
    }
    if kept_count == 1 {
        let kept = filter.values[0];
        return format!("{label}: {kept}");
    }
    format!("{label}: {kept_count} of {all_count}")
}

fn keeps_record(filter: &FilterSpec, record: &RunRecord) -> bool {
    let value = record.value_of(filter.field);
    filter.values.contains(&value)
}

fn passes_filters(record: &RunRecord, filters: &[FilterSpec]) -> bool {
    filters.iter().all(|filter| keeps_record(filter, record))
}

fn aggregate_of(records: &[&RunRecord], spec: &ValueSpec) -> Option<f64> {
    if records.is_empty() {
        return None;
    }
    let count = records.len() as f64;
    if spec.aggregation == Aggregation::Count {
        return Some(count);
    }
    let figures = records.iter().map(|record| record.figure_of(spec.measure));
    let sum: f64 = figures.sum();
    if spec.aggregation == Aggregation::Sum {
        return Some(sum);
    }
    Some(sum / count)
}

fn holds_value(records: &[&RunRecord], dimension: DimensionId, value: &str) -> bool {
    records
        .iter()
        .any(|record| record.value_of(dimension) == value)
}

/// The values of a dimension that the records hold, in the order of the
/// dimension.
fn present_values_of(records: &[&RunRecord], dimension: DimensionId) -> Vec<&'static str> {
    let values = dimension_values_of(dimension);
    let present = values
        .iter()
        .filter(|value| holds_value(records, dimension, value));
    present.copied().collect()
}

fn records_with<'a>(
    records: &[&'a RunRecord],
    dimension: Option<DimensionId>,
    value: &str,
) -> Vec<&'a RunRecord> {
    let Some(dimension) = dimension else {
        return records.to_vec();
    };
    let kept = records
        .iter()
        .filter(|record| record.value_of(dimension) == value);
    kept.copied().collect()
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PivotCell {
    pub value: Option<f64>,
    /// From 0 to 3 for the cells that are shaded; none for subtotals and
    /// totals.
    pub heat: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PivotRow {
    pub key: String,
    pub label: &'static str,
    pub depth: usize,
    /// A group row sums its children and can fold them.
    pub is_group: bool,
    /// One cell per column and value, column by column.
    pub cells: Vec<PivotCell>,
    /// One total per value, across the columns.
    pub totals: Vec<PivotCell>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PivotTable {
    pub row_header: &'static str,
    /// False without a column field: the cells then are the totals.
    pub has_columns: bool,
    pub column_keys: Vec<&'static str>,
    pub values: Vec<ValueSpec>,
    pub rows: Vec<PivotRow>,
    pub grand_cells: Vec<PivotCell>,
    pub grand_totals: Vec<PivotCell>,
    pub record_count: usize,
}

const ALL_COLUMNS: [&str; 1] = [""];

const HEAT_STEPS: usize = 4;

/// What every row of one table shares: the column field, its values and
/// the figures.
struct Columns<'a> {
    dimension: Option<DimensionId>,
    keys: &'a [&'static str],
    values: &'a [ValueSpec],
}

fn plain_cells_of(records: &[&RunRecord], columns: &Columns) -> Vec<PivotCell> {
    let mut cells = Vec::new();
    for column_key in columns.keys {
        let in_column = records_with(records, columns.dimension, column_key);
        for spec in columns.values {
            let value = aggregate_of(&in_column, spec);
            cells.push(PivotCell { value, heat: None });
        }
    }
    cells
}

fn total_of(records: &[&RunRecord], spec: &ValueSpec) -> PivotCell {
    let value = aggregate_of(records, spec);
    PivotCell { value, heat: None }
}

fn totals_of(records: &[&RunRecord], values: &[ValueSpec]) -> Vec<PivotCell> {
    let totals = values.iter().map(|spec| total_of(records, spec));
    totals.collect()
}

#[derive(Clone, Copy)]
struct Range {
    min: f64,
    max: f64,
}

/// The range of each value over the rows that are shaded, so a cost never
/// shades a count.
fn ranges_of(rows: &[PivotRow], value_count: usize) -> Vec<Range> {
    let empty = Range {
        min: f64::INFINITY,
        max: f64::NEG_INFINITY,
    };
    let mut ranges = vec![empty; value_count];
    for row in rows {
        if row.is_group {
            continue;
        }
        for (index, cell) in row.cells.iter().enumerate() {
            let Some(value) = cell.value else {
                continue;
            };
            let range = &mut ranges[index % value_count];
            range.min = range.min.min(value);
            range.max = range.max.max(value);
        }
    }
    ranges
}

fn heat_of(value: f64, range: Range) -> usize {
    let span = range.max - range.min;
    if span <= 0.0 {
        return 0;
    }
    let offset = value - range.min;
    let share = offset / span;
    let scaled = share * HEAT_STEPS as f64;
    let step = scaled.floor() as usize;
    step.min(HEAT_STEPS - 1)
}

fn shaded_cell(cell: PivotCell, range: Range) -> PivotCell {
    let Some(value) = cell.value else {
        return cell;
    };
    let heat = heat_of(value, range);
    PivotCell {
        value: Some(value),
        heat: Some(heat),
    }
}

fn shaded_row(row: PivotRow, ranges: &[Range]) -> PivotRow {
    if row.is_group {
        return row;
    }
    let value_count = ranges.len();
    let numbered = row.cells.iter().enumerate();
    let cells: Vec<PivotCell> = numbered
        .map(|(index, cell)| shaded_cell(*cell, ranges[index % value_count]))
        .collect();
    PivotRow { cells, ..row }
}

fn shaded(rows: Vec<PivotRow>, value_count: usize) -> Vec<PivotRow> {
    let ranges = ranges_of(&rows, value_count);
    let shaded_rows = rows.into_iter().map(|row| shaded_row(row, &ranges));
    shaded_rows.collect()
}

/// One line of the table: its own cells across the columns, and its
/// totals.
struct RowPlace {
    key: String,
    label: &'static str,
    depth: usize,
    is_group: bool,
}

fn row_of(place: RowPlace, records: &[&RunRecord], columns: &Columns) -> PivotRow {
    PivotRow {
        key: place.key,
        label: place.label,
        depth: place.depth,
        is_group: place.is_group,
        cells: plain_cells_of(records, columns),
        totals: totals_of(records, columns.values),
    }
}

fn is_folded_in(collapsed: &[String], key: &str) -> bool {
    collapsed.iter().any(|candidate| candidate == key)
}

/// A group row per value of the first row field, and under each open one,
/// a row per value of the second.
fn grouped_rows(
    kept: &[&RunRecord],
    group: DimensionId,
    leaf: Option<DimensionId>,
    collapsed: &[String],
    columns: &Columns,
) -> Vec<PivotRow> {
    let mut rows = Vec::new();
    let has_leaves = leaf.is_some();
    for group_value in present_values_of(kept, group) {
        let in_group = records_with(kept, Some(group), group_value);
        let group_place = RowPlace {
            key: group_value.to_string(),
            label: group_value,
            depth: 0,
            is_group: has_leaves,
        };
        let group_row = row_of(group_place, &in_group, columns);
        rows.push(group_row);
        let Some(leaf) = leaf else {
            continue;
        };
        if is_folded_in(collapsed, group_value) {
            continue;
        }
        for leaf_value in present_values_of(&in_group, leaf) {
            let in_leaf = records_with(&in_group, Some(leaf), leaf_value);
            let leaf_place = RowPlace {
                key: format!("{group_value}/{leaf_value}"),
                label: leaf_value,
                depth: 1,
                is_group: false,
            };
            let leaf_row = row_of(leaf_place, &in_leaf, columns);
            rows.push(leaf_row);
        }
    }
    rows
}

fn column_keys_of(kept: &[&RunRecord], dimension: Option<DimensionId>) -> Vec<&'static str> {
    let Some(dimension) = dimension else {
        return ALL_COLUMNS.to_vec();
    };
    present_values_of(kept, dimension)
}

fn row_header_of(group: Option<DimensionId>) -> &'static str {
    let Some(group) = group else {
        return "Runs";
    };
    field_of(FieldId::Dimension(group)).label
}

/// Groups the filtered runs by the rows and the column, with a subtotal
/// per group and a grand total.
pub fn pivot_of(records: &[RunRecord], wells: &Wells, collapsed: &[String]) -> PivotTable {
    let kept: Vec<&RunRecord> = records
        .iter()
        .filter(|record| passes_filters(record, &wells.filters))
        .collect();
    let column_dimension = wells.columns.first().copied();
    let group_dimension = wells.rows.first().copied();
    let leaf_dimension = wells.rows.get(1).copied();
    let column_keys = column_keys_of(&kept, column_dimension);
    let columns = Columns {
        dimension: column_dimension,
        keys: &column_keys,
        values: &wells.values,
    };
    let rows = match group_dimension {
        Some(group) => grouped_rows(&kept, group, leaf_dimension, collapsed, &columns),
        None => {
            let place = RowPlace {
                key: String::from("all"),
                label: "All runs",
                depth: 0,
                is_group: false,
            };
            vec![row_of(place, &kept, &columns)]
        }
    };
    let value_count = wells.values.len().max(1);
    PivotTable {
        row_header: row_header_of(group_dimension),
        has_columns: column_dimension.is_some(),
        values: wells.values.clone(),
        rows: shaded(rows, value_count),
        grand_cells: plain_cells_of(&kept, &columns),
        grand_totals: totals_of(&kept, &wells.values),
        record_count: kept.len(),
        column_keys,
    }
}
