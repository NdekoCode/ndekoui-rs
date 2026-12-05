use crate::components::lib::brand_logos::BrandSlug;

pub struct GridCell {
    #[allow(dead_code, reason = "React reads it, this flavour does not")]
    pub name: &'static str,
    pub brand: BrandSlug,
    pub column: i32,
    pub row: i32,
}

pub struct Hero {
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub primary_action: &'static str,
    pub secondary_action: &'static str,
}

pub const HERO: Hero = Hero {
    eyebrow: "Integrations",
    title: "Bring every app your team uses into one workspace",
    description: "Connect calendars, trackers, files and payments once. Each app keeps its own rules, and a single feed shows what changed across all of them.",
    primary_action: "Connect your first app",
    secondary_action: "Browse the integrations",
};

#[allow(
    dead_code,
    reason = "React reads it, this item writes its value out instead"
)]
pub const COLUMNS: i32 = 21;

pub const CELLS: &[GridCell] = &[
    GridCell {
        name: "Google Calendar",
        brand: BrandSlug::GoogleCalendar,
        column: 2,
        row: 1,
    },
    GridCell {
        name: "Gmail",
        brand: BrandSlug::Gmail,
        column: 4,
        row: 2,
    },
    GridCell {
        name: "Notion",
        brand: BrandSlug::Notion,
        column: 3,
        row: 4,
    },
    GridCell {
        name: "Google Drive",
        brand: BrandSlug::GoogleDrive,
        column: 5,
        row: 5,
    },
    GridCell {
        name: "Zoom",
        brand: BrandSlug::Zoom,
        column: 2,
        row: 6,
    },
    GridCell {
        name: "GitHub",
        brand: BrandSlug::GitHub,
        column: 18,
        row: 1,
    },
    GridCell {
        name: "Linear",
        brand: BrandSlug::Linear,
        column: 16,
        row: 2,
    },
    GridCell {
        name: "Figma",
        brand: BrandSlug::Figma,
        column: 17,
        row: 4,
    },
    GridCell {
        name: "Stripe",
        brand: BrandSlug::Stripe,
        column: 15,
        row: 5,
    },
    GridCell {
        name: "Jira",
        brand: BrandSlug::Jira,
        column: 18,
        row: 6,
    },
    GridCell {
        name: "Sentry",
        brand: BrandSlug::Sentry,
        column: 8,
        row: 0,
    },
    GridCell {
        name: "HubSpot",
        brand: BrandSlug::HubSpot,
        column: 12,
        row: 0,
    },
    GridCell {
        name: "Shopify",
        brand: BrandSlug::Shopify,
        column: 9,
        row: 7,
    },
    GridCell {
        name: "Zapier",
        brand: BrandSlug::Zapier,
        column: 11,
        row: 7,
    },
];

pub const ORDER: &[usize] = &[0, 5, 10, 13, 3, 8, 11, 12, 2, 7, 1, 6, 4, 9];

pub const LIT_COUNT: i32 = 4;
