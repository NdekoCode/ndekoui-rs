use super::model::{Category, Goal, Subscription, Transaction};

pub const APP_NAME: &str = "Hearthledger";

pub const OWNER_NAME: &str = "Nadia Ferrow";

pub const TODAY: u32 = 23;

pub const LAST_MONTH: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Month {
    pub name: &'static str,
    pub short: &'static str,
    pub days: u32,
}

pub static MONTHS: [Month; 3] = [
    Month {
        name: "October 2026",
        short: "Oct",
        days: 31,
    },
    Month {
        name: "November 2026",
        short: "Nov",
        days: 30,
    },
    Month {
        name: "December 2026",
        short: "Dec",
        days: 31,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Account {
    pub id: &'static str,
    pub name: &'static str,
    pub note: &'static str,
    pub opening: i64,
}

pub const EVERYDAY: &str = "everyday";

pub const SAVINGS: &str = "savings";

pub const CARD: &str = "card";

pub static ACCOUNTS: [Account; 3] = [
    Account {
        id: EVERYDAY,
        name: "Everyday",
        note: "Fernwick Bank, ends 4410",
        opening: 184_230,
    },
    Account {
        id: SAVINGS,
        name: "Savings",
        note: "Fernwick Bank, ends 0927",
        opening: 612_000,
    },
    Account {
        id: CARD,
        name: "Credit card",
        note: "Tallow Card, ends 7703",
        opening: -21_450,
    },
];

pub fn account_name_of(id: &str) -> &'static str {
    let found = ACCOUNTS.iter().find(|account| account.id == id);
    found.map_or("Account", |account| account.name)
}

pub static STARTING_LIMITS: [i64; 7] = [52_000, 142_000, 26_000, 14_000, 9_000, 18_000, 7_000];

#[derive(Clone)]
struct Entry(usize, u32, &'static str, Category, &'static str, i64);

static ENTRIES: [Entry; 51] = [
    Entry(
        0,
        1,
        "Alder Studio, salary",
        Category::Income,
        EVERYDAY,
        412_000,
    ),
    Entry(
        0,
        2,
        "Rent, Quarry Lane",
        Category::Home,
        EVERYDAY,
        -128_000,
    ),
    Entry(
        0,
        3,
        "Greenbasket Market",
        Category::Groceries,
        CARD,
        -8_640,
    ),
    Entry(
        0,
        5,
        "City tram pass",
        Category::Transport,
        EVERYDAY,
        -6_200,
    ),
    Entry(0, 7, "Lumo Pictures", Category::Subscriptions, CARD, -1_299),
    Entry(0, 9, "Noodle Corner", Category::Eating, CARD, -3_480),
    Entry(
        0,
        10,
        "Greenbasket Market",
        Category::Groceries,
        CARD,
        -11_215,
    ),
    Entry(
        0,
        13,
        "Riverside Dental",
        Category::Health,
        EVERYDAY,
        -7_500,
    ),
    Entry(0, 15, "Power and water", Category::Home, EVERYDAY, -9_340),
    Entry(
        0,
        17,
        "Greenbasket Market",
        Category::Groceries,
        CARD,
        -9_870,
    ),
    Entry(0, 19, "The Paper Lantern", Category::Eating, CARD, -6_720),
    Entry(0, 21, "Hillside Climbing", Category::Fun, CARD, -4_200),
    Entry(0, 24, "Card payment", Category::Transfer, EVERYDAY, -45_000),
    Entry(0, 24, "Card payment", Category::Transfer, CARD, 45_000),
    Entry(
        0,
        27,
        "Greenbasket Market",
        Category::Groceries,
        CARD,
        -10_405,
    ),
    Entry(
        1,
        1,
        "Alder Studio, salary",
        Category::Income,
        EVERYDAY,
        412_000,
    ),
    Entry(
        1,
        2,
        "Rent, Quarry Lane",
        Category::Home,
        EVERYDAY,
        -128_000,
    ),
    Entry(
        1,
        4,
        "Greenbasket Market",
        Category::Groceries,
        CARD,
        -9_930,
    ),
    Entry(
        1,
        5,
        "City tram pass",
        Category::Transport,
        EVERYDAY,
        -6_200,
    ),
    Entry(1, 7, "Lumo Pictures", Category::Subscriptions, CARD, -1_299),
    Entry(1, 8, "Moss and Rye Bakery", Category::Eating, CARD, -2_160),
    Entry(
        1,
        11,
        "Greenbasket Market",
        Category::Groceries,
        CARD,
        -12_580,
    ),
    Entry(1, 14, "Winter coat", Category::Fun, CARD, -16_900),
    Entry(1, 15, "Power and water", Category::Home, EVERYDAY, -10_120),
    Entry(
        1,
        18,
        "Greenbasket Market",
        Category::Groceries,
        CARD,
        -8_310,
    ),
    Entry(1, 20, "Noodle Corner", Category::Eating, CARD, -4_150),
    Entry(1, 22, "Pharmacy on Fifth", Category::Health, CARD, -2_745),
    Entry(1, 24, "Card payment", Category::Transfer, EVERYDAY, -52_000),
    Entry(1, 24, "Card payment", Category::Transfer, CARD, 52_000),
    Entry(
        1,
        28,
        "Greenbasket Market",
        Category::Groceries,
        CARD,
        -11_090,
    ),
    Entry(
        2,
        1,
        "Alder Studio, salary",
        Category::Income,
        EVERYDAY,
        412_000,
    ),
    Entry(
        2,
        2,
        "Rent, Quarry Lane",
        Category::Home,
        EVERYDAY,
        -128_000,
    ),
    Entry(
        2,
        2,
        "Greenbasket Market",
        Category::Groceries,
        CARD,
        -9_460,
    ),
    Entry(2, 4, "Moss and Rye Bakery", Category::Eating, CARD, -1_890),
    Entry(
        2,
        5,
        "City tram pass",
        Category::Transport,
        EVERYDAY,
        -6_200,
    ),
    Entry(
        2,
        6,
        "Ticket to Ostervik",
        Category::Transport,
        CARD,
        -8_900,
    ),
    Entry(2, 7, "Lumo Pictures", Category::Subscriptions, CARD, -1_299),
    Entry(
        2,
        9,
        "Greenbasket Market",
        Category::Groceries,
        CARD,
        -13_275,
    ),
    Entry(
        2,
        10,
        "Tidepool Music",
        Category::Subscriptions,
        CARD,
        -1_099,
    ),
    Entry(2, 11, "The Paper Lantern", Category::Eating, CARD, -8_840),
    Entry(2, 12, "Used lens, sold", Category::Income, EVERYDAY, 14_500),
    Entry(2, 13, "Gifts, Fennmoor Goods", Category::Fun, CARD, -12_640),
    Entry(2, 15, "Power and water", Category::Home, EVERYDAY, -11_460),
    Entry(
        2,
        16,
        "Greenbasket Market",
        Category::Groceries,
        CARD,
        -10_720,
    ),
    Entry(
        2,
        17,
        "Gym, Hillside",
        Category::Subscriptions,
        CARD,
        -3_900,
    ),
    Entry(2, 18, "Noodle Corner", Category::Eating, CARD, -3_975),
    Entry(2, 19, "Pharmacy on Fifth", Category::Health, CARD, -1_830),
    Entry(2, 20, "Concert, two seats", Category::Fun, CARD, -7_600),
    Entry(
        2,
        21,
        "Greenbasket Market",
        Category::Groceries,
        CARD,
        -9_185,
    ),
    Entry(2, 22, "Moss and Rye Bakery", Category::Eating, CARD, -2_430),
    Entry(2, 23, "Corner hardware shop", Category::Home, CARD, -2_210),
];

pub fn starting_transactions() -> Vec<Transaction> {
    let mut transactions = Vec::new();
    for (index, entry) in ENTRIES.iter().enumerate() {
        transactions.push(Transaction {
            id: index as u32 + 1,
            month: entry.0,
            day: entry.1,
            payee: entry.2.to_string(),
            category: entry.3,
            account: entry.4,
            amount: entry.5,
        });
    }
    transactions
}

fn subscription(
    id: &'static str,
    name: &'static str,
    note: &'static str,
    day: u32,
    amount: i64,
) -> Subscription {
    Subscription {
        id,
        name,
        note,
        day,
        amount,
        is_active: true,
    }
}

pub fn starting_subscriptions() -> Vec<Subscription> {
    let paused = Subscription {
        is_active: false,
        ..subscription("lingo", "Lingo Garden", "Language lessons", 12, 999)
    };
    vec![
        subscription("lumo", "Lumo Pictures", "Films and series", 7, 1_299),
        subscription("tidepool", "Tidepool Music", "Family plan", 10, 1_099),
        paused,
        subscription("gym", "Gym, Hillside", "Monthly pass", 17, 3_900),
        subscription("cloud", "Loft Storage", "2 TB of backup", 26, 999),
        subscription("paper", "The Harbour Post", "Weekend edition", 28, 1_450),
    ]
}

pub fn starting_goals() -> Vec<Goal> {
    vec![
        Goal {
            id: "cushion",
            name: "Three months of rent",
            due: "June 2027",
            saved: 291_000,
            target: 384_000,
        },
        Goal {
            id: "trip",
            name: "Train trip to the coast",
            due: "April 2027",
            saved: 62_500,
            target: 140_000,
        },
        Goal {
            id: "bike",
            name: "A bike that fits",
            due: "March 2027",
            saved: 78_000,
            target: 90_000,
        },
    ]
}
