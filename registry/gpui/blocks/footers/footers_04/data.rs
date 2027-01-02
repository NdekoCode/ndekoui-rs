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
pub struct Language {
    pub value: &'static str,
    pub label: &'static str,
}

#[derive(Clone)]
pub struct Brand {
    pub name: &'static str,
    pub tagline: &'static str,
    pub contact_label: &'static str,
    pub email: &'static str,
    pub copyright: &'static str,
}

pub const BRAND: Brand = Brand {
    name: "Quillmint",
    tagline: "Contracts, signatures and renewals in one place for small legal teams",
    contact_label: "Support",
    email: "help@quillmint.app",
    copyright: "© 2026 Quillmint",
};

pub const CATEGORIES: &[FooterCategory] = &[
    FooterCategory {
        title: "Product",
        links: &[
            FooterLink {
                label: "Drafting",
                href: "#",
            },
            FooterLink {
                label: "Signatures",
                href: "#",
            },
            FooterLink {
                label: "Renewals",
                href: "#",
            },
            FooterLink {
                label: "Templates",
                href: "#",
            },
            FooterLink {
                label: "Pricing",
                href: "#",
            },
        ],
    },
    FooterCategory {
        title: "Solutions",
        links: &[
            FooterLink {
                label: "Agencies",
                href: "#",
            },
            FooterLink {
                label: "Clinics",
                href: "#",
            },
            FooterLink {
                label: "Property managers",
                href: "#",
            },
            FooterLink {
                label: "Nonprofits",
                href: "#",
            },
        ],
    },
    FooterCategory {
        title: "Resources",
        links: &[
            FooterLink {
                label: "Guides",
                href: "#",
            },
            FooterLink {
                label: "Clause library",
                href: "#",
            },
            FooterLink {
                label: "Webinars",
                href: "#",
            },
            FooterLink {
                label: "Changelog",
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
                label: "Contact",
                href: "#",
            },
        ],
    },
    FooterCategory {
        title: "Legal",
        links: &[
            FooterLink {
                label: "Privacy",
                href: "#",
            },
            FooterLink {
                label: "Terms",
                href: "#",
            },
            FooterLink {
                label: "Data processing",
                href: "#",
            },
        ],
    },
];

pub const LANGUAGES: &[Language] = &[
    Language {
        value: "en",
        label: "English",
    },
    Language {
        value: "fr",
        label: "Français",
    },
    Language {
        value: "de",
        label: "Deutsch",
    },
    Language {
        value: "es",
        label: "Español",
    },
    Language {
        value: "pt",
        label: "Português",
    },
];
