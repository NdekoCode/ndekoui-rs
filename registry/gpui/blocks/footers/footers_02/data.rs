use ndekoui_gpui::icons::{GithubIcon, Icon, LinkedinBrandIcon, YoutubeBrandIcon};

#[derive(Clone)]
pub struct FooterLink {
    pub label: &'static str,
    pub href: &'static str,
}

pub struct SocialLink {
    pub label: &'static str,
    pub href: &'static str,
    pub icon: Icon,
}

#[derive(Clone)]
pub struct Brand {
    pub name: &'static str,
    pub copyright: &'static str,
}

pub const BRAND: Brand = Brand {
    name: "Tallyfold",
    copyright: "© 2026 Tallyfold",
};

pub const LINKS: &[FooterLink] = &[
    FooterLink {
        label: "Pricing",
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
    FooterLink {
        label: "Privacy",
        href: "#",
    },
    FooterLink {
        label: "Terms",
        href: "#",
    },
    FooterLink {
        label: "Contact",
        href: "#",
    },
];

pub const SOCIAL_LINKS: &[SocialLink] = &[
    SocialLink {
        label: "Tallyfold on GitHub",
        href: "#",
        icon: GithubIcon,
    },
    SocialLink {
        label: "Tallyfold on LinkedIn",
        href: "#",
        icon: LinkedinBrandIcon,
    },
    SocialLink {
        label: "Tallyfold on YouTube",
        href: "#",
        icon: YoutubeBrandIcon,
    },
];
