use ndekoui_leptos::icons::{BlocksIcon, BookOpenIcon, Icon, RocketIcon};

use super::pages::PageId;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Manager {
    Pnpm,
    Npm,
    Yarn,
    Bun,
}

impl Manager {
    pub fn id(self) -> &'static str {
        match self {
            Self::Pnpm => "pnpm",
            Self::Npm => "npm",
            Self::Yarn => "yarn",
            Self::Bun => "bun",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InstallTab {
    Cli,
    Manual,
}

impl InstallTab {
    pub fn id(self) -> &'static str {
        match self {
            Self::Cli => "cli",
            Self::Manual => "manual",
        }
    }
}

pub struct Product {
    pub name: &'static str,
    pub version: &'static str,
    pub title: &'static str,
    pub lead: &'static str,
}

pub const PRODUCT: Product = Product {
    name: "Wickerline",
    version: "v2",
    title: "Wickerline documentation",
    lead: "Record what your agents do, and hold the risky steps for a person.",
};

pub const SAMPLE_NOTE: &str =
    "Wickerline is an example product. Its pages, keys and addresses are samples.";

pub struct Category {
    pub title: &'static str,
    pub text: &'static str,
    pub icon: Icon,
    pub page_id: PageId,
}

pub const CATEGORIES: &[Category] = &[
    Category {
        title: "Get started",
        text: "Install the SDK, add your project key and record a first run.",
        icon: RocketIcon,
        page_id: PageId::Installation,
    },
    Category {
        title: "Build",
        text: "Hold a step for a person and answer from your own app.",
        icon: BlocksIcon,
        page_id: PageId::Approvals,
    },
    Category {
        title: "Reference",
        text: "Every event a run sends, with its fields and its retries.",
        icon: BookOpenIcon,
        page_id: PageId::Events,
    },
];

pub const SUGGESTIONS: &[&str] = &["install", "approval", "retries"];

pub struct ManagerOption {
    pub value: Manager,
    pub label: &'static str,
}

pub const MANAGERS: &[ManagerOption] = &[
    ManagerOption {
        value: Manager::Pnpm,
        label: "pnpm",
    },
    ManagerOption {
        value: Manager::Npm,
        label: "npm",
    },
    ManagerOption {
        value: Manager::Yarn,
        label: "yarn",
    },
    ManagerOption {
        value: Manager::Bun,
        label: "bun",
    },
];

/// The words that run a package without installing it, for each package manager.
pub fn runner_of(manager: Manager) -> &'static str {
    match manager {
        Manager::Pnpm => "pnpm dlx",
        Manager::Npm => "npx",
        Manager::Yarn => "yarn dlx",
        Manager::Bun => "bunx",
    }
}

/// The words that add a package to the project, for each package manager.
pub fn adder_of(manager: Manager) -> &'static str {
    match manager {
        Manager::Pnpm => "pnpm add",
        Manager::Npm => "npm install",
        Manager::Yarn => "yarn add",
        Manager::Bun => "bun add",
    }
}

pub const INIT_ARGS: &str = "wickerline init";

pub const PACKAGE: &str = "@wickerline/sdk";

pub struct ManualStep {
    pub id: &'static str,
    pub title: &'static str,
    pub code: Option<&'static str>,
}

pub const MANUAL_STEPS: &[ManualStep] = &[
    ManualStep {
        id: "package",
        title: "Add the package to your project.",
        code: None,
    },
    ManualStep {
        id: "key",
        title: "Put the project key in your environment.",
        code: Some("WICKERLINE_KEY=wl_pk_live_4d1a"),
    },
    ManualStep {
        id: "record",
        title: "Start your agent through the recorder.",
        code: Some("const run = await record('weekly-digest', agent);"),
    },
    ManualStep {
        id: "open",
        title: "Open the run from your dashboard.",
        code: None,
    },
];

pub const INSTALL_SEARCH_TEXT: &str =
    "Run the command with pnpm, npm, yarn or bun, or add the package by hand.";

pub const CLI_NOTE: &str = "The command adds the package, asks for your project key and wraps your agent. It asks before it changes a file.";
