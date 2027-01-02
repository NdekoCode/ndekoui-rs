#[derive(PartialEq, Clone)]
pub struct NavLink {
    pub id: &'static str,
    pub label: &'static str,
    pub href: &'static str,
}

pub const NAV_LINKS: &[NavLink] = &[
    NavLink {
        id: "features",
        label: "Features",
        href: "#",
    },
    NavLink {
        id: "pricing",
        label: "Pricing",
        href: "#",
    },
    NavLink {
        id: "changelog",
        label: "Changelog",
        href: "#",
    },
    NavLink {
        id: "docs",
        label: "Docs",
        href: "#",
    },
];

pub const DEFAULT_LINK_ID: &str = "features";
