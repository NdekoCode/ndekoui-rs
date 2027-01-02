use super::content::{Block, ByFlavour, DocsPage, Inline};

#[derive(PartialEq)]
pub struct Highlight {
    pub slug: &'static str,
    pub example: &'static str,
    pub name: &'static str,
    pub motion: &'static str,
}

pub static HIGHLIGHTS: [Highlight; 6] = [
    Highlight {
        slug: "text-morph",
        example: "text-morph-button",
        name: "Text Morph",
        motion: "Shared letters slide to the next word",
    },
    Highlight {
        slug: "animated-background",
        example: "animated-tabs-hover",
        name: "Animated Background",
        motion: "The surface follows the pointer",
    },
    Highlight {
        slug: "sliding-number",
        example: "sliding-slider",
        name: "Sliding Number",
        motion: "Each digit rolls to its new value",
    },
    Highlight {
        slug: "word-rotate",
        example: "word-rotate-tips",
        name: "Word Rotate",
        motion: "One line gives way to the next",
    },
    Highlight {
        slug: "text-loop",
        example: "text-loop-basic",
        name: "Text Loop",
        motion: "Short phrases take turns",
    },
    Highlight {
        slug: "text-shimmer",
        example: "text-shimmer-basic",
        name: "Text Shimmer",
        motion: "Light crosses the words while you wait",
    },
];

pub static INTRODUCTION: DocsPage = DocsPage {
    slug: "",
    title: "Introduction - ndekoui",
    is_ported: ByFlavour {
        leptos: true,
        dioxus: true,
    },
    blocks: &[
        Block::Heading {
            level: 1,
            id: "documentation",
            label: "Documentation",
            children: &[Inline::Text("Documentation")],
        },
        Block::Paragraph(&[Inline::Text(
            "How to install ndekoui, give it your colours and use it in a Leptos, a Dioxus or a GPUI app.",
        )]),
        Block::Heading {
            level: 2,
            id: "guides",
            label: "Guides",
            children: &[Inline::Text("Guides")],
        },
        Block::List(&[
            &[
                Inline::Link {
                    href: "/docs/installation",
                    children: &[Inline::Text("Installation")],
                },
                Inline::Text(": set a project up once, then add any item."),
            ],
            &[
                Inline::Link {
                    href: "/docs/cli",
                    children: &[Inline::Text("CLI")],
                },
                Inline::Text(": every command and its options."),
            ],
            &[
                Inline::Link {
                    href: "/docs/theming",
                    children: &[Inline::Text("Theming")],
                },
                Inline::Text(": the tokens, the presets and your own colours."),
            ],
            &[
                Inline::Link {
                    href: "/docs/gpui",
                    children: &[Inline::Text("GPUI")],
                },
                Inline::Text(": the same items in a native desktop app."),
            ],
            &[
                Inline::Link {
                    href: "/docs/why-rust",
                    children: &[Inline::Text("Why Rust")],
                },
                Inline::Text(": when to pick this edition, and when to pick React."),
            ],
            &[
                Inline::Link {
                    href: "/docs/mcp",
                    children: &[Inline::Text("MCP server")],
                },
                Inline::Text(": let your AI editor search, read and install."),
            ],
            &[
                Inline::Link {
                    href: "/docs/registry",
                    children: &[Inline::Text("Registry")],
                },
                Inline::Text(": share your own components with the same command."),
            ],
        ]),
        Block::Heading {
            level: 2,
            id: "find-a-component",
            label: "Find a component",
            children: &[Inline::Text("Find a component")],
        },
        Block::Paragraph(&[
            Inline::Text("Every component is under "),
            Inline::Link {
                href: "/components",
                children: &[Inline::Text("Components")],
            },
            Inline::Text(
                ", in the category of what it does. The animated ones have a page of their own there, with their examples, their props and the command that installs them.",
            ),
        ]),
        Block::Heading {
            level: 2,
            id: "how-they-are-made",
            label: "How they are made",
            children: &[Inline::Text("How they are made")],
        },
        Block::Heading {
            level: 3,
            id: "built-around-motion",
            label: "Built around motion",
            children: &[Inline::Text("Built around motion")],
        },
        Block::Paragraph(&[
            Inline::Text(
                "The components play their motion with the browser, and their springs follow the curves that ",
            ),
            Inline::Link {
                href: "https://motion.dev/",
                children: &[Inline::Text("Motion")],
            },
            Inline::Text(" draws for the React edition of ndekoui."),
        ]),
        Block::Heading {
            level: 3,
            id: "yours-to-change",
            label: "Yours to change",
            children: &[Inline::Text("Yours to change")],
        },
        Block::Paragraph(&[Inline::Text(
            "The command copies the code into your project. Edit it there like the rest of your own code.",
        )]),
        Block::Heading {
            level: 3,
            id: "open-source",
            label: "Open source",
            children: &[Inline::Text("Open source")],
        },
        Block::Paragraph(&[Inline::Text(
            "ndekoui is open source, and contributions are welcome.",
        )]),
    ],
};
