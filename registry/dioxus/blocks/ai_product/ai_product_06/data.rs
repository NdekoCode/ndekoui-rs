use crate::components::lib::brand_logos::BrandSlug;

/// The words above the shelf.
pub struct Section {
    pub label: &'static str,
    pub title: &'static str,
    pub lead: &'static str,
}

pub const SECTION: Section = Section {
    label: "Connected apps",
    title: "The apps your agent can use",
    lead: "Point at an app to see what the agent does with it, then connect it.",
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AppId {
    Notion,
    Linear,
    Github,
    Calendar,
    Gmail,
}

impl AppId {
    /// The id as the page writes it, in `data-app-tile`.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Notion => "notion",
            Self::Linear => "linear",
            Self::Github => "github",
            Self::Calendar => "calendar",
            Self::Gmail => "gmail",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct App {
    pub id: AppId,
    pub name: &'static str,
    pub brand: BrandSlug,
    pub line: &'static str,
}

pub const APPS: [App; 5] = [
    App {
        id: AppId::Notion,
        name: "Notion",
        brand: BrandSlug::Notion,
        line: "Reads your pages and writes the weekly summary",
    },
    App {
        id: AppId::Linear,
        name: "Linear",
        brand: BrandSlug::Linear,
        line: "Opens issues and moves them when the work is done",
    },
    App {
        id: AppId::Github,
        name: "GitHub",
        brand: BrandSlug::GitHub,
        line: "Reviews pull requests and drafts release notes",
    },
    App {
        id: AppId::Calendar,
        name: "Google Calendar",
        brand: BrandSlug::GoogleCalendar,
        line: "Finds a slot that suits everyone you invite",
    },
    App {
        id: AppId::Gmail,
        name: "Gmail",
        brand: BrandSlug::Gmail,
        line: "Drafts replies and waits for your go before sending",
    },
];

pub const RESTING_ID: AppId = AppId::Linear;

pub const DEMO_CONNECT: AppId = AppId::Github;

pub fn app_of(id: AppId) -> App {
    let found = APPS.iter().find(|candidate| candidate.id == id);
    let Some(app) = found else {
        return APPS[0];
    };
    *app
}
