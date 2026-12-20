pub struct Site {
    pub name: &'static str,
    pub home_href: &'static str,
    pub status_href: &'static str,
    pub support_href: &'static str,
    pub support_address: &'static str,
    pub continue_href: &'static str,
}

pub struct Incident {
    pub service: &'static str,
    pub note: &'static str,
}

pub const SITE: Site = Site {
    name: "Alderbrook",
    home_href: "#",
    status_href: "https://status.copperleaf.example",
    support_href: "mailto:help@copperleaf.example",
    support_address: "help@copperleaf.example",
    continue_href: "#invoices",
};

pub const ERROR_ID: &str = "req_8f3k2q7wm4x1";

pub const INCIDENT: Incident = Incident {
    service: "Invoices service",
    note: "Slower than usual since 09:12 UTC",
};
