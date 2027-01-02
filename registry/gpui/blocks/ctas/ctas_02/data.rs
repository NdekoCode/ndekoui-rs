#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PackageManagerId {
    Npm,
    Pnpm,
    Yarn,
    Bun,
}

#[derive(Clone)]
pub struct InstallCommand {
    pub id: PackageManagerId,
    pub label: &'static str,
    pub command: &'static str,
}

pub const INSTALL_COMMANDS: &[InstallCommand] = &[
    InstallCommand {
        id: PackageManagerId::Npm,
        label: "npm",
        command: "npm install @fernpost/sdk",
    },
    InstallCommand {
        id: PackageManagerId::Pnpm,
        label: "pnpm",
        command: "pnpm add @fernpost/sdk",
    },
    InstallCommand {
        id: PackageManagerId::Yarn,
        label: "yarn",
        command: "yarn add @fernpost/sdk",
    },
    InstallCommand {
        id: PackageManagerId::Bun,
        label: "bun",
        command: "bun add @fernpost/sdk",
    },
];

pub const DEFAULT_MANAGER: PackageManagerId = PackageManagerId::Npm;

#[derive(Clone)]
pub struct CardLink {
    pub label: &'static str,
    pub href: &'static str,
}

pub struct Card {
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub links: &'static [CardLink],
}

pub const CARD: Card = Card {
    eyebrow: "Fernpost SDK",
    title: "Send your first issue from code",
    description: "Install the SDK, keep your API key on the server and publish drafts from any script, CMS or scheduled job.",
    links: &[
        CardLink {
            label: "Read the quickstart",
            href: "#",
        },
        CardLink {
            label: "Browse the API reference",
            href: "#",
        },
    ],
};
