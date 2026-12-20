use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::Array;
use leptos::web_sys::{Blob, BlobPropertyBag, HtmlElement, Url};
use ndekoui_leptos::effect::start_timeout;

use super::data::{Account, owner_of};
use super::session::{Owners, owner_id_of};

const HEADER: [&str; 7] = [
    "Account", "Plan", "Region", "Seats", "Renewal", "Health", "Owner",
];

const FORMULA_PREFIXES: [char; 4] = ['=', '+', '-', '@'];

const CSV_TYPE: &str = "text/csv;charset=utf-8";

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

/// One line per account, with the owner a person may have assigned since
/// the page loaded.
pub fn csv_rows_of(accounts: &[&'static Account], owners: &Owners) -> Vec<Vec<String>> {
    let header: Vec<String> = HEADER.iter().map(|cell| cell.to_string()).collect();
    let mut rows = vec![header];
    let lines = accounts.iter().map(|account| csv_row_of(account, owners));
    rows.extend(lines);
    rows
}

/// `URL.createObjectURL(new Blob([text], { type }))`.
fn csv_url_of(text: &str) -> Option<String> {
    let part = JsValue::from_str(text);
    let parts = Array::of1(&part);
    let options = BlobPropertyBag::new();
    options.set_type(CSV_TYPE);
    let file = Blob::new_with_str_sequence_and_options(&parts, &options).ok()?;
    Url::create_object_url_with_blob(&file).ok()
}

/// Builds the file in the browser and hands it to the download bar: nothing
/// leaves the page.
pub fn download_csv(file_name: &str, rows: &[Vec<String>]) {
    let lines: Vec<String> = rows.iter().map(|row| csv_line_of(row)).collect();
    let text = lines.join("\n");
    let Some(url) = csv_url_of(&text) else {
        return;
    };
    let link = document().create_element("a");
    let Ok(link) = link else {
        return;
    };
    let _ = link.set_attribute("href", &url);
    let _ = link.set_attribute("download", file_name);
    let link = link.dyn_into::<HtmlElement>();
    let Ok(link) = link else {
        return;
    };
    link.click();
    start_timeout(
        move || {
            let _ = Url::revoke_object_url(&url);
        },
        0,
    );
}
