#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RequestStatus {
    Open,
    Planned,
    Building,
    Shipped,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct FeatureRequest {
    pub id: &'static str,
    pub title: &'static str,
    /// The customer who asked first; the others who asked are counted.
    pub company: &'static str,
    pub others: usize,
    pub votes: u32,
    pub status: RequestStatus,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NavId {
    Inbox,
    Requests,
    Roadmap,
    Changelog,
    Customers,
}

pub struct NavItem {
    pub id: NavId,
    pub label: &'static str,
    pub count: Option<u32>,
}

pub struct Hero {
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub primary_action: &'static str,
    pub secondary_action: &'static str,
}

pub const HERO: Hero = Hero {
    eyebrow: "Feedback, roadmap and changelog in one place",
    title: "Hear every customer, then ship what they asked for",
    description: "Requests from email, chat and calls land in one list, ranked by how many customers asked. Mark one shipped and everyone who asked hears about it.",
    primary_action: "Start for free",
    secondary_action: "Book a demo",
};

pub const WORKSPACE: &str = "Harbor & Pine";

pub const NAV: &[NavItem] = &[
    NavItem {
        id: NavId::Inbox,
        label: "Inbox",
        count: Some(12),
    },
    NavItem {
        id: NavId::Requests,
        label: "Requests",
        count: None,
    },
    NavItem {
        id: NavId::Roadmap,
        label: "Roadmap",
        count: None,
    },
    NavItem {
        id: NavId::Changelog,
        label: "Changelog",
        count: None,
    },
    NavItem {
        id: NavId::Customers,
        label: "Customers",
        count: None,
    },
];

pub const FILTERS: &[&str] = &["Open", "Planned", "Shipped"];

pub const REQUESTS: &[FeatureRequest] = &[
    FeatureRequest {
        id: "csv",
        title: "Export reports to CSV",
        company: "Lumen Labs",
        others: 47,
        votes: 48,
        status: RequestStatus::Planned,
    },
    FeatureRequest {
        id: "dark",
        title: "Dark mode for the dashboard",
        company: "Northwind Atelier",
        others: 40,
        votes: 41,
        status: RequestStatus::Building,
    },
    FeatureRequest {
        id: "key",
        title: "Sign in with a security key",
        company: "Brightwater Clinic",
        others: 32,
        votes: 33,
        status: RequestStatus::Planned,
    },
    FeatureRequest {
        id: "tags",
        title: "Edit the tags of many requests at once",
        company: "Copperfield and Co",
        others: 26,
        votes: 27,
        status: RequestStatus::Open,
    },
    FeatureRequest {
        id: "digest",
        title: "A weekly digest by email",
        company: "Sable Studio",
        others: 1,
        votes: 2,
        status: RequestStatus::Open,
    },
];

/// The request the demonstration brings in at the top of the list.
pub const ARRIVING: FeatureRequest = FeatureRequest {
    id: "share",
    title: "Share a saved view with a link",
    company: "Pinecone Bakery",
    others: 0,
    votes: 1,
    status: RequestStatus::Open,
};
