use crate::components::lib::brand_logos::BrandSlug;

pub struct Tool {
    pub id: &'static str,
    pub name: &'static str,
    pub brand: BrandSlug,
}

pub struct Announcement {
    pub label: &'static str,
    pub text: &'static str,
    pub href: &'static str,
}

pub struct Hero {
    pub announcement: Announcement,
    pub title_start: &'static str,
    /// The last word of the title turns over; the run beside it writes the
    /// first one.
    pub title_words: &'static [&'static str],
    pub title_spoken: &'static str,
    pub description: &'static str,
    pub primary_action: &'static str,
    pub secondary_action: &'static str,
    pub command: &'static str,
}

pub struct Agent {
    pub id: &'static str,
    pub name: &'static str,
}

pub const HERO: Hero = Hero {
    announcement: Announcement {
        label: "4.2",
        text: "Every run now replays step by step",
        href: "#",
    },
    title_start: "Let an agent write your",
    title_words: &[
        "release notes",
        "changelogs",
        "migration guides",
        "test plans",
    ],
    title_spoken: "release notes, changelogs, migration guides and test plans",
    description: "Quillrun reads your repository and your tracker, plans the work and opens a pull request for you to review. Nothing merges without you.",
    primary_action: "Start building",
    secondary_action: "Read the docs",
    command: "npx quillrun init",
};

pub const AGENT: Agent = Agent {
    id: "writer",
    name: "Writer",
};

pub const TOOLS: &[Tool] = &[
    Tool {
        id: "github",
        name: "GitHub",
        brand: BrandSlug::GitHub,
    },
    Tool {
        id: "linear",
        name: "Linear",
        brand: BrandSlug::Linear,
    },
];

pub const RUN_TITLE: &str = "Release notes for 4.2";
