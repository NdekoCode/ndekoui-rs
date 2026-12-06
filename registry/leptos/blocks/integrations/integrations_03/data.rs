use crate::components::lib::brand_logos::BrandSlug;

pub struct ToolArea {
    #[allow(dead_code, reason = "React reads it, this flavour does not")]
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub link_label: &'static str,
    pub brands: &'static [BrandSlug],
}

pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
}

pub const SECTION: Section = Section {
    title: "Integrations by what they help with",
    description: "Each tool adds what it knows to the task it is about, and disconnects from the same page in Fernhollow.",
};

pub const AREAS: &[ToolArea] = &[
    ToolArea {
        id: "communication",
        title: "Communication",
        description: "Calls, chats and mail that point back to the task they are about.",
        link_label: "See communication tools",
        brands: &[
            BrandSlug::Gmail,
            BrandSlug::Element,
            BrandSlug::Zoom,
            BrandSlug::GoogleMeet,
            BrandSlug::Telegram,
            BrandSlug::Loom,
            BrandSlug::Mattermost,
        ],
    },
    ToolArea {
        id: "files",
        title: "Files and docs",
        description: "Attach files and pages without copying them, and keep their titles current.",
        link_label: "See file and doc tools",
        brands: &[
            BrandSlug::Notion,
            BrandSlug::GoogleDrive,
            BrandSlug::Dropbox,
            BrandSlug::Figma,
            BrandSlug::GoogleDocs,
            BrandSlug::Confluence,
            BrandSlug::Box,
        ],
    },
    ToolArea {
        id: "finance",
        title: "Finance",
        description: "Approved hours and expenses go to invoices, payroll and your books.",
        link_label: "See finance tools",
        brands: &[
            BrandSlug::Stripe,
            BrandSlug::QuickBooks,
            BrandSlug::Xero,
            BrandSlug::PayPal,
            BrandSlug::Gusto,
            BrandSlug::Square,
            BrandSlug::Revolut,
        ],
    },
    ToolArea {
        id: "developer",
        title: "Developer",
        description: "Pull requests, issues, errors and deploys update the tasks they mention.",
        link_label: "See developer tools",
        brands: &[
            BrandSlug::GitHub,
            BrandSlug::Linear,
            BrandSlug::GitLab,
            BrandSlug::Jira,
            BrandSlug::Sentry,
            BrandSlug::Bitbucket,
            BrandSlug::Zapier,
        ],
    },
];
