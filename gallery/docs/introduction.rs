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
            id: "motion-components",
            label: "Motion components",
            children: &[Inline::Text("Motion components")],
        },
        Block::Paragraph(&[
            Inline::Strong(&[
                Inline::MotionCount,
                Inline::Text(" components that move text, numbers, images and whole sections."),
            ]),
            Inline::Text(
                " Each one exists for Leptos and for Dioxus: its page plays the examples, shows their code and gives the command that installs it.",
            ),
        ]),
        Block::Paragraph(&[
            Inline::Text("New here? "),
            Inline::Link {
                href: "/docs/installation",
                children: &[Inline::Text("Set up the theme once")],
            },
            Inline::Text(", then add any of them to your project."),
        ]),
        Block::Heading {
            level: 2,
            id: "see-them-move",
            label: "See them move",
            children: &[Inline::Text("See them move")],
        },
        Block::MotionHighlights,
        Block::Heading {
            level: 2,
            id: "every-family",
            label: "Every family",
            children: &[Inline::Text("Every family")],
        },
        Block::MotionIndex,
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
