#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Listing {
    pub symbol: &'static str,
    pub name: &'static str,
    pub sector: &'static str,
    pub close: i64,
}

pub static LISTINGS: [Listing; 7] = [
    Listing {
        symbol: "ORVX",
        name: "Orvane Minerals",
        sector: "Materials",
        close: 8_412,
    },
    Listing {
        symbol: "TLWD",
        name: "Tallowood Energy",
        sector: "Utilities",
        close: 14_236,
    },
    Listing {
        symbol: "PNHV",
        name: "Pinehaven Freight",
        sector: "Transport",
        close: 5_178,
    },
    Listing {
        symbol: "QSTR",
        name: "Quillstar Optics",
        sector: "Hardware",
        close: 31_690,
    },
    Listing {
        symbol: "MRBW",
        name: "Marrowbell Foods",
        sector: "Food",
        close: 2_944,
    },
    Listing {
        symbol: "SLKD",
        name: "Silkdale Textiles",
        sector: "Apparel",
        close: 6_705,
    },
    Listing {
        symbol: "GRNH",
        name: "Greenholt Rail",
        sector: "Transport",
        close: 19_850,
    },
];

pub const STARTING_CASH: i64 = 2_486_350;

pub static STARTING_LOTS: [(usize, u32, i64); 3] =
    [(0, 120, 8_290), (3, 40, 32_115), (4, 300, 2_871)];

pub static STARTING_ORDERS: [(usize, bool, u32, i64); 2] =
    [(1, true, 50, 14_020), (3, false, 20, 32_400)];
