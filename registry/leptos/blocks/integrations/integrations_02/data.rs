use crate::components::lib::brand_logos::BrandSlug;

pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
    pub action: &'static str,
}

pub struct LogoRow {
    /// Pixels per second.
    pub speed: f64,
    pub reverse: bool,
    pub brands: &'static [BrandSlug],
}

pub const SECTION: Section = Section {
    title: "Connect Fernhollow to the tools your studio already uses",
    description: "Mail, calls, files, invoices and pull requests land on the task they belong to, so nobody copies links between tabs.",
    action: "Browse integrations",
};

pub const ROWS: &[LogoRow] = &[
    LogoRow {
        speed: 22.0,
        reverse: false,
        brands: &[
            BrandSlug::Gmail,
            BrandSlug::GitHub,
            BrandSlug::GoogleDrive,
            BrandSlug::Stripe,
            BrandSlug::Zoom,
            BrandSlug::Figma,
            BrandSlug::Linear,
            BrandSlug::Xero,
            BrandSlug::Telegram,
            BrandSlug::Notion,
        ],
    },
    LogoRow {
        speed: 15.0,
        reverse: true,
        brands: &[
            BrandSlug::Element,
            BrandSlug::QuickBooks,
            BrandSlug::GitLab,
            BrandSlug::Dropbox,
            BrandSlug::GoogleMeet,
            BrandSlug::Sentry,
            BrandSlug::PayPal,
            BrandSlug::Confluence,
            BrandSlug::Zapier,
        ],
    },
    LogoRow {
        speed: 29.0,
        reverse: false,
        brands: &[
            BrandSlug::Jira,
            BrandSlug::Loom,
            BrandSlug::GoogleDocs,
            BrandSlug::Square,
            BrandSlug::Bitbucket,
            BrandSlug::Mattermost,
            BrandSlug::Box,
            BrandSlug::Gusto,
            BrandSlug::Revolut,
        ],
    },
];
