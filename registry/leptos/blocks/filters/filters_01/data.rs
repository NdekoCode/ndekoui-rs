#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InvoiceStatus {
    Paid,
    Open,
    Overdue,
}

/// The invoices a status tab keeps: all of them, or those of one status.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StatusFilter {
    All,
    Of(InvoiceStatus),
}

#[derive(PartialEq)]
pub struct Invoice {
    pub id: &'static str,
    pub number: &'static str,
    pub client: &'static str,
    pub issued_on: &'static str,
    pub amount: f64,
    pub status: InvoiceStatus,
}

/// The lowest and the highest amount kept, in euros.
pub type AmountRange = (f64, f64);

pub struct AmountPreset {
    pub label: &'static str,
    pub range: AmountRange,
}

pub struct Workspace {
    pub title: &'static str,
    pub period: &'static str,
}

pub struct AmountBounds {
    pub min: f64,
    pub max: f64,
    pub step: f64,
    /// The two thumbs never come closer than this, so a range always holds
    /// something.
    pub min_gap: f64,
}

pub struct StatusOption {
    pub id: StatusFilter,
    pub label: &'static str,
}

pub struct StatusDetails {
    pub label: &'static str,
    pub color: &'static str,
}

pub const WORKSPACE: Workspace = Workspace {
    title: "Invoices",
    period: "September and October",
};

pub const AMOUNT_BOUNDS: AmountBounds = AmountBounds {
    min: 0.0,
    max: 6000.0,
    step: 50.0,
    min_gap: 250.0,
};

pub const HISTOGRAM_BIN_COUNT: usize = 24;

pub const STATUS_FILTERS: &[StatusOption] = &[
    StatusOption {
        id: StatusFilter::All,
        label: "All",
    },
    StatusOption {
        id: StatusFilter::Of(InvoiceStatus::Paid),
        label: "Paid",
    },
    StatusOption {
        id: StatusFilter::Of(InvoiceStatus::Open),
        label: "Open",
    },
    StatusOption {
        id: StatusFilter::Of(InvoiceStatus::Overdue),
        label: "Overdue",
    },
];

/// The word that names `filter`, as the tabs' values and the sentences
/// write it.
pub fn status_value_of(filter: StatusFilter) -> &'static str {
    match filter {
        StatusFilter::All => "all",
        StatusFilter::Of(InvoiceStatus::Paid) => "paid",
        StatusFilter::Of(InvoiceStatus::Open) => "open",
        StatusFilter::Of(InvoiceStatus::Overdue) => "overdue",
    }
}

pub fn status_details_of(status: InvoiceStatus) -> StatusDetails {
    match status {
        InvoiceStatus::Paid => StatusDetails {
            label: "Paid",
            color: "var(--success)",
        },
        InvoiceStatus::Open => StatusDetails {
            label: "Open",
            color: "var(--info)",
        },
        InvoiceStatus::Overdue => StatusDetails {
            label: "Overdue",
            color: "var(--destructive)",
        },
    }
}

pub const AMOUNT_PRESETS: &[AmountPreset] = &[
    AmountPreset {
        label: "Under €500",
        range: (0.0, 500.0),
    },
    AmountPreset {
        label: "€500 to €2,000",
        range: (500.0, 2000.0),
    },
    AmountPreset {
        label: "Over €2,000",
        range: (2000.0, 6000.0),
    },
];

pub const INVOICES: &[Invoice] = &[
    Invoice {
        id: "inv-01",
        number: "INV-2041",
        client: "Fernhollow Bakery",
        issued_on: "Oct 28",
        amount: 180.0,
        status: InvoiceStatus::Open,
    },
    Invoice {
        id: "inv-02",
        number: "INV-2040",
        client: "Saltmarsh Press",
        issued_on: "Oct 27",
        amount: 1240.0,
        status: InvoiceStatus::Open,
    },
    Invoice {
        id: "inv-03",
        number: "INV-2039",
        client: "Okapi Freight",
        issued_on: "Oct 25",
        amount: 4860.0,
        status: InvoiceStatus::Open,
    },
    Invoice {
        id: "inv-04",
        number: "INV-2038",
        client: "Quillmark Studio",
        issued_on: "Oct 24",
        amount: 320.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-05",
        number: "INV-2037",
        client: "Driftwood Yoga",
        issued_on: "Oct 22",
        amount: 95.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-06",
        number: "INV-2036",
        client: "Brightmoor Dental",
        issued_on: "Oct 21",
        amount: 760.0,
        status: InvoiceStatus::Open,
    },
    Invoice {
        id: "inv-07",
        number: "INV-2035",
        client: "Tessaro Labs",
        issued_on: "Oct 20",
        amount: 2150.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-08",
        number: "INV-2034",
        client: "Marula Kitchens",
        issued_on: "Oct 18",
        amount: 410.0,
        status: InvoiceStatus::Overdue,
    },
    Invoice {
        id: "inv-09",
        number: "INV-2033",
        client: "Cobalt Ridge Hotel",
        issued_on: "Oct 17",
        amount: 3420.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-10",
        number: "INV-2032",
        client: "Ironbark Builders",
        issued_on: "Oct 15",
        amount: 1680.0,
        status: InvoiceStatus::Open,
    },
    Invoice {
        id: "inv-11",
        number: "INV-2031",
        client: "Petrel Analytics",
        issued_on: "Oct 14",
        amount: 260.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-12",
        number: "INV-2030",
        client: "Lumen Atelier",
        issued_on: "Oct 12",
        amount: 540.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-13",
        number: "INV-2029",
        client: "Fernhollow Bakery",
        issued_on: "Oct 10",
        amount: 145.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-14",
        number: "INV-2028",
        client: "Okapi Freight",
        issued_on: "Oct 9",
        amount: 5620.0,
        status: InvoiceStatus::Overdue,
    },
    Invoice {
        id: "inv-15",
        number: "INV-2027",
        client: "Saltmarsh Press",
        issued_on: "Oct 7",
        amount: 880.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-16",
        number: "INV-2026",
        client: "Quillmark Studio",
        issued_on: "Oct 6",
        amount: 1320.0,
        status: InvoiceStatus::Overdue,
    },
    Invoice {
        id: "inv-17",
        number: "INV-2025",
        client: "Driftwood Yoga",
        issued_on: "Oct 3",
        amount: 210.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-18",
        number: "INV-2024",
        client: "Tessaro Labs",
        issued_on: "Oct 2",
        amount: 2780.0,
        status: InvoiceStatus::Open,
    },
    Invoice {
        id: "inv-19",
        number: "INV-2023",
        client: "Brightmoor Dental",
        issued_on: "Sep 30",
        amount: 690.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-20",
        number: "INV-2022",
        client: "Marula Kitchens",
        issued_on: "Sep 28",
        amount: 365.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-21",
        number: "INV-2021",
        client: "Petrel Analytics",
        issued_on: "Sep 26",
        amount: 1960.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-22",
        number: "INV-2020",
        client: "Cobalt Ridge Hotel",
        issued_on: "Sep 24",
        amount: 470.0,
        status: InvoiceStatus::Overdue,
    },
    Invoice {
        id: "inv-23",
        number: "INV-2019",
        client: "Lumen Atelier",
        issued_on: "Sep 23",
        amount: 1150.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-24",
        number: "INV-2018",
        client: "Ironbark Builders",
        issued_on: "Sep 21",
        amount: 3980.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-25",
        number: "INV-2017",
        client: "Fernhollow Bakery",
        issued_on: "Sep 19",
        amount: 230.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-26",
        number: "INV-2016",
        client: "Saltmarsh Press",
        issued_on: "Sep 17",
        amount: 615.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-27",
        number: "INV-2015",
        client: "Driftwood Yoga",
        issued_on: "Sep 15",
        amount: 120.0,
        status: InvoiceStatus::Overdue,
    },
    Invoice {
        id: "inv-28",
        number: "INV-2014",
        client: "Quillmark Studio",
        issued_on: "Sep 12",
        amount: 940.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-29",
        number: "INV-2013",
        client: "Tessaro Labs",
        issued_on: "Sep 10",
        amount: 1490.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-30",
        number: "INV-2012",
        client: "Okapi Freight",
        issued_on: "Sep 8",
        amount: 2460.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-31",
        number: "INV-2011",
        client: "Brightmoor Dental",
        issued_on: "Sep 5",
        amount: 335.0,
        status: InvoiceStatus::Paid,
    },
    Invoice {
        id: "inv-32",
        number: "INV-2010",
        client: "Marula Kitchens",
        issued_on: "Sep 3",
        amount: 780.0,
        status: InvoiceStatus::Paid,
    },
];
