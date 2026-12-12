use std::cmp::Ordering;

use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::ui::badge::BadgeVariant;

use super::sort_glyph::{SortDirection, next_sort_of};

/// Where an account stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Active,
    Inactive,
    Pending,
}

/// One account of the paginated tables.
#[derive(PartialEq, Eq, Debug)]
pub struct Account {
    pub id: &'static str,
    pub name: &'static str,
    pub email: &'static str,
    pub location: &'static str,
    pub status: Status,
    pub balance: i32,
}

pub const ACCOUNTS: &[Account] = &[
    Account {
        id: "1",
        name: "Jordan Hayes",
        email: "jordan.hayes@example.com",
        location: "Toronto, Canada",
        status: Status::Active,
        balance: 1250,
    },
    Account {
        id: "2",
        name: "Anna Novak",
        email: "anna.novak@example.com",
        location: "Prague, Czechia",
        status: Status::Active,
        balance: 600,
    },
    Account {
        id: "3",
        name: "Kenji Watanabe",
        email: "kenji.watanabe@example.com",
        location: "Osaka, Japan",
        status: Status::Inactive,
        balance: 650,
    },
    Account {
        id: "4",
        name: "Lina Haddad",
        email: "lina.haddad@example.com",
        location: "Lyon, France",
        status: Status::Active,
        balance: 0,
    },
    Account {
        id: "5",
        name: "Ama Mensah",
        email: "ama.mensah@example.com",
        location: "Accra, Ghana",
        status: Status::Pending,
        balance: -1000,
    },
    Account {
        id: "6",
        name: "Mateo Rossi",
        email: "mateo.rossi@example.com",
        location: "Turin, Italy",
        status: Status::Active,
        balance: 1500,
    },
    Account {
        id: "7",
        name: "Priya Raman",
        email: "priya.raman@example.com",
        location: "Bengaluru, India",
        status: Status::Inactive,
        balance: 200,
    },
    Account {
        id: "8",
        name: "Lucas Meyer",
        email: "lucas.meyer@example.com",
        location: "Hamburg, Germany",
        status: Status::Active,
        balance: 1000,
    },
    Account {
        id: "9",
        name: "Sofia Lindqvist",
        email: "sofia.lindqvist@example.com",
        location: "Malmö, Sweden",
        status: Status::Active,
        balance: 500,
    },
    Account {
        id: "10",
        name: "Daniel Okafor",
        email: "daniel.okafor@example.com",
        location: "Lagos, Nigeria",
        status: Status::Inactive,
        balance: 300,
    },
    Account {
        id: "11",
        name: "Mei Lin",
        email: "mei.lin@example.com",
        location: "Taipei, Taiwan",
        status: Status::Active,
        balance: 800,
    },
    Account {
        id: "12",
        name: "Omar Farouk",
        email: "omar.farouk@example.com",
        location: "Cairo, Egypt",
        status: Status::Active,
        balance: 1200,
    },
    Account {
        id: "13",
        name: "Clara Duarte",
        email: "clara.duarte@example.com",
        location: "Porto, Portugal",
        status: Status::Pending,
        balance: 400,
    },
    Account {
        id: "14",
        name: "Noah Becker",
        email: "noah.becker@example.com",
        location: "Zurich, Switzerland",
        status: Status::Inactive,
        balance: 600,
    },
    Account {
        id: "15",
        name: "Hana Kim",
        email: "hana.kim@example.com",
        location: "Busan, South Korea",
        status: Status::Active,
        balance: 1800,
    },
    Account {
        id: "16",
        name: "Ethan Brooks",
        email: "ethan.brooks@example.com",
        location: "Denver, United States",
        status: Status::Active,
        balance: 950,
    },
    Account {
        id: "17",
        name: "Yara Nasser",
        email: "yara.nasser@example.com",
        location: "Amman, Jordan",
        status: Status::Pending,
        balance: 150,
    },
    Account {
        id: "18",
        name: "Felix Wagner",
        email: "felix.wagner@example.com",
        location: "Vienna, Austria",
        status: Status::Active,
        balance: 2100,
    },
    Account {
        id: "19",
        name: "Aiko Tanaka",
        email: "aiko.tanaka@example.com",
        location: "Kyoto, Japan",
        status: Status::Inactive,
        balance: 0,
    },
    Account {
        id: "20",
        name: "Samuel Mukendi",
        email: "samuel.mukendi@example.com",
        location: "Kinshasa, DR Congo",
        status: Status::Active,
        balance: 700,
    },
];

/// The classes of a text cell.
pub const TEXT_CELL: &str = "truncate";

/// The classes of a figure cell, its digits lined up on the right.
pub const FIGURE_CELL: &str = "text-right tabular-nums";

/// A column of the accounts that sorts the rows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AccountColumn {
    Name,
    Email,
    Location,
    Status,
    Balance,
}

/// The sortable columns, in the order the table shows them.
pub const ACCOUNT_COLUMNS: [AccountColumn; 5] = [
    AccountColumn::Name,
    AccountColumn::Email,
    AccountColumn::Location,
    AccountColumn::Status,
    AccountColumn::Balance,
];

impl AccountColumn {
    /// The column's head text.
    pub fn label(self) -> &'static str {
        match self {
            Self::Name => "Name",
            Self::Email => "Email",
            Self::Location => "Location",
            Self::Status => "Status",
            Self::Balance => "Balance",
        }
    }

    /// The column's width in pixels.
    pub fn width(self) -> u32 {
        match self {
            Self::Name => 180,
            Self::Email => 220,
            Self::Location => 180,
            Self::Status => 110,
            Self::Balance => 120,
        }
    }

    /// Whether the column holds figures, drawn on the right.
    pub fn is_figure(self) -> bool {
        self == Self::Balance
    }

    /// The classes of the column's cells.
    pub fn align_class(self) -> &'static str {
        if self.is_figure() {
            return FIGURE_CELL;
        }
        TEXT_CELL
    }

    /// The direction a first click sorts the column in: numbers from the
    /// largest, text from A.
    fn first_direction(self) -> SortDirection {
        if self.is_figure() {
            return SortDirection::Descending;
        }
        SortDirection::Ascending
    }
}

/// The column the rows are sorted by, and in which direction.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sorting {
    pub column: AccountColumn,
    pub direction: SortDirection,
}

/// The rows start sorted by name, from A.
pub const INITIAL_SORTING: Sorting = Sorting {
    column: AccountColumn::Name,
    direction: SortDirection::Ascending,
};

/// The direction `column` is sorted in, when the rows are sorted by it.
pub fn direction_of(sorting: Sorting, column: AccountColumn) -> Option<SortDirection> {
    let is_sorted_column = sorting.column == column;
    if !is_sorted_column {
        return None;
    }
    Some(sorting.direction)
}

/// The sorting after a click on `column`'s head. A sorted column flips; it
/// never goes back to unsorted.
pub fn next_sorting(current: Sorting, column: AccountColumn) -> Sorting {
    let direction = direction_of(current, column);
    let first = column.first_direction();
    let next = next_sort_of(direction, first, false);
    let Some(direction) = next else {
        return current;
    };
    Sorting { column, direction }
}

/// Every account, in the order of the list.
pub fn all_accounts() -> Vec<&'static Account> {
    ACCOUNTS.iter().collect()
}

pub fn status_text(status: Status) -> &'static str {
    match status {
        Status::Active => "Active",
        Status::Inactive => "Inactive",
        Status::Pending => "Pending",
    }
}

pub fn status_variant_of(status: Status) -> BadgeVariant {
    match status {
        Status::Active => BadgeVariant::Success,
        Status::Inactive => BadgeVariant::Secondary,
        Status::Pending => BadgeVariant::Warning,
    }
}

pub fn currency(value: f64) -> String {
    let options = NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        ..NumberFormatOptions::new()
    };
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

/// Two texts in alphabetical order, case aside.
fn compare_text(first: &str, second: &str) -> Ordering {
    let first = first.to_lowercase();
    let second = second.to_lowercase();
    first.cmp(&second)
}

fn compare_on(column: AccountColumn, first: &Account, second: &Account) -> Ordering {
    match column {
        AccountColumn::Name => compare_text(first.name, second.name),
        AccountColumn::Email => compare_text(first.email, second.email),
        AccountColumn::Location => compare_text(first.location, second.location),
        AccountColumn::Status => {
            compare_text(status_text(first.status), status_text(second.status))
        }
        AccountColumn::Balance => first.balance.cmp(&second.balance),
    }
}

fn compare_in(sorting: Sorting, first: &Account, second: &Account) -> Ordering {
    let ordering = compare_on(sorting.column, first, second);
    if sorting.direction == SortDirection::Descending {
        return ordering.reverse();
    }
    ordering
}

/// The accounts in `sorting`'s order. Equal rows keep their order in the
/// list, in both directions.
pub fn sorted_accounts(accounts: &[&'static Account], sorting: Sorting) -> Vec<&'static Account> {
    let mut sorted = accounts.to_vec();
    sorted.sort_by(|first, second| compare_in(sorting, first, second));
    sorted
}

/// The rows of page `index`, at `size` rows a page.
pub fn page_of(rows: &[&'static Account], index: usize, size: usize) -> Vec<&'static Account> {
    let start = index * size;
    let page = rows.iter().skip(start).take(size);
    page.copied().collect()
}

/// How many pages `row_count` rows fill at `size` a page, the last one
/// maybe partly.
pub fn page_count_of(row_count: usize, size: usize) -> usize {
    row_count.div_ceil(size)
}

/// The page that keeps the top row of page `index` in view once pages
/// hold `new_size` rows instead of `old_size`.
pub fn resized_page_index(index: usize, old_size: usize, new_size: usize) -> usize {
    let top_row = old_size * index;
    top_row / new_size
}

/// The first and last row the page shows, counted from 1.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RowRange {
    pub first_row: usize,
    pub last_row: usize,
}

pub fn range_of(index: usize, size: usize, row_count: usize) -> RowRange {
    let rows_before = index * size;
    let first_of_page = rows_before + 1;
    let first_row = first_of_page.min(row_count);
    let last_of_page = rows_before + size;
    let last_row = last_of_page.min(row_count);
    RowRange {
        first_row,
        last_row,
    }
}

/// Adds `id` to the selection, or takes it out.
pub fn toggled(ids: &[&'static str], id: &'static str, is_in: bool) -> Vec<&'static str> {
    let others = ids.iter().copied().filter(|entry| *entry != id);
    let mut next = others.collect::<Vec<&'static str>>();
    if is_in {
        next.push(id);
    }
    next
}

fn is_on_page(page: &[&'static Account], id: &str) -> bool {
    page.iter().any(|account| account.id == id)
}

/// Adds every row of the page to the selection, or takes them all out;
/// rows of other pages keep their state.
pub fn with_page(
    ids: &[&'static str],
    page: &[&'static Account],
    is_in: bool,
) -> Vec<&'static str> {
    let others = ids.iter().copied().filter(|id| !is_on_page(page, id));
    let mut next = others.collect::<Vec<&'static str>>();
    if is_in {
        let page_ids = page.iter().map(|account| account.id);
        next.extend(page_ids);
    }
    next
}

/// Whether the page holds rows and every one of them is selected.
pub fn is_page_selected(ids: &[&'static str], page: &[&'static Account]) -> bool {
    let has_rows = !page.is_empty();
    let is_every_row = page.iter().all(|account| ids.contains(&account.id));
    has_rows && is_every_row
}

/// Whether some rows of the page are selected, but not all.
pub fn is_page_partly_selected(ids: &[&'static str], page: &[&'static Account]) -> bool {
    let is_all = is_page_selected(ids, page);
    let has_any = page.iter().any(|account| ids.contains(&account.id));
    has_any && !is_all
}

pub fn row_state_of(is_selected: bool) -> Option<&'static str> {
    if is_selected {
        return Some("selected");
    }
    None
}
