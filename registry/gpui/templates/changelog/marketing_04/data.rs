use ndekoui_gpui::icons::{
    BookOpenIcon, CalendarIcon, ChartLineIcon, GithubIcon, HistoryIcon, Icon, LayersIcon,
    LayoutGridIcon, LinkedinBrandIcon, TwitterXIcon, ZapIcon,
};

pub struct MenuLink {
    pub title: &'static str,
    pub description: &'static str,
    pub href: &'static str,
    pub icon: Icon,
    pub is_current: bool,
}

#[derive(Clone)]
pub struct PlainLink {
    pub title: &'static str,
    pub href: &'static str,
}

pub struct LinkGroup {
    pub label: &'static str,
    pub links: &'static [PlainLink],
}

pub const PRODUCT_LINKS: &[MenuLink] = &[
    MenuLink {
        title: "Boards",
        description: "Lanes for every stage of the work",
        href: "#",
        icon: LayoutGridIcon,
        is_current: false,
    },
    MenuLink {
        title: "Timelines",
        description: "Dates and dependencies on one line",
        href: "#",
        icon: CalendarIcon,
        is_current: false,
    },
    MenuLink {
        title: "Automations",
        description: "Rules that move cards for you",
        href: "#",
        icon: ZapIcon,
        is_current: false,
    },
    MenuLink {
        title: "Reports",
        description: "Where the week went, team by team",
        href: "#",
        icon: ChartLineIcon,
        is_current: false,
    },
];

pub const SOLUTION_GROUPS: &[LinkGroup] = &[
    LinkGroup {
        label: "By team",
        links: &[
            PlainLink {
                title: "Design",
                href: "#",
            },
            PlainLink {
                title: "Engineering",
                href: "#",
            },
            PlainLink {
                title: "Marketing",
                href: "#",
            },
            PlainLink {
                title: "Operations",
                href: "#",
            },
        ],
    },
    LinkGroup {
        label: "By size",
        links: &[
            PlainLink {
                title: "Small teams",
                href: "#",
            },
            PlainLink {
                title: "Growing companies",
                href: "#",
            },
            PlainLink {
                title: "Agencies",
                href: "#",
            },
        ],
    },
];

pub const RESOURCE_LINKS: &[MenuLink] = &[
    MenuLink {
        title: "Documentation",
        description: "Set up a workspace step by step",
        href: "#",
        icon: BookOpenIcon,
        is_current: false,
    },
    MenuLink {
        title: "Changelog",
        description: "What shipped this month",
        href: "#",
        icon: HistoryIcon,
        is_current: true,
    },
    MenuLink {
        title: "Templates",
        description: "Boards other teams start from",
        href: "#",
        icon: LayersIcon,
        is_current: false,
    },
];

#[derive(Clone)]
pub struct FeaturedGuide {
    pub label: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub href: &'static str,
}

pub const FEATURED_GUIDE: FeaturedGuide = FeaturedGuide {
    label: "Guide",
    title: "Run Monday planning on one board",
    description: "A walkthrough of the board, the rules and the report a small studio uses each week",
    href: "#",
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeTag {
    New,
    Improved,
    Fixed,
}

#[derive(Clone)]
pub struct TagStyle {
    pub label: &'static str,
    pub color: &'static str,
}

pub fn tag_style_of(tag: ChangeTag) -> TagStyle {
    match tag {
        ChangeTag::New => TagStyle {
            label: "New",
            color: "var(--primary)",
        },
        ChangeTag::Improved => TagStyle {
            label: "Improved",
            color: "var(--info)",
        },
        ChangeTag::Fixed => TagStyle {
            label: "Fixed",
            color: "var(--success)",
        },
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Release {
    pub version: &'static str,
    pub date: &'static str,
    pub title: &'static str,
    pub tags: &'static [ChangeTag],
    pub summary: &'static str,
    pub changes: &'static [&'static str],
}

#[derive(Clone)]
pub struct ChangelogIntro {
    pub title: &'static str,
    pub description: &'static str,
}

pub const CHANGELOG: ChangelogIntro = ChangelogIntro {
    title: "Changelog",
    description: "What changed in Loomboard, newest first",
};

pub const PAGE_SIZE: usize = 3;

pub const RELEASES: [Release; 8] = [
    Release {
        version: "4.12",
        date: "2026-10-28",
        title: "Dependencies on the timeline",
        tags: &[ChangeTag::New, ChangeTag::Improved],
        summary: "Link two cards and the second one moves when the first one slips. The timeline draws the link and warns you before a date collides.",
        changes: &[
            "Drag from the edge of a bar to another bar to link them",
            "Moving a card shifts every card that depends on it",
            "The board shows a small mark on cards that wait for another",
        ],
    },
    Release {
        version: "4.11",
        date: "2026-10-14",
        title: "Quieter notifications",
        tags: &[ChangeTag::Improved],
        summary: "Notifications about the same card are grouped, and nothing arrives outside the working hours you set in your profile.",
        changes: &[
            "One notification per card instead of one per change",
            "Working hours per person, with a catch-up summary in the morning",
        ],
    },
    Release {
        version: "4.10.2",
        date: "2026-10-03",
        title: "Fixes for shared boards",
        tags: &[ChangeTag::Fixed],
        summary: "Guests invited to a single board could see the names of other boards in the search. They now only see the board they were invited to.",
        changes: &[
            "Search results respect board access for guests",
            "Archived lanes no longer reappear after a page refresh",
        ],
    },
    Release {
        version: "4.10",
        date: "2026-09-22",
        title: "Rules that post to a channel",
        tags: &[ChangeTag::New],
        summary: "An automation can now post a message in a team channel when a card reaches a lane, with the card title and its owner.",
        changes: &[
            "New action: post in a channel",
            "Pick which card fields appear in the message",
        ],
    },
    Release {
        version: "4.9",
        date: "2026-09-08",
        title: "Weekly report by person",
        tags: &[ChangeTag::New, ChangeTag::Improved],
        summary: "The weekly report splits the hours by person as well as by board, and exports to CSV with the same columns.",
        changes: &[
            "A person filter on every report",
            "CSV export keeps the grouping you see on screen",
        ],
    },
    Release {
        version: "4.8.1",
        date: "2026-08-25",
        title: "Keyboard fixes",
        tags: &[ChangeTag::Fixed],
        summary: "Moving a card with the keyboard skipped empty lanes. Arrow keys now stop on every lane, empty or not.",
        changes: &[
            "Arrow keys stop on empty lanes",
            "Escape closes the card panel",
        ],
    },
    Release {
        version: "4.8",
        date: "2026-08-11",
        title: "Templates for recurring work",
        tags: &[ChangeTag::New],
        summary: "Save a board as a template and start the next sprint, launch or onboarding from it with the lanes and rules already in place.",
        changes: &[
            "Save any board as a template",
            "Templates keep lanes, labels and automations",
        ],
    },
    Release {
        version: "4.7",
        date: "2026-07-28",
        title: "Faster boards with many cards",
        tags: &[ChangeTag::Improved],
        summary: "Boards with several hundred cards open and scroll without the delay some teams reported on large launches.",
        changes: &[
            "Lanes load the cards you can see first",
            "Dragging stays smooth on long lanes",
        ],
    },
];

#[derive(Clone)]
pub struct FooterLink {
    pub label: &'static str,
    pub href: &'static str,
    pub is_current: bool,
}

pub struct FooterCategory {
    pub title: &'static str,
    pub links: &'static [FooterLink],
}

pub struct SocialLink {
    pub label: &'static str,
    pub href: &'static str,
    pub icon: Icon,
}

#[derive(Clone)]
pub struct Brand {
    pub name: &'static str,
    pub tagline: &'static str,
    pub copyright: &'static str,
}

#[derive(Clone)]
pub struct Newsletter {
    pub label: &'static str,
    pub description: &'static str,
}

pub const BRAND: Brand = Brand {
    name: "Loomboard",
    tagline: "Boards, timelines and reports for teams that plan every week",
    copyright: "© 2026 Loomboard Ltd",
};

pub const NEWSLETTER: Newsletter = Newsletter {
    label: "Product updates",
    description: "One email a month with what shipped, each with an unsubscribe link",
};

pub const CATEGORIES: &[FooterCategory] = &[
    FooterCategory {
        title: "Product",
        links: &[
            FooterLink {
                label: "Boards",
                href: "#",
                is_current: false,
            },
            FooterLink {
                label: "Timelines",
                href: "#",
                is_current: false,
            },
            FooterLink {
                label: "Automations",
                href: "#",
                is_current: false,
            },
            FooterLink {
                label: "Reports",
                href: "#",
                is_current: false,
            },
            FooterLink {
                label: "Pricing",
                href: "#",
                is_current: false,
            },
        ],
    },
    FooterCategory {
        title: "Resources",
        links: &[
            FooterLink {
                label: "Documentation",
                href: "#",
                is_current: false,
            },
            FooterLink {
                label: "Templates",
                href: "#",
                is_current: false,
            },
            FooterLink {
                label: "Changelog",
                href: "#",
                is_current: true,
            },
            FooterLink {
                label: "Status",
                href: "#",
                is_current: false,
            },
        ],
    },
    FooterCategory {
        title: "Company",
        links: &[
            FooterLink {
                label: "About",
                href: "#",
                is_current: false,
            },
            FooterLink {
                label: "Careers",
                href: "#",
                is_current: false,
            },
            FooterLink {
                label: "Contact",
                href: "#",
                is_current: false,
            },
        ],
    },
    FooterCategory {
        title: "Legal",
        links: &[
            FooterLink {
                label: "Privacy",
                href: "#",
                is_current: false,
            },
            FooterLink {
                label: "Terms",
                href: "#",
                is_current: false,
            },
            FooterLink {
                label: "Cookies",
                href: "#",
                is_current: false,
            },
        ],
    },
];

pub const SOCIAL_LINKS: &[SocialLink] = &[
    SocialLink {
        label: "Loomboard on GitHub",
        href: "#",
        icon: GithubIcon,
    },
    SocialLink {
        label: "Loomboard on X",
        href: "#",
        icon: TwitterXIcon,
    },
    SocialLink {
        label: "Loomboard on LinkedIn",
        href: "#",
        icon: LinkedinBrandIcon,
    },
];
