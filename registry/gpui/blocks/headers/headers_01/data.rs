use ndekoui_gpui::icons::{
    BookOpenIcon, CalendarIcon, ChartLineIcon, HistoryIcon, Icon, LayersIcon, LayoutGridIcon,
    ZapIcon,
};

pub struct MenuLink {
    pub title: &'static str,
    pub description: &'static str,
    pub href: &'static str,
    pub icon: Icon,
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
    },
    MenuLink {
        title: "Timelines",
        description: "Dates and dependencies on one line",
        href: "#",
        icon: CalendarIcon,
    },
    MenuLink {
        title: "Automations",
        description: "Rules that move cards for you",
        href: "#",
        icon: ZapIcon,
    },
    MenuLink {
        title: "Reports",
        description: "Where the week went, team by team",
        href: "#",
        icon: ChartLineIcon,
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
    },
    MenuLink {
        title: "Changelog",
        description: "What shipped this month",
        href: "#",
        icon: HistoryIcon,
    },
    MenuLink {
        title: "Templates",
        description: "Boards other teams start from",
        href: "#",
        icon: LayersIcon,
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
