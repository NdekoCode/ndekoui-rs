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

pub struct ManagerOption {
    pub value: Manager,
    pub label: &'static str,
}

#[derive(PartialEq)]
pub struct NavItem {
    pub id: &'static str,
    pub title: &'static str,
    pub href: &'static str,
}

#[derive(PartialEq)]
pub struct NavSection {
    pub id: &'static str,
    pub title: &'static str,
    pub items: &'static [NavItem],
}

pub struct ManualStep {
    pub id: &'static str,
    pub title: &'static str,
    pub code: Option<&'static str>,
}

pub struct Heading {
    pub id: &'static str,
    pub title: &'static str,
}

pub struct Docs {
    pub product: &'static str,
    pub version: &'static str,
    pub home_href: &'static str,
    pub section_href: &'static str,
    pub current_id: &'static str,
}

pub struct Page {
    pub title: &'static str,
    pub section: &'static str,
    pub lead: &'static str,
    pub href: &'static str,
}

pub const DOCS: Docs = Docs {
    product: "Brindle",
    version: "v3",
    home_href: "#",
    section_href: "#getting-started",
    current_id: "installation",
};

pub const PAGE: Page = Page {
    title: "Installation",
    section: "Getting started",
    lead: "Add Brindle to a React app in a few minutes. Let the command line write the setup for you, or follow the four steps by hand.",
    href: "#installation",
};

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

pub const INIT_ARGS: &str = "brindle init";

pub const PACKAGE: &str = "@brindle/react";

pub const MANUAL_STEPS: &[ManualStep] = &[
    ManualStep {
        id: "package",
        title: "Add the package to your project.",
        code: None,
    },
    ManualStep {
        id: "key",
        title: "Put the client key of your project in your environment.",
        code: Some("NEXT_PUBLIC_BRINDLE_KEY=brindle_pk_live_9f2c"),
    },
    ManualStep {
        id: "provider",
        title: "Wrap your app in the provider, once, near its root.",
        code: Some(
            "<FlagProvider clientKey={process.env.NEXT_PUBLIC_BRINDLE_KEY}>\n  <App />\n</FlagProvider>",
        ),
    },
    ManualStep {
        id: "read",
        title: "Read a flag where you need it.",
        code: Some("const showNewCheckout = useFlag('new-checkout');"),
    },
];

pub const CHECK_CODE: &str = "const showNewCheckout = useFlag('new-checkout');";

pub const KEY_CODE: &str = "NEXT_PUBLIC_BRINDLE_KEY=brindle_pk_live_9f2c";

pub const KEYS_TEXT: &str = "Copy the client key from Settings, then Keys, and put it in your environment. The provider reads it once, when the app starts.";

pub const KEYS_WARNING: &str = "Only the client key belongs in the browser. The server key starts with brindle_sk_ and stays on your server.";

pub const CHECK_TEXT: &str = "Read a flag in any component, open your app and turn the flag on in the dashboard: the page follows without a reload.";

pub const HEADINGS: &[Heading] = &[
    Heading {
        id: "requirements",
        title: "Requirements",
    },
    Heading {
        id: "install",
        title: "Install",
    },
    Heading {
        id: "keys",
        title: "Add your keys",
    },
    Heading {
        id: "check",
        title: "Check that it works",
    },
    Heading {
        id: "next",
        title: "Next steps",
    },
];

pub const REQUIREMENTS: &[&str] = &[
    "React 18 or later",
    "Node 20 or later to run the command line",
    "A Brindle project and its client key, under Settings, then Keys",
];

pub const NEXT_STEPS: &[NavItem] = &[
    NavItem {
        id: "quick-start",
        title: "Quick start",
        href: "#quick-start",
    },
    NavItem {
        id: "targeting",
        title: "Targeting rules",
        href: "#targeting-rules",
    },
    NavItem {
        id: "ssr",
        title: "Server rendering",
        href: "#server-rendering",
    },
];

pub const PREVIOUS: NavItem = NavItem {
    id: "introduction",
    title: "Introduction",
    href: "#introduction",
};

pub const NEXT: NavItem = NavItem {
    id: "quick-start",
    title: "Quick start",
    href: "#quick-start",
};

pub const NAV: &[NavSection] = &[
    NavSection {
        id: "start",
        title: "Getting started",
        items: &[
            NavItem {
                id: "introduction",
                title: "Introduction",
                href: "#introduction",
            },
            NavItem {
                id: "installation",
                title: "Installation",
                href: "#installation",
            },
            NavItem {
                id: "quick-start",
                title: "Quick start",
                href: "#quick-start",
            },
            NavItem {
                id: "project-structure",
                title: "Project structure",
                href: "#project-structure",
            },
        ],
    },
    NavSection {
        id: "flags",
        title: "Flags",
        items: &[
            NavItem {
                id: "create-flag",
                title: "Create a flag",
                href: "#create-a-flag",
            },
            NavItem {
                id: "targeting-rules",
                title: "Targeting rules",
                href: "#targeting-rules",
            },
            NavItem {
                id: "percentage-rollouts",
                title: "Percentage rollouts",
                href: "#percentage-rollouts",
            },
            NavItem {
                id: "kill-switches",
                title: "Kill switches",
                href: "#kill-switches",
            },
            NavItem {
                id: "flag-lifecycle",
                title: "Flag lifecycle",
                href: "#flag-lifecycle",
            },
            NavItem {
                id: "stale-flags",
                title: "Clean up stale flags",
                href: "#stale-flags",
            },
        ],
    },
    NavSection {
        id: "sdks",
        title: "SDKs",
        items: &[
            NavItem {
                id: "react",
                title: "React",
                href: "#sdk-react",
            },
            NavItem {
                id: "next",
                title: "Next.js",
                href: "#sdk-next",
            },
            NavItem {
                id: "node",
                title: "Node",
                href: "#sdk-node",
            },
            NavItem {
                id: "edge",
                title: "Edge runtimes",
                href: "#sdk-edge",
            },
        ],
    },
    NavSection {
        id: "api",
        title: "API reference",
        items: &[
            NavItem {
                id: "flag-provider",
                title: "FlagProvider",
                href: "#flag-provider",
            },
            NavItem {
                id: "use-flag",
                title: "useFlag",
                href: "#use-flag",
            },
            NavItem {
                id: "evaluation-context",
                title: "Evaluation context",
                href: "#evaluation-context",
            },
            NavItem {
                id: "events",
                title: "Events",
                href: "#events",
            },
            NavItem {
                id: "errors",
                title: "Errors",
                href: "#errors",
            },
        ],
    },
    NavSection {
        id: "guides",
        title: "Guides",
        items: &[
            NavItem {
                id: "testing-flags",
                title: "Testing with flags",
                href: "#testing-with-flags",
            },
            NavItem {
                id: "server-rendering",
                title: "Server rendering",
                href: "#server-rendering",
            },
            NavItem {
                id: "migrating",
                title: "Moving flags out of config files",
                href: "#moving-flags",
            },
        ],
    },
];
