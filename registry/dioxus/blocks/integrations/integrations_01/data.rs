use crate::components::lib::brand_logos::BrandSlug;

/// One tool the workspace can connect.
#[derive(PartialEq)]
pub struct Integration {
    pub id: &'static str,
    pub brand: BrandSlug,
    /// The id of its category in `CATEGORIES`.
    pub category: &'static str,
    pub description: &'static str,
    /// The first attempt asks for an owner's approval, so the block can
    /// show its error state.
    pub needs_approval: bool,
}

pub struct Category {
    pub id: &'static str,
    pub label: &'static str,
}

pub struct View {
    pub id: &'static str,
    pub label: &'static str,
}

pub struct Page {
    pub title: &'static str,
    pub description: &'static str,
}

pub const PAGE: Page = Page {
    title: "Integrations",
    description: "Connect the tools Fernhollow Studio already uses. Each one only reads what its card says.",
};

pub const CATEGORIES: &[Category] = &[
    Category {
        id: "communication",
        label: "Communication",
    },
    Category {
        id: "files",
        label: "Files and docs",
    },
    Category {
        id: "finance",
        label: "Finance",
    },
    Category {
        id: "developer",
        label: "Developer",
    },
];

pub const VIEWS: &[View] = &[
    View {
        id: "all",
        label: "All",
    },
    View {
        id: "connected",
        label: "Connected",
    },
    View {
        id: "communication",
        label: "Communication",
    },
    View {
        id: "files",
        label: "Files and docs",
    },
    View {
        id: "finance",
        label: "Finance",
    },
    View {
        id: "developer",
        label: "Developer",
    },
];

pub const APPROVER: &str = "Rosa Ilunga";

pub const INTEGRATIONS: &[Integration] = &[
    Integration {
        id: "element",
        brand: BrandSlug::Element,
        category: "communication",
        description: "Posts task updates to an Element room and links each one back to its task.",
        needs_approval: false,
    },
    Integration {
        id: "gmail",
        brand: BrandSlug::Gmail,
        category: "communication",
        description: "Turns emails sent to a project address into tasks, attachments included.",
        needs_approval: false,
    },
    Integration {
        id: "zoom",
        brand: BrandSlug::Zoom,
        category: "communication",
        description: "Adds a call link to a task and logs the call on its timeline when it ends.",
        needs_approval: false,
    },
    Integration {
        id: "google-drive",
        brand: BrandSlug::GoogleDrive,
        category: "files",
        description: "Attaches files from shared drives without copying them.",
        needs_approval: false,
    },
    Integration {
        id: "notion",
        brand: BrandSlug::Notion,
        category: "files",
        description: "Links pages to tasks and keeps their titles in sync.",
        needs_approval: false,
    },
    Integration {
        id: "dropbox",
        brand: BrandSlug::Dropbox,
        category: "files",
        description: "Saves the files people drop on a task into the project\u{2019}s folder.",
        needs_approval: false,
    },
    Integration {
        id: "quickbooks",
        brand: BrandSlug::QuickBooks,
        category: "finance",
        description: "Sends approved hours to draft invoices, one line per project.",
        needs_approval: true,
    },
    Integration {
        id: "stripe",
        brand: BrandSlug::Stripe,
        category: "finance",
        description: "Marks a Fernhollow invoice as paid once its payment comes through.",
        needs_approval: false,
    },
    Integration {
        id: "xero",
        brand: BrandSlug::Xero,
        category: "finance",
        description: "Copies logged expenses into your books with their receipts.",
        needs_approval: false,
    },
    Integration {
        id: "github",
        brand: BrandSlug::GitHub,
        category: "developer",
        description: "Closes a task when the pull request that mentions it is merged.",
        needs_approval: false,
    },
    Integration {
        id: "linear",
        brand: BrandSlug::Linear,
        category: "developer",
        description: "Keeps the status of an issue and its linked task the same, both ways.",
        needs_approval: false,
    },
    Integration {
        id: "sentry",
        brand: BrandSlug::Sentry,
        category: "developer",
        description: "Opens a task for a new error, with a link to the first event.",
        needs_approval: false,
    },
];

pub const INITIALLY_CONNECTED: &[&str] = &["element", "github"];

/// The label of the category `id`, as `CATEGORIES[id].label`.
pub fn category_label_of(id: &str) -> &'static str {
    let found = CATEGORIES.iter().find(|category| category.id == id);
    let Some(category) = found else {
        return "";
    };
    category.label
}

/// The tool's name, as its brand gives it.
pub fn name_of(integration: &Integration) -> &'static str {
    let brand = integration.brand.brand();
    brand.title
}
