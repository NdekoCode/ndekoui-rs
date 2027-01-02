#[derive(Clone)]
pub struct FooterLink {
    pub label: &'static str,
    pub href: &'static str,
}

#[derive(Clone)]
pub struct Brand {
    pub name: &'static str,
    pub headline: &'static str,
    pub description: &'static str,
    pub copyright: &'static str,
}

pub const BRAND: Brand = Brand {
    name: "Tidepost",
    headline: "Plan the next release in Tidepost",
    description: "Roadmaps, release notes and the status page your customers read, kept in one workspace",
    copyright: "© 2026 Tidepost",
};

#[derive(Clone)]
pub struct Action {
    pub label: &'static str,
    pub href: &'static str,
}

pub struct Actions {
    pub primary: Action,
    pub secondary: Action,
}

pub const ACTIONS: Actions = Actions {
    primary: Action {
        label: "Start a workspace",
        href: "#",
    },
    secondary: Action {
        label: "Book a walkthrough",
        href: "#",
    },
};

#[derive(Clone)]
pub struct Status {
    pub label: &'static str,
    pub href: &'static str,
}

pub const STATUS: Status = Status {
    label: "All services running",
    href: "#",
};

pub const LINKS: &[FooterLink] = &[
    FooterLink {
        label: "Product",
        href: "#",
    },
    FooterLink {
        label: "Pricing",
        href: "#",
    },
    FooterLink {
        label: "Changelog",
        href: "#",
    },
    FooterLink {
        label: "Docs",
        href: "#",
    },
    FooterLink {
        label: "Privacy",
        href: "#",
    },
    FooterLink {
        label: "Terms",
        href: "#",
    },
];
