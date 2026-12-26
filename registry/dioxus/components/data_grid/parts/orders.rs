#![allow(dead_code, reason = "an item uses only some of the helpers")]

use std::cmp::Ordering;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Status {
    Draft,
    Packed,
    Shipped,
    Late,
}

pub const STATUSES: [Status; 4] = [Status::Draft, Status::Packed, Status::Shipped, Status::Late];

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::Packed => "Packed",
            Self::Shipped => "Shipped",
            Self::Late => "Late",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Column {
    Customer,
    Region,
    Status,
    Owner,
    Due,
    Amount,
}

pub const COLUMNS: [Column; 6] = [
    Column::Customer,
    Column::Region,
    Column::Status,
    Column::Owner,
    Column::Due,
    Column::Amount,
];

impl Column {
    pub fn label(self) -> &'static str {
        match self {
            Self::Customer => "Customer",
            Self::Region => "Region",
            Self::Status => "Status",
            Self::Owner => "Owner",
            Self::Due => "Due",
            Self::Amount => "Amount",
        }
    }

    pub fn is_figure(self) -> bool {
        self == Self::Amount
    }

    pub fn align_class(self) -> &'static str {
        if self.is_figure() {
            return "text-right tabular-nums";
        }
        "text-left"
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Order {
    pub id: u32,
    pub customer: &'static str,
    pub region: &'static str,
    pub status: Status,
    pub owner: &'static str,
    pub due_day: u32,
    pub amount: u32,
}

const fn order(
    id: u32,
    customer: &'static str,
    region: &'static str,
    status: Status,
    owner: &'static str,
    due_day: u32,
    amount: u32,
) -> Order {
    Order {
        id,
        customer,
        region,
        status,
        owner,
        due_day,
        amount,
    }
}

pub const REGIONS: [&str; 3] = ["Coast", "Highlands", "Valley"];

pub const OWNERS: [&str; 4] = ["Ines Varga", "Milo Brandt", "Suri Okafor", "Tove Lindahl"];

pub const ORDERS: [Order; 12] = [
    order(
        4101,
        "Alder Bakery",
        "Coast",
        Status::Packed,
        "Ines Varga",
        4,
        1840,
    ),
    order(
        4102,
        "Bluestem Market",
        "Valley",
        Status::Shipped,
        "Milo Brandt",
        2,
        6120,
    ),
    order(
        4103,
        "Cobble and Rye",
        "Highlands",
        Status::Late,
        "Suri Okafor",
        1,
        975,
    ),
    order(
        4104,
        "Dune Pantry",
        "Coast",
        Status::Draft,
        "Tove Lindahl",
        11,
        3310,
    ),
    order(
        4105,
        "Elm Street Kitchen",
        "Valley",
        Status::Packed,
        "Ines Varga",
        6,
        2460,
    ),
    order(
        4106,
        "Fennel House",
        "Highlands",
        Status::Shipped,
        "Tove Lindahl",
        3,
        4785,
    ),
    order(
        4107,
        "Granary Nine",
        "Coast",
        Status::Shipped,
        "Milo Brandt",
        5,
        7240,
    ),
    order(
        4108,
        "Hearth Supply",
        "Valley",
        Status::Draft,
        "Suri Okafor",
        14,
        1290,
    ),
    order(
        4109,
        "Ivy Lane Deli",
        "Highlands",
        Status::Late,
        "Ines Varga",
        1,
        560,
    ),
    order(
        4110,
        "Juniper Foods",
        "Coast",
        Status::Packed,
        "Suri Okafor",
        8,
        3975,
    ),
    order(
        4111,
        "Kestrel Coffee",
        "Valley",
        Status::Draft,
        "Milo Brandt",
        12,
        2015,
    ),
    order(
        4112,
        "Larder and Co",
        "Highlands",
        Status::Packed,
        "Tove Lindahl",
        7,
        5630,
    ),
];

pub fn grouped_digits(value: u32) -> String {
    let digits = value.to_string();
    let count = digits.len();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        let left = count - index;
        let starts_group = index > 0 && left.is_multiple_of(3);
        if starts_group {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

pub fn amount_text(amount: u32) -> String {
    format!("${}", grouped_digits(amount))
}

pub fn due_text(day: u32) -> String {
    format!("{day} Mar")
}

pub fn text_of(order: &Order, column: Column) -> String {
    match column {
        Column::Customer => order.customer.to_string(),
        Column::Region => order.region.to_string(),
        Column::Status => order.status.label().to_string(),
        Column::Owner => order.owner.to_string(),
        Column::Due => due_text(order.due_day),
        Column::Amount => amount_text(order.amount),
    }
}

pub fn compare(first: &Order, second: &Order, column: Column) -> Ordering {
    match column {
        Column::Due => first.due_day.cmp(&second.due_day),
        Column::Amount => first.amount.cmp(&second.amount),
        _ => text_of(first, column).cmp(&text_of(second, column)),
    }
}

pub fn total_of(orders: &[Order]) -> u32 {
    orders.iter().map(|order| order.amount).sum()
}
