use super::data::{ENTRIES, Entry, TypeFilter};

#[derive(Clone, Debug, PartialEq)]
pub struct MonthGroup {
    pub id: &'static str,
    pub label: String,
    pub entries: Vec<Entry>,
}

const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// `MMM` writes the first three letters of the month's name.
const SHORT_NAME_LENGTH: usize = 3;

const MONTH_ID_LENGTH: usize = 7;

fn month_name_of(month: &str) -> &'static str {
    let number: usize = month.parse().unwrap_or(1);
    let index = number.saturating_sub(1);
    let name = MONTH_NAMES.get(index);
    name.copied().unwrap_or_default()
}

/// The month of an ISO date: `2026-10` for `2026-10-27`.
pub fn month_id_of(date: &'static str) -> &'static str {
    let month_id = date.get(..MONTH_ID_LENGTH);
    month_id.unwrap_or(date)
}

/// A month as `MMMM yyyy` writes it: `October 2026`.
fn month_label_of(month_id: &str) -> String {
    let mut parts = month_id.split('-');
    let year = parts.next().unwrap_or_default();
    let month = parts.next().unwrap_or_default();
    let name = month_name_of(month);
    format!("{name} {year}")
}

/// An ISO date as `d MMM` writes it: `27 Oct`.
pub fn day_label_of(date: &str) -> String {
    let mut parts = date.split('-');
    let month = parts.nth(1).unwrap_or_default();
    let day = parts.next().unwrap_or_default();
    let name = month_name_of(month);
    let short_name = name.get(..SHORT_NAME_LENGTH).unwrap_or(name);
    let day_number: u32 = day.parse().unwrap_or(1);
    format!("{day_number} {short_name}")
}

fn matches(entry: &Entry, filter: TypeFilter) -> bool {
    match filter {
        TypeFilter::All => true,
        TypeFilter::Kind(kind) => entry.kind == kind,
    }
}

/// Entries in the order of the list, grouped by month, the months that hold none left out.
pub fn groups_of(filter: TypeFilter) -> Vec<MonthGroup> {
    let mut groups: Vec<MonthGroup> = Vec::new();
    for entry in ENTRIES {
        if !matches(entry, filter) {
            continue;
        }
        let id = month_id_of(entry.date);
        let last = groups.last_mut();
        if let Some(last) = last
            && last.id == id
        {
            last.entries.push(*entry);
            continue;
        }
        let label = month_label_of(id);
        groups.push(MonthGroup {
            id,
            label,
            entries: vec![*entry],
        });
    }
    groups
}

pub fn entry_count_of(groups: &[MonthGroup]) -> usize {
    let lengths = groups.iter().map(|group| group.entries.len());
    lengths.sum()
}

pub fn count_of_kind(filter: TypeFilter) -> usize {
    let TypeFilter::Kind(kind) = filter else {
        return ENTRIES.len();
    };
    let of_kind = ENTRIES.iter().filter(|entry| entry.kind == kind);
    of_kind.count()
}

pub fn entry_of(id: &str) -> Option<&'static Entry> {
    ENTRIES.iter().find(|entry| entry.id == id)
}
