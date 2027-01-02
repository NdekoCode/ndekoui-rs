#[derive(Clone)]
pub struct FooterLink {
    pub label: &'static str,
    pub href: &'static str,
}

pub struct FooterCategory {
    pub title: &'static str,
    pub links: &'static [FooterLink],
}

#[derive(Clone)]
pub struct Brand {
    pub name: &'static str,
    pub wordmark: &'static str,
    pub tagline: &'static str,
    pub email: &'static str,
    pub copyright: &'static str,
}

pub const BRAND: Brand = Brand {
    name: "Fernwick",
    wordmark: "fernwick",
    tagline: "One shared inbox for every customer conversation your team answers",
    email: "hello@fernwick.app",
    copyright: "© 2026 Fernwick Labs",
};

pub const CATEGORIES: &[FooterCategory] = &[
    FooterCategory {
        title: "Product",
        links: &[
            FooterLink {
                label: "Shared inbox",
                href: "#",
            },
            FooterLink {
                label: "Saved replies",
                href: "#",
            },
            FooterLink {
                label: "Routing rules",
                href: "#",
            },
            FooterLink {
                label: "Reports",
                href: "#",
            },
            FooterLink {
                label: "Pricing",
                href: "#",
            },
        ],
    },
    FooterCategory {
        title: "Help",
        links: &[
            FooterLink {
                label: "Documentation",
                href: "#",
            },
            FooterLink {
                label: "Guides",
                href: "#",
            },
            FooterLink {
                label: "Changelog",
                href: "#",
            },
            FooterLink {
                label: "Status",
                href: "#",
            },
        ],
    },
    FooterCategory {
        title: "Company",
        links: &[
            FooterLink {
                label: "About",
                href: "#",
            },
            FooterLink {
                label: "Careers",
                href: "#",
            },
            FooterLink {
                label: "Press kit",
                href: "#",
            },
            FooterLink {
                label: "Contact",
                href: "#",
            },
        ],
    },
];

pub const LEGAL_LINKS: &[FooterLink] = &[
    FooterLink {
        label: "Privacy",
        href: "#",
    },
    FooterLink {
        label: "Terms",
        href: "#",
    },
    FooterLink {
        label: "Security",
        href: "#",
    },
];
