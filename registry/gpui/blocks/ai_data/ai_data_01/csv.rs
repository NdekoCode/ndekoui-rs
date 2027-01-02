use ndekoui_gpui::page;

use super::data::{Account, owner_of};
use super::session::{Owners, owner_id_of};

const HEADER: [&str; 7] = [
    "Account", "Plan", "Region", "Seats", "Renewal", "Health", "Owner",
];

const FORMULA_PREFIXES: [char; 4] = ['=', '+', '-', '@'];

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

fn csv_row_of(account: &Account, owners: &Owners) -> Vec<String> {
    let owner_id = owner_id_of(owners, account);
    let owner = owner_of(owner_id);
    vec![
        account.name.to_string(),
        account.plan.label().to_string(),
        account.region.label().to_string(),
        account.seats.to_string(),
        account.renewal.to_string(),
        account.health.label().to_string(),
        owner.name.to_string(),
    ]
}

pub fn csv_rows_of(accounts: &[&'static Account], owners: &Owners) -> Vec<Vec<String>> {
    let header: Vec<String> = HEADER.iter().map(|cell| cell.to_string()).collect();
    let mut rows = vec![header];
    let lines = accounts.iter().map(|account| csv_row_of(account, owners));
    rows.extend(lines);
    rows
}

pub fn download_csv(file_name: &str, rows: &[Vec<String>]) {
    let lines: Vec<String> = rows.iter().map(|row| csv_line_of(row)).collect();
    let text = lines.join("\n");
    page::download(file_name.to_string(), text);
}
