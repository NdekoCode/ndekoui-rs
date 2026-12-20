use dioxus::prelude::*;

use super::data::thousandths_of;
use super::pivot::{PivotCell, PivotTable, value_label_of};

const FORMULA_PREFIXES: [char; 4] = ['=', '+', '-', '@'];

/// Makes the file from what Rust sends, as React's `downloadCsv` does, and
/// hands it to the download bar.
const DOWNLOAD_SCRIPT: &str = r#"
const [fileName, text] = await dioxus.recv();
const file = new Blob([text], { type: "text/csv;charset=utf-8" });
const url = URL.createObjectURL(file);
const link = document.createElement("a");
link.href = url;
link.download = fileName;
link.click();
window.setTimeout(() => URL.revokeObjectURL(url), 0);
"#;

/// Spreadsheet apps run a cell that starts with these characters as a
/// formula.
fn neutralized_cell_of(value: &str) -> String {
    let starts_like_formula = value.starts_with(FORMULA_PREFIXES);
    if starts_like_formula {
        return format!("'{value}");
    }
    value.to_string()
}

fn csv_cell_of(value: &str) -> String {
    let neutralized = neutralized_cell_of(value);
    let escaped = neutralized.replace('"', "\"\"");
    format!("\"{escaped}\"")
}

fn csv_line_of(row: &[String]) -> String {
    let cells: Vec<String> = row.iter().map(|cell| csv_cell_of(cell)).collect();
    cells.join(",")
}

/// Figures leave as plain numbers, three decimals at most, so a
/// spreadsheet can add them up.
fn plain_of(cell: &PivotCell) -> String {
    let Some(value) = cell.value else {
        return String::new();
    };
    let rounded = thousandths_of(value);
    rounded.to_string()
}

fn heading_of(column_key: &str, value_label: &str) -> String {
    if column_key.is_empty() {
        return value_label.to_string();
    }
    format!("{column_key} {value_label}")
}

fn header_of(table: &PivotTable) -> Vec<String> {
    let value_labels: Vec<String> = table.values.iter().map(value_label_of).collect();
    let mut header = vec![table.row_header.to_string()];
    for column_key in &table.column_keys {
        for value_label in &value_labels {
            header.push(heading_of(column_key, value_label));
        }
    }
    if table.has_columns {
        for value_label in &value_labels {
            header.push(heading_of("Total", value_label));
        }
    }
    header
}

fn line_of(
    table: &PivotTable,
    label: String,
    cells: &[PivotCell],
    totals: &[PivotCell],
) -> Vec<String> {
    let mut line = vec![label];
    let figures = cells.iter().map(plain_of);
    line.extend(figures);
    if !table.has_columns {
        return line;
    }
    let total_figures = totals.iter().map(plain_of);
    line.extend(total_figures);
    line
}

/// A sub-row is indented under its group, as it is on screen.
fn label_of(label: &str, depth: usize) -> String {
    let indent = "  ".repeat(depth);
    format!("{indent}{label}")
}

/// The table as it is on screen: folded groups stay folded in the file.
pub fn csv_rows_of(table: &PivotTable) -> Vec<Vec<String>> {
    let mut rows = vec![header_of(table)];
    for row in &table.rows {
        let label = label_of(row.label, row.depth);
        let line = line_of(table, label, &row.cells, &row.totals);
        rows.push(line);
    }
    let total = line_of(
        table,
        String::from("Total"),
        &table.grand_cells,
        &table.grand_totals,
    );
    rows.push(total);
    rows
}

/// Builds the file in the browser and hands it to the download bar:
/// nothing leaves the page.
pub fn download_csv(file_name: &str, rows: &[Vec<String>]) {
    let lines: Vec<String> = rows.iter().map(|row| csv_line_of(row)).collect();
    let text = lines.join("\n");
    let file = (file_name.to_string(), text);
    let script = document::eval(DOWNLOAD_SCRIPT);
    let _ = script.send(file);
}
