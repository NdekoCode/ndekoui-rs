#![allow(dead_code, reason = "an item uses only some of the helpers")]

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Customer {
    pub name: &'static str,
    pub town: &'static str,
    pub plan: &'static str,
    pub orders: u32,
    pub spent: u32,
    pub last_visit: u32,
}

const fn customer(
    name: &'static str,
    town: &'static str,
    plan: &'static str,
    orders: u32,
    spent: u32,
    last_visit: u32,
) -> Customer {
    Customer {
        name,
        town,
        plan,
        orders,
        spent,
        last_visit,
    }
}

pub const CUSTOMERS: [Customer; 12] = [
    customer("Harbor Row Hotel", "Harbor Row", "Weekly", 148, 9200, 1),
    customer("Pinecrest School", "Pinecrest", "Weekly", 96, 5400, 4),
    customer("Saltmarsh Market", "Saltmarsh", "Monthly", 40, 2100, 12),
    customer("Tove Lindahl", "Harbor Row", "None", 22, 310, 2),
    customer("Mill Bridge Tea Room", "Mill Bridge", "Weekly", 71, 3900, 3),
    customer("Milo Brandt", "Pinecrest", "None", 4, 58, 45),
    customer("Lock House", "Mill Bridge", "Monthly", 18, 940, 20),
    customer("Suri Okafor", "Saltmarsh", "None", 31, 420, 6),
    customer("Orchard Kitchen", "Pinecrest", "Monthly", 27, 1650, 9),
    customer("Station Kiosk", "Harbor Row", "Weekly", 110, 4800, 1),
    customer("Ines Varga", "Mill Bridge", "None", 2, 24, 80),
    customer("Smokehouse", "Saltmarsh", "Monthly", 15, 880, 33),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    Town,
    Plan,
    Orders,
    Spent,
    LastVisit,
}

pub const FIELDS: [Field; 5] = [
    Field::Town,
    Field::Plan,
    Field::Orders,
    Field::Spent,
    Field::LastVisit,
];

const TOWNS: [&str; 4] = ["Harbor Row", "Mill Bridge", "Pinecrest", "Saltmarsh"];

const PLANS: [&str; 3] = ["Weekly", "Monthly", "None"];

const WORD_TESTS: [&str; 2] = ["is", "is not"];

const NUMBER_TESTS: [&str; 2] = ["is over", "is under"];

impl Field {
    pub fn label(self) -> &'static str {
        match self {
            Field::Town => "Town",
            Field::Plan => "Plan",
            Field::Orders => "Orders",
            Field::Spent => "Spent",
            Field::LastVisit => "Days since visit",
        }
    }

    pub fn is_number(self) -> bool {
        matches!(self, Field::Orders | Field::Spent | Field::LastVisit)
    }

    pub fn tests(self) -> &'static [&'static str] {
        if self.is_number() {
            return &NUMBER_TESTS;
        }
        &WORD_TESTS
    }

    pub fn options(self) -> &'static [&'static str] {
        match self {
            Field::Town => &TOWNS,
            Field::Plan => &PLANS,
            _ => &[],
        }
    }

    fn first_value(self) -> &'static str {
        match self {
            Field::Orders => "20",
            Field::Spent => "1000",
            Field::LastVisit => "30",
            _ => self.options()[0],
        }
    }
}

pub fn field_named(label: &str) -> Field {
    let mut fields = FIELDS.into_iter();
    let found = fields.find(|field| field.label() == label);
    found.unwrap_or(Field::Town)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub field: Field,
    pub test: &'static str,
    pub value: String,
}

impl Rule {
    pub fn new(field: Field) -> Self {
        Self {
            field,
            test: field.tests()[0],
            value: field.first_value().to_string(),
        }
    }

    pub fn with(field: Field, test: &'static str, value: &str) -> Self {
        Self {
            field,
            test,
            value: value.to_string(),
        }
    }

    pub fn set_field(&mut self, field: Field) {
        if self.field != field {
            *self = Self::new(field);
        }
    }

    pub fn set_test(&mut self, wanted: &str) {
        let mut tests = self.field.tests().iter();
        if let Some(test) = tests.find(|test| **test == wanted) {
            self.test = test;
        }
    }

    pub fn is_ready(&self) -> bool {
        if self.field.is_number() {
            return self.value.trim().parse::<u32>().is_ok();
        }
        !self.value.is_empty()
    }

    pub fn accepts(&self, customer: &Customer) -> bool {
        if !self.is_ready() {
            return true;
        }
        match self.field {
            Field::Town => self.accepts_word(customer.town),
            Field::Plan => self.accepts_word(customer.plan),
            Field::Orders => self.accepts_number(customer.orders),
            Field::Spent => self.accepts_number(customer.spent),
            Field::LastVisit => self.accepts_number(customer.last_visit),
        }
    }

    fn accepts_word(&self, word: &str) -> bool {
        let is_same = word == self.value;
        let wants_same = self.test == WORD_TESTS[0];
        is_same == wants_same
    }

    fn accepts_number(&self, number: u32) -> bool {
        let limit = self.value.trim().parse::<u32>().unwrap_or_default();
        if self.test == NUMBER_TESTS[0] {
            return number > limit;
        }
        number < limit
    }

    pub fn text(&self) -> String {
        format!("{} {} {}", self.field.label(), self.test, self.value)
    }
}
