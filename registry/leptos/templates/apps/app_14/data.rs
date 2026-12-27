use super::model::{Line, Order, Stage};

pub const SHOP_NAME: &str = "Fennmoor Goods";

pub const OWNER_NAME: &str = "Ines Calloway";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProductKind {
    Mug,
    Notebook,
    Planter,
    Candle,
    Lamp,
    Tote,
    Umbrella,
    Shears,
    Print,
    Clock,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Product {
    pub id: &'static str,
    pub name: &'static str,
    pub sku: &'static str,
    pub kind: ProductKind,
    pub shelf: &'static str,
    pub price: i64,
    pub stock: u32,
    pub reorder_at: u32,
    pub target: u32,
}

pub static PRODUCTS: [Product; 10] = [
    Product {
        id: "mug",
        name: "Speckled stoneware mug",
        sku: "FG-1004",
        kind: ProductKind::Mug,
        shelf: "Kitchen",
        price: 1_850,
        stock: 64,
        reorder_at: 20,
        target: 80,
    },
    Product {
        id: "notebook",
        name: "Clothbound notebook",
        sku: "FG-1011",
        kind: ProductKind::Notebook,
        shelf: "Desk",
        price: 1_400,
        stock: 12,
        reorder_at: 25,
        target: 90,
    },
    Product {
        id: "planter",
        name: "Terracotta planter with saucer",
        sku: "FG-1023",
        kind: ProductKind::Planter,
        shelf: "Garden",
        price: 3_200,
        stock: 31,
        reorder_at: 10,
        target: 40,
    },
    Product {
        id: "candle",
        name: "Cedar and moss candle",
        sku: "FG-1030",
        kind: ProductKind::Candle,
        shelf: "Home",
        price: 2_400,
        stock: 0,
        reorder_at: 15,
        target: 60,
    },
    Product {
        id: "lamp",
        name: "Folding paper lamp",
        sku: "FG-1042",
        kind: ProductKind::Lamp,
        shelf: "Home",
        price: 7_900,
        stock: 9,
        reorder_at: 6,
        target: 18,
    },
    Product {
        id: "tote",
        name: "Waxed canvas tote",
        sku: "FG-1055",
        kind: ProductKind::Tote,
        shelf: "Carry",
        price: 4_600,
        stock: 27,
        reorder_at: 12,
        target: 45,
    },
    Product {
        id: "umbrella",
        name: "Ash handle umbrella",
        sku: "FG-1061",
        kind: ProductKind::Umbrella,
        shelf: "Carry",
        price: 5_800,
        stock: 5,
        reorder_at: 8,
        target: 24,
    },
    Product {
        id: "shears",
        name: "Forged garden shears",
        sku: "FG-1068",
        kind: ProductKind::Shears,
        shelf: "Garden",
        price: 3_900,
        stock: 18,
        reorder_at: 8,
        target: 30,
    },
    Product {
        id: "print",
        name: "Fen at dusk print, A3",
        sku: "FG-1074",
        kind: ProductKind::Print,
        shelf: "Home",
        price: 2_900,
        stock: 40,
        reorder_at: 10,
        target: 50,
    },
    Product {
        id: "clock",
        name: "Oak wall clock",
        sku: "FG-1080",
        kind: ProductKind::Clock,
        shelf: "Home",
        price: 8_400,
        stock: 7,
        reorder_at: 5,
        target: 15,
    },
];

pub fn product_of(id: &str) -> &'static Product {
    let found = PRODUCTS.iter().find(|product| product.id == id);
    found.unwrap_or(&PRODUCTS[0])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Customer {
    pub id: &'static str,
    pub name: &'static str,
    pub email: &'static str,
    pub town: &'static str,
    pub address: &'static str,
    pub since: &'static str,
}

pub static CUSTOMERS: [Customer; 7] = [
    Customer {
        id: "maren",
        name: "Maren Oduya",
        email: "maren@oduya.example",
        town: "Harrowgate Quay",
        address: "14 Cooper Row",
        since: "Mar 2024",
    },
    Customer {
        id: "tobias",
        name: "Tobias Lindqvist",
        email: "tobias@lindqvist.example",
        town: "Ostervik",
        address: "3 Mill Passage",
        since: "Nov 2024",
    },
    Customer {
        id: "priya",
        name: "Priya Venkataraman",
        email: "priya@venkat.example",
        town: "Lower Saltmarsh",
        address: "Flat 9, 61 Tannery Street",
        since: "Jan 2025",
    },
    Customer {
        id: "emeka",
        name: "Emeka Balogun",
        email: "emeka@balogun.example",
        town: "Wrenhill",
        address: "27 Orchard Lane",
        since: "Jun 2025",
    },
    Customer {
        id: "sofia",
        name: "Sofia Marchetti",
        email: "sofia@marchetti.example",
        town: "Castel Verro",
        address: "8 Via del Forno",
        since: "Aug 2025",
    },
    Customer {
        id: "jonah",
        name: "Jonah Whitcombe-Ferreira",
        email: "jonah@whitcombe.example",
        town: "Alder Point",
        address: "102 Lighthouse Road",
        since: "Feb 2026",
    },
    Customer {
        id: "yuki",
        name: "Yuki Tanabe",
        email: "yuki@tanabe.example",
        town: "Minami Cove",
        address: "5 Harbour Steps",
        since: "May 2026",
    },
];

pub fn customer_of(id: &str) -> &'static Customer {
    let found = CUSTOMERS.iter().find(|customer| customer.id == id);
    found.unwrap_or(&CUSTOMERS[0])
}

fn line(product: &'static str, quantity: u32) -> Line {
    Line {
        product,
        quantity,
        is_picked: false,
    }
}

fn picked(product: &'static str, quantity: u32) -> Line {
    Line {
        product,
        quantity,
        is_picked: true,
    }
}

fn order(
    number: u32,
    customer: &'static str,
    placed: &'static str,
    stage: Stage,
    shipping: i64,
    lines: Vec<Line>,
) -> Order {
    Order {
        number,
        customer,
        placed,
        stage,
        shipping,
        lines,
        tracking: None,
    }
}

fn with_tracking(mut order: Order, tracking: &str) -> Order {
    order.tracking = Some(tracking.to_string());
    order
}

pub fn starting_orders() -> Vec<Order> {
    let shipped = order(
        2038,
        "sofia",
        "Dec 21, 16:20",
        Stage::Shipped,
        650,
        vec![picked("lamp", 1), picked("print", 2)],
    );
    let shipped_later = order(
        2036,
        "tobias",
        "Dec 20, 11:05",
        Stage::Shipped,
        900,
        vec![picked("clock", 1)],
    );
    let delivered = order(
        2031,
        "maren",
        "Dec 17, 09:48",
        Stage::Delivered,
        450,
        vec![picked("mug", 4), picked("notebook", 2)],
    );
    let delivered_earlier = order(
        2029,
        "emeka",
        "Dec 16, 18:31",
        Stage::Delivered,
        650,
        vec![picked("shears", 1), picked("planter", 2)],
    );
    vec![
        order(
            2045,
            "priya",
            "Dec 23, 10:42",
            Stage::New,
            450,
            vec![line("mug", 2), line("notebook", 3), line("tote", 1)],
        ),
        order(
            2044,
            "jonah",
            "Dec 23, 09:15",
            Stage::New,
            900,
            vec![line("candle", 2), line("planter", 1)],
        ),
        order(
            2043,
            "yuki",
            "Dec 22, 21:37",
            Stage::New,
            1_200,
            vec![line("umbrella", 1), line("print", 1)],
        ),
        order(
            2041,
            "maren",
            "Dec 22, 14:03",
            Stage::Packed,
            450,
            vec![picked("clock", 1), picked("mug", 1)],
        ),
        order(
            2040,
            "emeka",
            "Dec 22, 08:26",
            Stage::Packed,
            650,
            vec![picked("shears", 2)],
        ),
        with_tracking(shipped, "FMP48213077"),
        with_tracking(shipped_later, "FMP48209951"),
        with_tracking(delivered, "FMP48190264"),
        with_tracking(delivered_earlier, "FMP48187730"),
        order(
            2027,
            "sofia",
            "Dec 15, 12:12",
            Stage::Cancelled,
            450,
            vec![line("candle", 1)],
        ),
    ]
}
