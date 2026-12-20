use std::cmp::Ordering;

use super::data::Campaign;
use super::period_data::{CampaignTotals, PeriodData};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortKey {
    Name,
    Spend,
    Clicks,
    Leads,
    Cost,
}

impl SortKey {
    /// The control the demonstration presses to sort by the column.
    pub fn press(self) -> &'static str {
        match self {
            Self::Name => "sort-name",
            Self::Spend => "sort-spend",
            Self::Clicks => "sort-clicks",
            Self::Leads => "sort-leads",
            Self::Cost => "sort-cost",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection {
    Asc,
    Desc,
}

pub struct SortColumn {
    pub key: SortKey,
    pub label: &'static str,
    pub is_numeric: bool,
}

pub static SORT_COLUMNS: [SortColumn; 5] = [
    SortColumn {
        key: SortKey::Name,
        label: "Campaign",
        is_numeric: false,
    },
    SortColumn {
        key: SortKey::Spend,
        label: "Spend",
        is_numeric: true,
    },
    SortColumn {
        key: SortKey::Clicks,
        label: "Clicks",
        is_numeric: true,
    },
    SortColumn {
        key: SortKey::Leads,
        label: "Leads",
        is_numeric: true,
    },
    SortColumn {
        key: SortKey::Cost,
        label: "Cost per lead",
        is_numeric: true,
    },
];

/// Names read from A to Z and a lower cost is better, so those two start ascending. The others
/// start with the biggest.
pub fn default_direction_of(key: SortKey) -> SortDirection {
    let starts_ascending = key == SortKey::Name || key == SortKey::Cost;
    if starts_ascending {
        return SortDirection::Asc;
    }
    SortDirection::Desc
}

pub fn column_of(key: SortKey) -> &'static SortColumn {
    let mut columns = SORT_COLUMNS.iter();
    let found = columns.find(|candidate| candidate.key == key);
    found.unwrap_or(&SORT_COLUMNS[0])
}

fn number_of(totals: CampaignTotals, key: SortKey) -> f64 {
    match key {
        SortKey::Spend => totals.spend,
        SortKey::Clicks => totals.clicks,
        SortKey::Leads => totals.leads,
        SortKey::Name => totals.cost_per_lead,
        SortKey::Cost => totals.cost_per_lead,
    }
}

fn directed(order: Ordering, direction: SortDirection) -> Ordering {
    if direction == SortDirection::Asc {
        return order;
    }
    order.reverse()
}

fn name_order_of(first: &Campaign, second: &Campaign) -> Ordering {
    let first_name = first.name.to_lowercase();
    let second_name = second.name.to_lowercase();
    first_name.cmp(&second_name)
}

/// The campaigns of one channel in the order a column asks for. Equal values keep the order of
/// their names.
pub fn sorted_campaigns(
    members: &[&'static Campaign],
    data: &PeriodData,
    key: SortKey,
    direction: SortDirection,
) -> Vec<&'static Campaign> {
    let mut rows = members.to_vec();
    rows.sort_by(|first, second| {
        if key == SortKey::Name {
            let order = name_order_of(first, second);
            return directed(order, direction);
        }
        let first_totals = data.campaign_totals(first.id);
        let second_totals = data.campaign_totals(second.id);
        let first_number = number_of(first_totals, key);
        let second_number = number_of(second_totals, key);
        let gap = first_number.partial_cmp(&second_number);
        let gap = gap.unwrap_or(Ordering::Equal);
        if gap != Ordering::Equal {
            return directed(gap, direction);
        }
        name_order_of(first, second)
    });
    rows
}

fn words_of_direction(
    direction: SortDirection,
    ascending: &'static str,
    descending: &'static str,
) -> &'static str {
    if direction == SortDirection::Asc {
        return ascending;
    }
    descending
}

pub fn sort_sentence_of(key: SortKey, direction: SortDirection) -> String {
    let column = column_of(key);
    let name = column.label.to_lowercase();
    if key == SortKey::Name {
        let words = words_of_direction(direction, "A to Z", "Z to A");
        return format!("Sorted by {name}, {words}");
    }
    let words = words_of_direction(direction, "lowest first", "highest first");
    format!("Sorted by {name}, {words}")
}
