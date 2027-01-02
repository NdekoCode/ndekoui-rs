use ndekoui_gpui::icons::{GithubIcon, Icon, LinkedinBrandIcon, TwitterXIcon};

#[derive(Clone)]
pub struct FooterLink {
    pub label: &'static str,
    pub href: &'static str,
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
            },
            FooterLink {
                label: "Timelines",
                href: "#",
            },
            FooterLink {
                label: "Automations",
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
        title: "Resources",
        links: &[
            FooterLink {
                label: "Documentation",
                href: "#",
            },
            FooterLink {
                label: "Templates",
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
                label: "Cookies",
                href: "#",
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
