//! The pages of ndekoui's documentation.
//! Written by tools/docs/convert.mjs: run it again, never edit it.

use super::content::{Block, ByFlavour, DocsPage, Example, Inline, NavGroup, NavItem};

/// The groups of the side navigation, in ndekoui's order.
pub static NAVIGATION: &[NavGroup] = &[
    NavGroup {
        name: "Getting Started",
        items: &[
            NavItem {
                name: "Introduction",
                slug: "",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Installation",
                slug: "installation",
                is_new: false,
                is_updated: false,
            },
        ],
    },
    NavGroup {
        name: "Core Components",
        items: &[
            NavItem {
                name: "Accordion",
                slug: "accordion",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Animated Background",
                slug: "animated-background",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Animated Group",
                slug: "animated-group",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Border Beam",
                slug: "border-beam",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Border Trail",
                slug: "border-trail",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Carousel",
                slug: "carousel",
                is_new: false,
                is_updated: true,
            },
            NavItem {
                name: "Code Tree Viewer",
                slug: "code-tree-viewer",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Cursor",
                slug: "cursor",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Dialog",
                slug: "dialog",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Directional Drawer",
                slug: "directional-drawer",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Disclosure",
                slug: "disclosure",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "In View",
                slug: "in-view",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Infinite Slider",
                slug: "infinite-slider",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Post Card",
                slug: "post-card",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Shine Border",
                slug: "shine-border",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Terminal",
                slug: "terminal",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Transition Panel",
                slug: "transition-panel",
                is_new: false,
                is_updated: false,
            },
        ],
    },
    NavGroup {
        name: "Text Effects",
        items: &[
            NavItem {
                name: "Text Effect",
                slug: "text-effect",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Text Loop",
                slug: "text-loop",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Text Morph",
                slug: "text-morph",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Text Roll",
                slug: "text-roll",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Text Scramble",
                slug: "text-scramble",
                is_new: false,
                is_updated: true,
            },
            NavItem {
                name: "Text Shimmer",
                slug: "text-shimmer",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Text Shimmer Wave",
                slug: "text-shimmer-wave",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Word Roll",
                slug: "word-roll",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Highlighter",
                slug: "highlighter",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Text 3D Flip",
                slug: "text-3d-flip",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Word Rotate",
                slug: "word-rotate",
                is_new: true,
                is_updated: false,
            },
        ],
    },
    NavGroup {
        name: "Number Effects",
        items: &[
            NavItem {
                name: "Animated Number",
                slug: "animated-number",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Motion Number",
                slug: "motion-number",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Sliding Number",
                slug: "sliding-number",
                is_new: false,
                is_updated: false,
            },
        ],
    },
    NavGroup {
        name: "Interactive Elements",
        items: &[
            NavItem {
                name: "Confetti",
                slug: "confetti",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Dock",
                slug: "dock",
                is_new: false,
                is_updated: true,
            },
            NavItem {
                name: "Glow Effect",
                slug: "glow-effect",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Hover Cards",
                slug: "hover-cards",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Image Comparison",
                slug: "image-comparison",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Magic Card",
                slug: "magic-card",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Magnified Dock",
                slug: "magnified-doc",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Scroll Progress",
                slug: "scroll-progress",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Spinning Text",
                slug: "spinning-text",
                is_new: false,
                is_updated: true,
            },
            NavItem {
                name: "Spotlight",
                slug: "spotlight",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Spotlight Cards",
                slug: "spotlight-cards",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Tilt",
                slug: "tilt",
                is_new: false,
                is_updated: false,
            },
        ],
    },
    NavGroup {
        name: "Toolbars",
        items: &[
            NavItem {
                name: "Toolbar Dynamic",
                slug: "toolbar-dynamic",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Toolbar Expandable",
                slug: "toolbar-expandable",
                is_new: false,
                is_updated: false,
            },
        ],
    },
    NavGroup {
        name: "Advanced Effects",
        items: &[
            NavItem {
                name: "Magnetic",
                slug: "magnetic",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Morphing Dialog",
                slug: "morphing-dialog",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Morphing Popover",
                slug: "morphing-popover",
                is_new: false,
                is_updated: false,
            },
            NavItem {
                name: "Progressive Blur",
                slug: "progressive-blur",
                is_new: false,
                is_updated: true,
            },
        ],
    },
    NavGroup {
        name: "Scroll Effects",
        items: &[
            NavItem {
                name: "Horizontal Scroll",
                slug: "horizontal-scroll",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Scroll Animation",
                slug: "scroll-animation",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Scroll Text",
                slug: "scroll-text",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Scroll Text Marquee",
                slug: "scroll-text-marquee",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Smooth Scroll",
                slug: "smooth-scroll",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Stacking Cards",
                slug: "stacking-cards",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Sticky Scroll",
                slug: "sticky-scroll",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Timeline Animation",
                slug: "timeline-animation",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Scroll Velocity",
                slug: "scroll-velocity",
                is_new: true,
                is_updated: false,
            },
        ],
    },
    NavGroup {
        name: "Image Effects",
        items: &[
            NavItem {
                name: "Image Accordion",
                slug: "image-accordion",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Image Reveal",
                slug: "image-reveal",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Image Tabs",
                slug: "image-tabs",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Image Trail",
                slug: "image-trail",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Lens",
                slug: "lens",
                is_new: true,
                is_updated: false,
            },
        ],
    },
    NavGroup {
        name: "Layout Effects",
        items: &[
            NavItem {
                name: "Animated Beam",
                slug: "animated-beam",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Dotted Map",
                slug: "dotted-map",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Globe",
                slug: "globe",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Linear Modal",
                slug: "linear-modal",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Marquee",
                slug: "marquee",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Masonry Grid",
                slug: "masonry-grid",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Orbiting Circles",
                slug: "orbiting-circles",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Reorder List",
                slug: "reorder-list",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Swap Grid",
                slug: "swap-grid",
                is_new: true,
                is_updated: false,
            },
        ],
    },
    NavGroup {
        name: "Device Mocks",
        items: &[
            NavItem {
                name: "Android",
                slug: "android",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "iPhone",
                slug: "iphone",
                is_new: true,
                is_updated: false,
            },
            NavItem {
                name: "Safari",
                slug: "safari",
                is_new: true,
                is_updated: false,
            },
        ],
    },
];

/// Every page, drawn once its component and its examples are ported.
pub static PAGES: &[DocsPage] = &[
    DocsPage {
        slug: "",
        title: "Introduction - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "ndekoui",
                label: "ndekoui",
                children: &[Inline::Text("ndekoui")],
            },
            Block::Paragraph(&[
                Inline::Text(
                    "Make your website look better with beautifully designed motion components.",
                ),
                Inline::Break,
                Inline::Text(
                    " Easy to use. Customizable. Open Source. Built for engineers, designers, and founders.",
                ),
            ]),
            Block::Paragraph(&[Inline::Text(
                "ndekoui offers a collection of reusable animated components for Leptos and Dioxus, built with Tailwind CSS. Add smooth, engaging animations to your web projects, making them more interactive and enjoyable.",
            )]),
            Block::Heading {
                level: 2,
                id: "vision",
                label: "Vision",
                children: &[Inline::Text("Vision")],
            },
            Block::Paragraph(&[
                Inline::Text(
                    "ndekoui provides ready-to-use, customizable animated components for marketing websites and web applications, built on its own primitives, data and design language. Open-source libraries such as ",
                ),
                Inline::Link {
                    href: "https://github.com/ibelick/motion-primitives",
                    children: &[Inline::Text("Motion Primitives")],
                },
                Inline::Text(
                    " gave some of the starting ideas; the credits are in the repository.",
                ),
            ]),
            Block::Heading {
                level: 3,
                id: "easy-to-use-and-customize",
                label: "Easy to Use and customize",
                children: &[Inline::Text("Easy to Use and customize")],
            },
            Block::Paragraph(&[Inline::Text(
                "Each component has comprehensive examples and detailed documentation. You can use them directly or easily modify them to align with your custom UI kit, design system, or specific requirements.",
            )]),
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
                id: "open-source-and-community-driven",
                label: "Open source and community-driven",
                children: &[Inline::Text("Open source and community-driven")],
            },
            Block::Paragraph(&[Inline::Text(
                "ndekoui is open-source. Contributions are welcome to expand and improve the collection.",
            )]),
        ],
    },
    DocsPage {
        slug: "accordion",
        title: "Accordion - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "accordion",
                label: "Accordion",
                children: &[Inline::Text("Accordion")],
            },
            Block::Paragraph(&[Inline::Text(
                "A vertically stacked set of collapsible containers allowing users to toggle content visibility. Customize the animation effects with variants and transitions for expanding/collapsing the sections.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "accordion-basic",
                    label: "Accordion Basic",
                    children: &[Inline::Text("Accordion Basic")],
                },
                Block::Preview(Example {
                    name: "accordion-basic",
                    title: "Accordion basic",
                    file: "docs/accordion/accordion_basic.rs",
                    class: "min-h-0 py-24 lg:px-32 px-8",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "accordion-with-icons",
                    label: "Accordion with icons",
                    children: &[Inline::Text("Accordion with icons")],
                },
                Block::Paragraph(&[
                    Inline::Text("You can control transformations on elements inside "),
                    Inline::Code("AccordionTrigger"),
                    Inline::Text(" using "),
                    Inline::Code("group-data-[expanded]:...."),
                    Inline::Text(". Here, we apply "),
                    Inline::Code("-rotate-180"),
                    Inline::Text(
                        " to rotate the icon 180 degrees when its associated section is expanded.",
                    ),
                ]),
                Block::Preview(Example {
                    name: "accordion-icons",
                    title: "Accordion icons",
                    file: "docs/accordion/accordion_icons.rs",
                    class: "min-h-0 py-24 lg:px-32 px-8",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "accordion-custom-variants",
                    label: "Accordion custom variants",
                    children: &[Inline::Text("Accordion custom variants")],
                },
                Block::Preview(Example {
                    name: "accordion-variant",
                    title: "Accordion variant",
                    file: "docs/accordion/accordion_variant.rs",
                    class: "min-h-0 py-24 lg:px-32 px-8",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-accordion",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/accordion.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "accordion",
                label: "Accordion",
                children: &[Inline::Text("Accordion")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the accordion container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Signal<Transition>")],
                            &[Inline::Text(
                                "Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0))",
                            )],
                            &[Inline::Text("Transition settings for animation effects.")],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("Signal<AccordionVariants>")],
                            &[],
                            &[Inline::Text(
                                "Custom variants for expanded and collapsed states.",
                            )],
                        ],
                        &[
                            &[Inline::Text("expanded_value")],
                            &[Inline::Text("Option<Signal<Option<String>>>")],
                            &[],
                            &[Inline::Text("Controlled expanded value.")],
                        ],
                        &[
                            &[Inline::Text("on_value_change")],
                            &[Inline::Text("Option<Callback<Option<String>>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function when the expanded value changes.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("The content elements of the accordion.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the accordion container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Transition")],
                            &[Inline::Text(
                                "Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0))",
                            )],
                            &[Inline::Text("Transition settings for animation effects.")],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("AccordionVariants")],
                            &[],
                            &[Inline::Text(
                                "Custom variants for expanded and collapsed states.",
                            )],
                        ],
                        &[
                            &[Inline::Text("expanded_value")],
                            &[Inline::Text("Option<ReadSignal<Option<String>>>")],
                            &[],
                            &[Inline::Text("Controlled expanded value.")],
                        ],
                        &[
                            &[Inline::Text("on_value_change")],
                            &[Inline::Text("Option<EventHandler<Option<String>>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function when the expanded value changes.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The content elements of the accordion.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "accordionitem",
                label: "AccordionItem",
                children: &[Inline::Text("AccordionItem")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text(
                                "Unique identifier for controlling the accordion item state.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the accordion item container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("The content elements of the accordion item.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text(
                                "Unique identifier for controlling the accordion item state.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the accordion item container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The content elements of the accordion item.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "accordiontrigger",
                label: "AccordionTrigger",
                children: &[Inline::Text("AccordionTrigger")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the trigger element.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text(
                                "Content of the trigger, typically a string or formatted text.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the trigger element.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "Content of the trigger, typically a string or formatted text.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "accordioncontent",
                label: "AccordionContent",
                children: &[Inline::Text("AccordionContent")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the content container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("ChildrenFn")],
                            &[],
                            &[Inline::Text(
                                "The content displayed when the accordion item is expanded.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the content container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The content displayed when the accordion item is expanded.",
                            )],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "android",
        title: "Android - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "android",
                label: "Android",
                children: &[Inline::Text("Android")],
            },
            Block::Paragraph(&[
                Inline::Text(
                    "A modern Android phone, unbranded, drawn in SVG and CSS around a picture, a video or live UI: an aluminium frame with its side buttons, a punch-hole camera, thin even bezels, a drawn status bar and the gesture bar. It scales with its width and shares its API with the ",
                ),
                Inline::Link {
                    href: "/docs/iphone",
                    children: &[Inline::Text("iPhone")],
                },
                Inline::Text("."),
            ]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "live-ui",
                    label: "Live UI",
                    children: &[Inline::Text("Live UI")],
                },
                Block::Paragraph(&[Inline::Text(
                    "A week agenda built from our primitives. Pick a day and the indicator travels to it.",
                )]),
                Block::Preview(Example {
                    name: "android-agenda",
                    title: "Android agenda",
                    file: "docs/android/android_agenda.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "dark-screen",
                    label: "Dark screen",
                    children: &[Inline::Text("Dark screen")],
                },
                Block::Paragraph(&[
                    Inline::Text(
                        "The screen reads the theme tokens. Wrap the phone in an element with the ",
                    ),
                    Inline::Code("dark"),
                    Inline::Text(" class to show the dark screen on a light page."),
                ]),
                Block::Preview(Example {
                    name: "android-dark",
                    title: "Android dark",
                    file: "docs/android/android_dark.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "changing-screens",
                    label: "Changing screens",
                    children: &[Inline::Text("Changing screens")],
                },
                Block::Paragraph(&[Inline::Text(
                    "A picture with live UI on top of it. When the picture changes, the new one fades in over the old one and the status bar takes the tone of the new picture.",
                )]),
                Block::Preview(Example {
                    name: "android-screens",
                    title: "Android screens",
                    file: "docs/android/android_screens.rs",
                    class: "",
                    is_replayable: false,
                }),
                Block::Paragraph(&[
                    Inline::Text("The "),
                    Inline::Link {
                        href: "/docs/safari#hero-arrangement",
                        children: &[Inline::Text("Safari")],
                    },
                    Inline::Text(
                        " page composes the Android phone with the browser and the iPhone for a landing page.",
                    ),
                ]),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-android",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/android.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "android",
                label: "Android",
                children: &[Inline::Text("Android")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("image_src")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("A picture covering the screen.")],
                        ],
                        &[
                            &[Inline::Text("video_src")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text(
                                    "A muted looping video covering the screen. It wins over ",
                                ),
                                Inline::Code("image_src"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("alt")],
                            &[Inline::Text("Signal<String>")],
                            &[],
                            &[
                                Inline::Text(
                                    "The text alternative of the picture or the video. Leave it empty when ",
                                ),
                                Inline::Code("label"),
                                Inline::Text(" already says what the screen shows."),
                            ],
                        ],
                        &[
                            &[Inline::Text("finish")],
                            &[Inline::Text("Signal<AndroidFinish>")],
                            &[Inline::Text("AndroidFinish::Black")],
                            &[Inline::Text("The aluminium of the frame and the buttons.")],
                        ],
                        &[
                            &[Inline::Text("status_bar")],
                            &[Inline::Text("Signal<AndroidStatusBar>")],
                            &[Inline::Text("AndroidStatusBar::Auto")],
                            &[
                                Inline::Text("The colour of the status bar and the gesture bar. "),
                                Inline::Code("auto"),
                                Inline::Text(
                                    " uses the text colour of the theme; set it for a picture.",
                                ),
                            ],
                        ],
                        &[
                            &[Inline::Text("time")],
                            &[Inline::Text("Signal<String>")],
                            &[Inline::Text("\"9:41\"")],
                            &[Inline::Text(
                                "The time in the status bar. An empty string leaves it out, as on a lock screen.",
                            )],
                        ],
                        &[
                            &[Inline::Text("safe_area")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Keeps live UI below the status bar and above the gesture bar. Turn it off to draw under them.",
                            )],
                        ],
                        &[
                            &[Inline::Text("label")],
                            &[Inline::Text("Signal<String>")],
                            &[Inline::Text("\"Phone screen\"")],
                            &[Inline::Text("The accessible name of the figure.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for the device. Its width sets the size, up to the 450px of the real device.",
                            )],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Your own inline style, written after the phone's.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Option<Children>")],
                            &[],
                            &[Inline::Text(
                                "Live UI for the screen, drawn above the picture or the video when both are given. It scrolls when it is taller.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("image_src")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("A picture covering the screen.")],
                        ],
                        &[
                            &[Inline::Text("video_src")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text(
                                    "A muted looping video covering the screen. It wins over ",
                                ),
                                Inline::Code("image_src"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("alt")],
                            &[Inline::Text("String")],
                            &[],
                            &[
                                Inline::Text(
                                    "The text alternative of the picture or the video. Leave it empty when ",
                                ),
                                Inline::Code("label"),
                                Inline::Text(" already says what the screen shows."),
                            ],
                        ],
                        &[
                            &[Inline::Text("finish")],
                            &[Inline::Text("AndroidFinish")],
                            &[Inline::Text("AndroidFinish::Black")],
                            &[Inline::Text("The aluminium of the frame and the buttons.")],
                        ],
                        &[
                            &[Inline::Text("status_bar")],
                            &[Inline::Text("AndroidStatusBar")],
                            &[Inline::Text("AndroidStatusBar::Auto")],
                            &[
                                Inline::Text("The colour of the status bar and the gesture bar. "),
                                Inline::Code("auto"),
                                Inline::Text(
                                    " uses the text colour of the theme; set it for a picture.",
                                ),
                            ],
                        ],
                        &[
                            &[Inline::Text("time")],
                            &[Inline::Text("String")],
                            &[Inline::Text("\"9:41\"")],
                            &[Inline::Text(
                                "The time in the status bar. An empty string leaves it out, as on a lock screen.",
                            )],
                        ],
                        &[
                            &[Inline::Text("safe_area")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Keeps live UI below the status bar and above the gesture bar. Turn it off to draw under them.",
                            )],
                        ],
                        &[
                            &[Inline::Text("label")],
                            &[Inline::Text("String")],
                            &[Inline::Text("\"Phone screen\"")],
                            &[Inline::Text("The accessible name of the figure.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for the device. Its width sets the size, up to the 450px of the real device.",
                            )],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Your own inline style, written after the phone's.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Option<Element>")],
                            &[],
                            &[Inline::Text(
                                "Live UI for the screen, drawn above the picture or the video when both are given. It scrolls when it is taller.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Paragraph(&[
                Inline::Text(
                    "Everything is clipped to the corner radius of the screen. Live UI renders at its own size; the hardware, the status bar and the camera scale with the width. The device is a size container, so live UI can scale with it too through ",
                ),
                Inline::Code("cqw"),
                Inline::Text(" units, as the lock screen of the last example does."),
            ]),
            Block::Paragraph(&[
                Inline::Text("The device is a "),
                Inline::Code("figure"),
                Inline::Text(" named by "),
                Inline::Code("label"),
                Inline::Text(
                    "; the frame, the status bar, the camera and the gesture bar are hidden from assistive technologies. When ",
                ),
                Inline::Code("image_src"),
                Inline::Text(" or "),
                Inline::Code("video_src"),
                Inline::Text(
                    " changes, the new picture fades in over the old one in 240ms. Under reduced motion the fade stays, the video does not play by itself and shows its controls instead.",
                ),
            ]),
        ],
    },
    DocsPage {
        slug: "animated-background",
        title: "Animated background - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "animated-background",
                label: "Animated Background",
                children: &[Inline::Text("Animated Background")],
            },
            Block::Paragraph(&[Inline::Text(
                "Visually highlights selected items by sliding a background into view when hovered over or clicked. This smooth transition helps users focus on the active item, making it ideal for interactive lists, menus, or navigations where clear selection feedback is important.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "animated-tabs",
                    label: "Animated Tabs",
                    children: &[Inline::Text("Animated Tabs")],
                },
                Block::Preview(Example {
                    name: "animated-tabs",
                    title: "Animated tabs",
                    file: "docs/animated_background/animated_tabs.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "animated-tabs-hover",
                    label: "Animated Tabs Hover",
                    children: &[Inline::Text("Animated Tabs Hover")],
                },
                Block::Preview(Example {
                    name: "animated-tabs-hover",
                    title: "Animated tabs hover",
                    file: "docs/animated_background/animated_tabs_hover.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "animated-card-background",
                    label: "Animated Card Background",
                    children: &[Inline::Text("Animated Card Background")],
                },
                Block::Preview(Example {
                    name: "animated-card-background-hover",
                    title: "Animated card background hover",
                    file: "docs/animated_background/animated_card_background_hover.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "segmented-control",
                    label: "Segmented Control",
                    children: &[Inline::Text("Segmented Control")],
                },
                Block::Preview(Example {
                    name: "segmented-control",
                    title: "Segmented control",
                    file: "docs/animated_background/segmented_control.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-animated-background",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/animated_background.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("default_value")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "The default value to be used as the active item identifier.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_value_change")],
                            &[Inline::Text("Option<Callback<Option<String>>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function that is called when the active item changes.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "The class name to apply to the animated background for custom styling.",
                            )],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Option<Transition>")],
                            &[],
                            &[Inline::Text("The transition effect for animation effects.")],
                        ],
                        &[
                            &[Inline::Text("enable_hover")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[
                                Inline::Text("Enables or disables the hover effect. When "),
                                Inline::Code("enable_hover"),
                                Inline::Text(" is true, spacing between children cannot be added."),
                            ],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[
                                Inline::Text(
                                    "The content to be displayed within the animated background. ",
                                ),
                                Inline::Strong(&[
                                    Inline::Text("Each child must have a unique "),
                                    Inline::Code("data-id"),
                                    Inline::Text(" attribute to ensure correct functionality."),
                                ]),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("default_value")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "The default value to be used as the active item identifier.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_value_change")],
                            &[Inline::Text("Option<EventHandler<Option<String>>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function that is called when the active item changes.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "The class name to apply to the animated background for custom styling.",
                            )],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Option<Transition>")],
                            &[],
                            &[Inline::Text("The transition effect for animation effects.")],
                        ],
                        &[
                            &[Inline::Text("enable_hover")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[
                                Inline::Text("Enables or disables the hover effect. When "),
                                Inline::Code("enable_hover"),
                                Inline::Text(" is true, spacing between children cannot be added."),
                            ],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[
                                Inline::Text(
                                    "The content to be displayed within the animated background. ",
                                ),
                                Inline::Strong(&[
                                    Inline::Text("Each child must have a unique "),
                                    Inline::Code("data-id"),
                                    Inline::Text(" attribute to ensure correct functionality."),
                                ]),
                            ],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "animated-beam",
        title: "Animated Beam - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "animated-beam",
                label: "Animated Beam",
                children: &[Inline::Text("Animated Beam")],
            },
            Block::Paragraph(&[Inline::Text(
                "Lines that connect icon tiles, each with a highlight travelling from one end to the other, for showing how things flow on a marketing page.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "hub",
                    label: "Hub",
                    children: &[Inline::Text("Hub")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Three sources curve into one workspace, which feeds one person.",
                )]),
                Block::Preview(Example {
                    name: "animated-beam-hub",
                    title: "Animated beam hub",
                    file: "docs/animated_beam/animated_beam_hub.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "pipeline",
                    label: "Pipeline",
                    children: &[Inline::Text("Pipeline")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Straight beams with delays that line up, so each step starts when the previous one arrives.",
                )]),
                Block::Preview(Example {
                    name: "animated-beam-pipeline",
                    title: "Animated beam pipeline",
                    file: "docs/animated_beam/animated_beam_pipeline.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "two-way-sync",
                    label: "Two-way sync",
                    children: &[Inline::Text("Two-way sync")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Two arcs between the same tiles, one of them reversed.",
                )]),
                Block::Preview(Example {
                    name: "animated-beam-sync",
                    title: "Animated beam sync",
                    file: "docs/animated_beam/animated_beam_sync.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "request-and-response",
                    label: "Request and response",
                    children: &[Inline::Text("Request and response")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Two straight lanes between the same tiles. The offsets move each end off the centre: up or down for the lane, and out to the edge of each tile, so the highlight is visible for its whole trip.",
                )]),
                Block::Preview(Example {
                    name: "animated-beam-lanes",
                    title: "Animated beam lanes",
                    file: "docs/animated_beam/animated_beam_lanes.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-animated-beam",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/animated_beam.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "animatedbeam",
                label: "AnimatedBeam",
                children: &[Inline::Text("AnimatedBeam")],
            },
            Block::Paragraph(&[
                Inline::Text("Draws one beam inside its container. The container needs "),
                Inline::Code("position: relative"),
                Inline::Text("."),
            ]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("NodeRef<Div>")],
                            &[],
                            &[Inline::Text(
                                "The element the beam is drawn in. It is observed for size changes.",
                            )],
                        ],
                        &[
                            &[Inline::Text("from_ref")],
                            &[Inline::Text("NodeRef<Div>")],
                            &[],
                            &[Inline::Text(
                                "The node the beam starts from, at its centre.",
                            )],
                        ],
                        &[
                            &[Inline::Text("to_ref")],
                            &[Inline::Text("NodeRef<Div>")],
                            &[],
                            &[Inline::Text("The node the beam ends at, at its centre.")],
                        ],
                        &[
                            &[Inline::Text("curvature")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[Inline::Text(
                                "How far the middle of the line bends away from a straight line, in px.",
                            )],
                        ],
                        &[
                            &[Inline::Text("reverse")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[
                                Inline::Text("Whether the highlight travels from "),
                                Inline::Code("to_ref"),
                                Inline::Text(" to "),
                                Inline::Code("from_ref"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("3.0")],
                            &[Inline::Text("Seconds for one trip of the highlight.")],
                        ],
                        &[
                            &[Inline::Text("delay")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[Inline::Text("Seconds before the first trip.")],
                        ],
                        &[
                            &[Inline::Text("repeat_delay")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text("Seconds of rest between two trips.")],
                        ],
                        &[
                            &[Inline::Text("start_x_offset")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[
                                Inline::Text(
                                    "Moves the start of the beam sideways from the centre of ",
                                ),
                                Inline::Code("from_ref"),
                                Inline::Text(", in px."),
                            ],
                        ],
                        &[
                            &[Inline::Text("start_y_offset")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[
                                Inline::Text(
                                    "Moves the start of the beam up or down from the centre of ",
                                ),
                                Inline::Code("from_ref"),
                                Inline::Text(", in px."),
                            ],
                        ],
                        &[
                            &[Inline::Text("end_x_offset")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[
                                Inline::Text(
                                    "Moves the end of the beam sideways from the centre of ",
                                ),
                                Inline::Code("to_ref"),
                                Inline::Text(", in px."),
                            ],
                        ],
                        &[
                            &[Inline::Text("end_y_offset")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[
                                Inline::Text(
                                    "Moves the end of the beam up or down from the centre of ",
                                ),
                                Inline::Code("to_ref"),
                                Inline::Text(", in px."),
                            ],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes for the SVG.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("BeamAnchor")],
                            &[],
                            &[Inline::Text(
                                "The element the beam is drawn in. It is observed for size changes.",
                            )],
                        ],
                        &[
                            &[Inline::Text("from_ref")],
                            &[Inline::Text("BeamAnchor")],
                            &[],
                            &[Inline::Text(
                                "The node the beam starts from, at its centre.",
                            )],
                        ],
                        &[
                            &[Inline::Text("to_ref")],
                            &[Inline::Text("BeamAnchor")],
                            &[],
                            &[Inline::Text("The node the beam ends at, at its centre.")],
                        ],
                        &[
                            &[Inline::Text("curvature")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[Inline::Text(
                                "How far the middle of the line bends away from a straight line, in px.",
                            )],
                        ],
                        &[
                            &[Inline::Text("reverse")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[
                                Inline::Text("Whether the highlight travels from "),
                                Inline::Code("to_ref"),
                                Inline::Text(" to "),
                                Inline::Code("from_ref"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("3.0")],
                            &[Inline::Text("Seconds for one trip of the highlight.")],
                        ],
                        &[
                            &[Inline::Text("delay")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[Inline::Text("Seconds before the first trip.")],
                        ],
                        &[
                            &[Inline::Text("repeat_delay")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text("Seconds of rest between two trips.")],
                        ],
                        &[
                            &[Inline::Text("start_x_offset")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[
                                Inline::Text(
                                    "Moves the start of the beam sideways from the centre of ",
                                ),
                                Inline::Code("from_ref"),
                                Inline::Text(", in px."),
                            ],
                        ],
                        &[
                            &[Inline::Text("start_y_offset")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[
                                Inline::Text(
                                    "Moves the start of the beam up or down from the centre of ",
                                ),
                                Inline::Code("from_ref"),
                                Inline::Text(", in px."),
                            ],
                        ],
                        &[
                            &[Inline::Text("end_x_offset")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[
                                Inline::Text(
                                    "Moves the end of the beam sideways from the centre of ",
                                ),
                                Inline::Code("to_ref"),
                                Inline::Text(", in px."),
                            ],
                        ],
                        &[
                            &[Inline::Text("end_y_offset")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[
                                Inline::Text(
                                    "Moves the end of the beam up or down from the centre of ",
                                ),
                                Inline::Code("to_ref"),
                                Inline::Text(", in px."),
                            ],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes for the SVG.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "beamnode",
                label: "BeamNode",
                children: &[Inline::Text("BeamNode")],
            },
            Block::Paragraph(&[
                Inline::Text("An icon tile that sits above the beams. Renders a "),
                Inline::Code("<div>"),
                Inline::Text("."),
            ]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("node_ref")],
                            &[Inline::Text("NodeRef<Div>")],
                            &[],
                            &[
                                Inline::Text("The tile's element, which an "),
                                Inline::Code("AnimatedBeam"),
                                Inline::Text(" finds it by."),
                            ],
                        ],
                        &[
                            &[Inline::Text("material")],
                            &[Inline::Text("BeamNodeMaterial")],
                            &[Inline::Text("BeamNodeMaterial::Tile")],
                            &[Inline::Text(
                                "A flat tinted tile, a neutral key cap, or a gem plate in the primary colour.",
                            )],
                        ],
                        &[
                            &[Inline::Text("size")],
                            &[Inline::Text("BeamNodeSize")],
                            &[Inline::Text("BeamNodeSize::Md")],
                            &[Inline::Text(
                                "40, 48 or 64px, with the icon sized to match.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes for the tile.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("node_ref")],
                            &[Inline::Text("Option<BeamAnchor>")],
                            &[],
                            &[
                                Inline::Text("The tile's anchor, which an "),
                                Inline::Code("AnimatedBeam"),
                                Inline::Text(" finds it by."),
                            ],
                        ],
                        &[
                            &[Inline::Text("material")],
                            &[Inline::Text("BeamNodeMaterial")],
                            &[Inline::Text("BeamNodeMaterial::Tile")],
                            &[Inline::Text(
                                "A flat tinted tile, a neutral key cap, or a gem plate in the primary colour.",
                            )],
                        ],
                        &[
                            &[Inline::Text("size")],
                            &[Inline::Text("BeamNodeSize")],
                            &[Inline::Text("BeamNodeSize::Md")],
                            &[Inline::Text(
                                "40, 48 or 64px, with the icon sized to match.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes for the tile.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::List(&[
                    &[
                        Inline::Text(
                            "The beams are decorative SVG and hidden from assistive technology. Give the container ",
                        ),
                        Inline::Code("role=\"img\""),
                        Inline::Text(" and an "),
                        Inline::Code("aria-label"),
                        Inline::Text(" that says what the diagram shows."),
                    ],
                    &[Inline::Text(
                        "The highlight is the primary colour only, over a quiet line in the foreground colour.",
                    )],
                    &[Inline::Text(
                        "The highlight travels only while the container is on screen. With reduced motion, the lines stay and the highlight is gone.",
                    )],
                ])],
                dioxus: &[Block::List(&[
                    &[
                        Inline::Text(
                            "The beams are decorative SVG and hidden from assistive technology. Give the container ",
                        ),
                        Inline::Code("role: \"img\""),
                        Inline::Text(" and an "),
                        Inline::Code("aria-label"),
                        Inline::Text(" that says what the diagram shows."),
                    ],
                    &[Inline::Text(
                        "The highlight is the primary colour only, over a quiet line in the foreground colour.",
                    )],
                    &[Inline::Text(
                        "The highlight travels only while the container is on screen. With reduced motion, the lines stay and the highlight is gone.",
                    )],
                ])],
            }),
        ],
    },
    DocsPage {
        slug: "animated-group",
        title: "Animated Group - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "animated-group",
                label: "Animated Group",
                children: &[Inline::Text("Animated Group")],
            },
            Block::Paragraph(&[Inline::Text(
                "A wrapper that adds animated transitions to a group of child elements. It's perfect for creating staggered animations for lists, grids, or any collection of components.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "animated-group-with-preset",
                    label: "Animated Group with preset",
                    children: &[Inline::Text("Animated Group with preset")],
                },
                Block::Preview(Example {
                    name: "animated-group-preset",
                    title: "Animated group preset",
                    file: "docs/animated_group/animated_group_preset.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "animated-group-with-custom-variants",
                    label: "Animated Group with custom variants",
                    children: &[Inline::Text("Animated Group with custom variants")],
                },
                Block::Preview(Example {
                    name: "animated-group-custom-variants",
                    title: "Animated group custom variants",
                    file: "docs/animated_group/animated_group_custom_variants.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "animatedgroup-with-custom-variants",
                    label: "AnimatedGroup with custom variants",
                    children: &[Inline::Text("AnimatedGroup with custom variants")],
                },
                Block::Preview(Example {
                    name: "animated-group-custom-variants-2",
                    title: "Animated group custom variants 2",
                    file: "docs/animated_group/animated_group_custom_variants_2.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-animated-group",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/animated_group.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "animatedgroup",
                label: "AnimatedGroup",
                children: &[Inline::Text("AnimatedGroup")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("items")],
                            &[Inline::Text("Vec<AnyView>")],
                            &[],
                            &[Inline::Text("The items, in order.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("AnimatedGroupVariants")],
                            &[],
                            &[Inline::Text(
                                "Custom variants for container and item animations.",
                            )],
                        ],
                        &[
                            &[Inline::Text("preset")],
                            &[Inline::Text("AnimatedGroupPreset")],
                            &[Inline::Text("AnimatedGroupPreset::Fade")],
                            &[Inline::Text(
                                "Preset animations to apply to the group of elements.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("items")],
                            &[Inline::Text("Vec<Element>")],
                            &[],
                            &[Inline::Text("The items, in order.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("AnimatedGroupVariants")],
                            &[],
                            &[Inline::Text(
                                "Custom variants for container and item animations.",
                            )],
                        ],
                        &[
                            &[Inline::Text("preset")],
                            &[Inline::Text("AnimatedGroupPreset")],
                            &[Inline::Text("AnimatedGroupPreset::Fade")],
                            &[Inline::Text(
                                "Preset animations to apply to the group of elements.",
                            )],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "animated-number",
        title: "Animated Number - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "animated-number",
                label: "Animated Number",
                children: &[Inline::Text("Animated Number")],
            },
            Block::Paragraph(&[Inline::Text("Easily animate numbers.")]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "basic",
                    label: "Basic",
                    children: &[Inline::Text("Basic")],
                },
                Block::Preview(Example {
                    name: "animated-number-basic",
                    title: "Animated number basic",
                    file: "docs/animated_number/animated_number_basic.rs",
                    class: "min-h-[250px]",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "basic-counter",
                    label: "Basic counter",
                    children: &[Inline::Text("Basic counter")],
                },
                Block::Preview(Example {
                    name: "animated-number-counter",
                    title: "Animated number counter",
                    file: "docs/animated_number/animated_number_counter.rs",
                    class: "min-h-[250px]",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "with-useinview",
                    label: "With use_in_view",
                    children: &[Inline::Text("With use_in_view")],
                },
                Block::Preview(Example {
                    name: "animated-number-in-view",
                    title: "Animated number in view",
                    file: "docs/animated_number/animated_number_in_view.rs",
                    class: "min-h-[250px]",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-animated-number",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/animated_number.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("Signal<f64>")],
                            &[],
                            &[Inline::Text("The number to be animated.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the number item container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("spring_options")],
                            &[Inline::Text("SpringOptions")],
                            &[],
                            &[Inline::Text("Spring options for the animation.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("f64")],
                            &[],
                            &[Inline::Text("The number to be animated.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the number item container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("spring_options")],
                            &[Inline::Text("SpringOptions")],
                            &[],
                            &[Inline::Text("Spring options for the animation.")],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "border-beam",
        title: "Border Beam - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "border-beam",
                label: "Border Beam",
                children: &[Inline::Text("Border Beam")],
            },
            Block::Paragraph(&[Inline::Text(
                "A beam that travels around the border of a card while something is in progress. Its head is the primary colour and its tail fades out behind it, following the rounded corners exactly.",
            )]),
            Block::Paragraph(&[
                Inline::Link {
                    href: "/docs/border-trail",
                    children: &[Inline::Text("Border Trail")],
                },
                Inline::Text(
                    " moves a soft neutral spot along the edge and fits a loading placeholder. Border Beam draws a line on the border itself, in the brand colour, and fades away when the work it stands for stops.",
                ),
            ]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "while-a-task-runs",
                    label: "While a task runs",
                    children: &[Inline::Text("While a task runs")],
                },
                Block::Paragraph(&[Inline::Text(
                    "The beam runs while the sync runs. Pause it and the beam fades out, then stops.",
                )]),
                Block::Preview(Example {
                    name: "border-beam-sync",
                    title: "Border beam sync",
                    file: "docs/border_beam/border_beam_sync.rs",
                    class: "p-4 sm:p-6",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "two-beams",
                    label: "Two beams",
                    children: &[Inline::Text("Two beams")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Two shorter beams on opposite sides, travelling anticlockwise.",
                )]),
                Block::Preview(Example {
                    name: "border-beam-pair",
                    title: "Border beam pair",
                    file: "docs/border_beam/border_beam_pair.rs",
                    class: "p-4 sm:p-6",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-border-beam",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/border_beam.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "borderbeam",
                label: "BorderBeam",
                children: &[Inline::Text("BorderBeam")],
            },
            Block::Paragraph(&[
                Inline::Text("Place it inside a card with "),
                Inline::Code("position: relative"),
                Inline::Text(
                    ". It reads the card's corner radius and size, and redraws when they change. The card does not need ",
                ),
                Inline::Code("overflow: hidden"),
                Inline::Text("."),
            ]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("6.0")],
                            &[Inline::Text(
                                "Seconds for a beam to go once around the card.",
                            )],
                        ],
                        &[
                            &[Inline::Text("length")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.3")],
                            &[Inline::Text(
                                "The length of a beam, as a share of the border, from 0 to 1.",
                            )],
                        ],
                        &[
                            &[Inline::Text("width")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.5")],
                            &[Inline::Text("The thickness of the beam, in px.")],
                        ],
                        &[
                            &[Inline::Text("count")],
                            &[Inline::Text("u32")],
                            &[Inline::Text("1")],
                            &[Inline::Text("How many beams travel, evenly spaced.")],
                        ],
                        &[
                            &[Inline::Text("offset")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[Inline::Text(
                                "Where the beam starts, as a share of the border from the top left corner.",
                            )],
                        ],
                        &[
                            &[Inline::Text("reverse")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Whether the beam travels anticlockwise.")],
                        ],
                        &[
                            &[Inline::Text("active")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Whether the beam shows. Turning it off fades the beam out, then pauses it.",
                            )],
                        ],
                        &[
                            &[Inline::Text("radius")],
                            &[Inline::Text("Option<f64>")],
                            &[],
                            &[Inline::Text(
                                "The corner radius in px, when it should not be read from the card.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text("Classes for the SVG. The colour comes from "),
                                Inline::Code("text-primary"),
                                Inline::Text(" and can be replaced."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("6.0")],
                            &[Inline::Text(
                                "Seconds for a beam to go once around the card.",
                            )],
                        ],
                        &[
                            &[Inline::Text("length")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.3")],
                            &[Inline::Text(
                                "The length of a beam, as a share of the border, from 0 to 1.",
                            )],
                        ],
                        &[
                            &[Inline::Text("width")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.5")],
                            &[Inline::Text("The thickness of the beam, in px.")],
                        ],
                        &[
                            &[Inline::Text("count")],
                            &[Inline::Text("u32")],
                            &[Inline::Text("1")],
                            &[Inline::Text("How many beams travel, evenly spaced.")],
                        ],
                        &[
                            &[Inline::Text("offset")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[Inline::Text(
                                "Where the beam starts, as a share of the border from the top left corner.",
                            )],
                        ],
                        &[
                            &[Inline::Text("reverse")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Whether the beam travels anticlockwise.")],
                        ],
                        &[
                            &[Inline::Text("active")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Whether the beam shows. Turning it off fades the beam out, then pauses it.",
                            )],
                        ],
                        &[
                            &[Inline::Text("radius")],
                            &[Inline::Text("Option<f64>")],
                            &[],
                            &[Inline::Text(
                                "The corner radius in px, when it should not be read from the card.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text("Classes for the SVG. The colour comes from "),
                                Inline::Code("text-primary"),
                                Inline::Text(" and can be replaced."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::List(&[
                &[Inline::Text(
                    "The beam is decorative SVG and hidden from assistive technology. Say what is in progress in text, as the sync example does with a polite live region.",
                )],
                &[Inline::Text(
                    "The beam pauses while the card is off screen.",
                )],
                &[Inline::Text(
                    "With reduced motion the beam stays still where it starts.",
                )],
            ]),
        ],
    },
    DocsPage {
        slug: "border-trail",
        title: "Border Trail - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "border-trail",
                label: "Border Trail",
                children: &[Inline::Text("Border Trail")],
            },
            Block::Paragraph(&[Inline::Text(
                "Animated border effect that moves along the edges of its parent container.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "border-trail-card",
                    label: "Border Trail Card",
                    children: &[Inline::Text("Border Trail Card")],
                },
                Block::Preview(Example {
                    name: "border-trail-card-1",
                    title: "Border trail card 1",
                    file: "docs/border_trail/border_trail_card_1.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "border-trail-loading-card",
                    label: "Border Trail Loading Card",
                    children: &[Inline::Text("Border Trail Loading Card")],
                },
                Block::Preview(Example {
                    name: "border-trail-card-2",
                    title: "Border trail card 2",
                    file: "docs/border_trail/border_trail_card_2.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "border-trail-textarea",
                    label: "Border Trail Textarea",
                    children: &[Inline::Text("Border Trail Textarea")],
                },
                Block::Preview(Example {
                    name: "border-trail-textarea",
                    title: "Border trail textarea",
                    file: "docs/border_trail/border_trail_textarea.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-border-trail",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/border_trail.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "border-trail",
                label: "Border Trail",
                children: &[Inline::Text("Border Trail")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Additional CSS classes for styling the border trail.",
                            )],
                        ],
                        &[
                            &[Inline::Text("size")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("60.0")],
                            &[Inline::Text("Size of the animated border effect.")],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("BorderTrailTransition")],
                            &[Inline::Text(
                                "BorderTrailTransition { duration: 5.0, ease: CubicBezier::new(0.0, 0.0, 1.0, 1.0), repeat: None, }",
                            )],
                            &[Inline::Text(
                                "Custom transition settings for the animation.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_animation_complete")],
                            &[Inline::Text("Option<Callback<()>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function triggered when the animation completes.",
                            )],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("More inline styles for the light.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Additional CSS classes for styling the border trail.",
                            )],
                        ],
                        &[
                            &[Inline::Text("size")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("60.0")],
                            &[Inline::Text("Size of the animated border effect.")],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("BorderTrailTransition")],
                            &[Inline::Text(
                                "BorderTrailTransition { duration: 5.0, ease: CubicBezier::new(0.0, 0.0, 1.0, 1.0), repeat: None, }",
                            )],
                            &[Inline::Text(
                                "Custom transition settings for the animation.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_animation_complete")],
                            &[Inline::Text("Option<EventHandler<()>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function triggered when the animation completes.",
                            )],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("More inline styles for the light.")],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "carousel",
        title: "Carousel - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "carousel",
                label: "Carousel",
                children: &[Inline::Text("Carousel")],
            },
            Block::Paragraph(&[Inline::Text(
                "A flexible and easy-to-use carousel with customizable navigation and indicators.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "carousel-basic",
                    label: "Carousel basic",
                    children: &[Inline::Text("Carousel basic")],
                },
                Block::Preview(Example {
                    name: "carousel-basic",
                    title: "Carousel basic",
                    file: "docs/carousel/carousel_basic.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "carousel-with-custom-sizes",
                    label: "Carousel with custom sizes",
                    children: &[Inline::Text("Carousel with custom sizes")],
                },
                Block::Paragraph(&[
                    Inline::Text("We use "),
                    Inline::Code("basis-1/3"),
                    Inline::Text(
                        " to set the width of each carousel item to one-third of the container.",
                    ),
                ]),
                Block::Preview(Example {
                    name: "carousel-custom-sizes",
                    title: "Carousel custom sizes",
                    file: "docs/carousel/carousel_custom_sizes.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "carousel-with-custom-sizes-and-spacing",
                    label: "Carousel with custom sizes and spacing",
                    children: &[Inline::Text("Carousel with custom sizes and spacing")],
                },
                Block::Paragraph(&[
                    Inline::Text("We use "),
                    Inline::Code("-ml-4"),
                    Inline::Text(" on "),
                    Inline::Code("CarouselContent"),
                    Inline::Text(" and "),
                    Inline::Code("pl-4"),
                    Inline::Text(" on "),
                    Inline::Code("CarouselItem"),
                    Inline::Text(" to add spacing between carousel items."),
                ]),
                Block::Preview(Example {
                    name: "carousel-spacing",
                    title: "Carousel spacing",
                    file: "docs/carousel/carousel_spacing.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "carousel-with-custom-indicators",
                    label: "Carousel with custom indicators",
                    children: &[Inline::Text("Carousel with custom indicators")],
                },
                Block::Paragraph(&[
                    Inline::Text("We can use "),
                    Inline::Code("index"),
                    Inline::Text(" and "),
                    Inline::Code("on_index_change"),
                    Inline::Text(" to create custom indicators for the carousel."),
                ]),
                Block::Preview(Example {
                    name: "carousel-custom-indicator",
                    title: "Carousel custom indicator",
                    file: "docs/carousel/carousel_custom_indicator.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "autoplay-and-loop",
                    label: "Autoplay and loop",
                    children: &[Inline::Text("Autoplay and loop")],
                },
                Block::ByFlavour(ByFlavour {
                    leptos: &[Block::Paragraph(&[
                        Inline::Code("autoplay"),
                        Inline::Text(" moves to the next slide every "),
                        Inline::Code("autoplay_delay"),
                        Inline::Text(
                            " milliseconds and returns to the first after the last. It pauses while the pointer is over the carousel, while a keyboard user is inside it, while a slide is dragged and while the tab is hidden. ",
                        ),
                        Inline::Code("CarouselAutoplayToggle"),
                        Inline::Text(" gives a lasting pause, and "),
                        Inline::Code("CarouselProgress type=CarouselProgressType::Autoplay"),
                        Inline::Text(" shows the time left. With "),
                        Inline::Code("loop"),
                        Inline::Text(
                            ", the arrows and the arrow keys wrap around too. The dots use ",
                        ),
                        Inline::Code("variant=CarouselIndicatorVariant::Travel"),
                        Inline::Text(": one dot slides to the new position."),
                    ])],
                    dioxus: &[Block::Paragraph(&[
                        Inline::Code("autoplay"),
                        Inline::Text(" moves to the next slide every "),
                        Inline::Code("autoplay_delay"),
                        Inline::Text(
                            " milliseconds and returns to the first after the last. It pauses while the pointer is over the carousel, while a keyboard user is inside it, while a slide is dragged and while the tab is hidden. ",
                        ),
                        Inline::Code("CarouselAutoplayToggle"),
                        Inline::Text(" gives a lasting pause, and "),
                        Inline::Code("CarouselProgress type: CarouselProgressType::Autoplay"),
                        Inline::Text(" shows the time left. With "),
                        Inline::Code("loop"),
                        Inline::Text(
                            ", the arrows and the arrow keys wrap around too. The dots use ",
                        ),
                        Inline::Code("variant: CarouselIndicatorVariant::Travel"),
                        Inline::Text(": one dot slides to the new position."),
                    ])],
                }),
                Block::Preview(Example {
                    name: "carousel-autoplay",
                    title: "Carousel autoplay",
                    file: "docs/carousel/carousel_autoplay.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "thumbnails",
                    label: "Thumbnails",
                    children: &[Inline::Text("Thumbnails")],
                },
                Block::Paragraph(&[
                    Inline::Code("CarouselThumbnails"),
                    Inline::Text(" holds one "),
                    Inline::Code("CarouselThumbnail"),
                    Inline::Text(
                        " per slide. The ring travels to the chosen thumbnail, and the strip scrolls to keep it in view.",
                    ),
                ]),
                Block::Preview(Example {
                    name: "carousel-thumbnails",
                    title: "Carousel thumbnails",
                    file: "docs/carousel/carousel_thumbnails.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "slides-per-view",
                    label: "Slides per view",
                    children: &[Inline::Text("Slides per view")],
                },
                Block::Paragraph(&[
                    Inline::Code("slides_per_view"),
                    Inline::Text(
                        " sets the width of every item and stops at the last full view, so no empty space shows at the end. A fraction lets the next slide peek in. ",
                    ),
                    Inline::Code("CarouselProgress"),
                    Inline::Text(" shows the position."),
                ]),
                Block::Preview(Example {
                    name: "carousel-slides-per-view",
                    title: "Carousel slides per view",
                    file: "docs/carousel/carousel_slides_per_view.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "vertical",
                    label: "Vertical",
                    children: &[Inline::Text("Vertical")],
                },
                Block::ByFlavour(ByFlavour {
                    leptos: &[Block::Paragraph(&[
                        Inline::Code("orientation=Orientation::Vertical"),
                        Inline::Text(
                            " stacks the slides, turns the arrows and the arrow keys up and down, and drags along the vertical axis. Give ",
                        ),
                        Inline::Code("CarouselContent"),
                        Inline::Text(" a height and the items "),
                        Inline::Code("basis-full"),
                        Inline::Text("."),
                    ])],
                    dioxus: &[Block::Paragraph(&[
                        Inline::Code("orientation: Orientation::Vertical"),
                        Inline::Text(
                            " stacks the slides, turns the arrows and the arrow keys up and down, and drags along the vertical axis. Give ",
                        ),
                        Inline::Code("CarouselContent"),
                        Inline::Text(" a height and the items "),
                        Inline::Code("basis-full"),
                        Inline::Text("."),
                    ])],
                }),
                Block::Preview(Example {
                    name: "carousel-vertical",
                    title: "Carousel vertical",
                    file: "docs/carousel/carousel_vertical.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "auto-scroll",
                    label: "Auto-scroll",
                    children: &[Inline::Text("Auto-scroll")],
                },
                Block::Paragraph(&[
                    Inline::Text("For a strip that keeps moving, use "),
                    Inline::Link {
                        href: "/docs/infinite-slider",
                        children: &[Inline::Text("Infinite Slider")],
                    },
                    Inline::Text(": it loops without an end and slows down under the pointer."),
                ]),
                Block::Preview(Example {
                    name: "carousel-auto-scroll",
                    title: "Carousel auto scroll",
                    file: "docs/carousel/carousel_auto_scroll.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-carousel",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/carousel.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "carousel",
                label: "Carousel",
                children: &[Inline::Text("Carousel")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("The content elements of the carousel.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the carousel container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("initial_index")],
                            &[Inline::Text("usize")],
                            &[Inline::Text("0")],
                            &[Inline::Text("Initial index of the active carousel item.")],
                        ],
                        &[
                            &[Inline::Text("index")],
                            &[Inline::Text("MaybeProp<usize>")],
                            &[],
                            &[Inline::Text(
                                "Controlled index of the active carousel item.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_index_change")],
                            &[Inline::Text("Option<Callback<usize>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function when the active index changes.",
                            )],
                        ],
                        &[
                            &[Inline::Text("disable_drag")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Whether dragging is disabled.")],
                        ],
                        &[
                            &[Inline::Text("orientation")],
                            &[Inline::Text("Signal<Orientation>")],
                            &[],
                            &[Inline::Text(
                                "The axis of the slides, the arrows, the arrow keys and the drag.",
                            )],
                        ],
                        &[
                            &[Inline::Text("loop")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Whether the last slide leads back to the first, and the first to the last.",
                            )],
                        ],
                        &[
                            &[Inline::Text("slides_per_view")],
                            &[Inline::Text("MaybeProp<f64>")],
                            &[],
                            &[Inline::Text(
                                "How many slides fit in the view; sets their width and stops at the last full view.",
                            )],
                        ],
                        &[
                            &[Inline::Text("autoplay")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Whether the slides advance on their own. Off under reduced motion.",
                            )],
                        ],
                        &[
                            &[Inline::Text("autoplay_delay")],
                            &[Inline::Text("Signal<f64>")],
                            &[Inline::Text("5000.0")],
                            &[Inline::Text("The time on each slide, in milliseconds.")],
                        ],
                        &[
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("The name of the carousel region.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The content elements of the carousel.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the carousel container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("initial_index")],
                            &[Inline::Text("usize")],
                            &[Inline::Text("0")],
                            &[Inline::Text("Initial index of the active carousel item.")],
                        ],
                        &[
                            &[Inline::Text("index")],
                            &[Inline::Text("Option<usize>")],
                            &[],
                            &[Inline::Text(
                                "Controlled index of the active carousel item.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_index_change")],
                            &[Inline::Text("Option<EventHandler<usize>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function when the active index changes.",
                            )],
                        ],
                        &[
                            &[Inline::Text("disable_drag")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Whether dragging is disabled.")],
                        ],
                        &[
                            &[Inline::Text("orientation")],
                            &[Inline::Text("Orientation")],
                            &[],
                            &[Inline::Text(
                                "The axis of the slides, the arrows, the arrow keys and the drag.",
                            )],
                        ],
                        &[
                            &[Inline::Text("loop")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Whether the last slide leads back to the first, and the first to the last.",
                            )],
                        ],
                        &[
                            &[Inline::Text("slides_per_view")],
                            &[Inline::Text("Option<f64>")],
                            &[],
                            &[Inline::Text(
                                "How many slides fit in the view; sets their width and stops at the last full view.",
                            )],
                        ],
                        &[
                            &[Inline::Text("autoplay")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Whether the slides advance on their own. Off under reduced motion.",
                            )],
                        ],
                        &[
                            &[Inline::Text("autoplay_delay")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("5000.0")],
                            &[Inline::Text("The time on each slide, in milliseconds.")],
                        ],
                        &[
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("The name of the carousel region.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "carouselnavigation",
                label: "CarouselNavigation",
                children: &[Inline::Text("CarouselNavigation")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the navigation container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class_button")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the navigation buttons.",
                            )],
                        ],
                        &[
                            &[Inline::Text("always_show")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Whether navigation buttons are always visible.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the navigation container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class_button")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the navigation buttons.",
                            )],
                        ],
                        &[
                            &[Inline::Text("always_show")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Whether navigation buttons are always visible.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "carouselindicator",
                label: "CarouselIndicator",
                children: &[Inline::Text("CarouselIndicator")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the indicator container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class_button")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the indicator buttons.",
                            )],
                        ],
                        &[
                            &[Inline::Text("variant")],
                            &[Inline::Text("Signal<CarouselIndicatorVariant>")],
                            &[Inline::Text("CarouselIndicatorVariant::Dots")],
                            &[
                                Inline::Text("With "),
                                Inline::Code("travel"),
                                Inline::Text(", one dot slides to the active position."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the indicator container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class_button")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the indicator buttons.",
                            )],
                        ],
                        &[
                            &[Inline::Text("variant")],
                            &[Inline::Text("CarouselIndicatorVariant")],
                            &[Inline::Text("CarouselIndicatorVariant::Dots")],
                            &[
                                Inline::Text("With "),
                                Inline::Code("travel"),
                                Inline::Text(", one dot slides to the active position."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "carouselprogress",
                label: "CarouselProgress",
                children: &[Inline::Text("CarouselProgress")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the track.")],
                        ],
                        &[
                            &[Inline::Text("class_bar")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the bar.")],
                        ],
                        &[
                            &[Inline::Text("type")],
                            &[Inline::Text("CarouselProgressType")],
                            &[Inline::Text("CarouselProgressType::Position")],
                            &[Inline::Text(
                                "The position among the slides, or the time left on this slide.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the track.")],
                        ],
                        &[
                            &[Inline::Text("class_bar")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the bar.")],
                        ],
                        &[
                            &[Inline::Text("type")],
                            &[Inline::Text("CarouselProgressType")],
                            &[Inline::Text("CarouselProgressType::Position")],
                            &[Inline::Text(
                                "The position among the slides, or the time left on this slide.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "carouselautoplaytoggle",
                label: "CarouselAutoplayToggle",
                children: &[Inline::Text("CarouselAutoplayToggle")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[&[
                        &[Inline::Text("class")],
                        &[Inline::Text("MaybeProp<String>")],
                        &[],
                        &[
                            Inline::Text(
                                "Optional CSS class for the button. It renders only with ",
                            ),
                            Inline::Code("autoplay"),
                            Inline::Text("."),
                        ],
                    ]],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[&[
                        &[Inline::Text("class")],
                        &[Inline::Text("Option<String>")],
                        &[],
                        &[
                            Inline::Text(
                                "Optional CSS class for the button. It renders only with ",
                            ),
                            Inline::Code("autoplay"),
                            Inline::Text("."),
                        ],
                    ]],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "carouselthumbnails-and-carouselthumbnail",
                label: "CarouselThumbnails and CarouselThumbnail",
                children: &[Inline::Text("CarouselThumbnails and CarouselThumbnail")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Component", "Prop", "Type", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("CarouselThumbnails")],
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[Inline::Text("The thumbnails.")],
                        ],
                        &[
                            &[Inline::Text("CarouselThumbnails")],
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[
                                Inline::Text("Optional CSS class, "),
                                Inline::Code("size-14"),
                                Inline::Text(" by default."),
                            ],
                        ],
                        &[
                            &[Inline::Text("CarouselThumbnails")],
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[
                                Inline::Text("Its name, "),
                                Inline::Code("Go to slide n"),
                                Inline::Text(" by default."),
                            ],
                        ],
                        &[
                            &[Inline::Text("CarouselThumbnail")],
                            &[Inline::Text("index")],
                            &[Inline::Text("usize")],
                            &[Inline::Text("The slide it opens.")],
                        ],
                        &[
                            &[Inline::Text("CarouselThumbnail")],
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[Inline::Text("The thumbnails.")],
                        ],
                        &[
                            &[Inline::Text("CarouselThumbnail")],
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[
                                Inline::Text("Optional CSS class, "),
                                Inline::Code("size-14"),
                                Inline::Text(" by default."),
                            ],
                        ],
                        &[
                            &[Inline::Text("CarouselThumbnail")],
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[
                                Inline::Text("Its name, "),
                                Inline::Code("Go to slide n"),
                                Inline::Text(" by default."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Component", "Prop", "Type", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("CarouselThumbnails")],
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[Inline::Text("The thumbnails.")],
                        ],
                        &[
                            &[Inline::Text("CarouselThumbnails")],
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[
                                Inline::Text("Optional CSS class, "),
                                Inline::Code("size-14"),
                                Inline::Text(" by default."),
                            ],
                        ],
                        &[
                            &[Inline::Text("CarouselThumbnails")],
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("String")],
                            &[
                                Inline::Text("Its name, "),
                                Inline::Code("Go to slide n"),
                                Inline::Text(" by default."),
                            ],
                        ],
                        &[
                            &[Inline::Text("CarouselThumbnail")],
                            &[Inline::Text("index")],
                            &[Inline::Text("usize")],
                            &[Inline::Text("The slide it opens.")],
                        ],
                        &[
                            &[Inline::Text("CarouselThumbnail")],
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[Inline::Text("The thumbnails.")],
                        ],
                        &[
                            &[Inline::Text("CarouselThumbnail")],
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[
                                Inline::Text("Optional CSS class, "),
                                Inline::Code("size-14"),
                                Inline::Text(" by default."),
                            ],
                        ],
                        &[
                            &[Inline::Text("CarouselThumbnail")],
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("Option<String>")],
                            &[
                                Inline::Text("Its name, "),
                                Inline::Code("Go to slide n"),
                                Inline::Text(" by default."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "carouselcontent",
                label: "CarouselContent",
                children: &[Inline::Text("CarouselContent")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text(
                                "The sliding elements or items of the carousel.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for additional styling.")],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Signal<Transition>")],
                            &[Inline::Text(
                                "Transition::Spring(SpringOptions::physical(90.0, 18.0, 1.0))",
                            )],
                            &[Inline::Text(
                                "Optional motion transition for animating slides.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The sliding elements or items of the carousel.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for additional styling.")],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Transition")],
                            &[Inline::Text(
                                "Transition::Spring(SpringOptions::physical(90.0, 18.0, 1.0))",
                            )],
                            &[Inline::Text(
                                "Optional motion transition for animating slides.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "carouselitem",
                label: "CarouselItem",
                children: &[Inline::Text("CarouselItem")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text(
                                "The individual content item within the carousel.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the carousel item.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The individual content item within the carousel.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the carousel item.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "usecarousel",
                label: "use_carousel",
                children: &[Inline::Text("use_carousel")],
            },
            Block::Table {
                titles: &["Return", "Type", "Description"],
                rows: &[
                    &[
                        &[Inline::Text("index")],
                        &[Inline::Text("fn() -> usize")],
                        &[Inline::Text(
                            "The current index of the active carousel item.",
                        )],
                    ],
                    &[
                        &[Inline::Text("set_index")],
                        &[Inline::Text("fn(index: usize)")],
                        &[Inline::Text(
                            "Function to update the index to show a different carousel item.",
                        )],
                    ],
                    &[
                        &[Inline::Text("items_count")],
                        &[Inline::Text("fn() -> usize")],
                        &[Inline::Text("Total number of items in the carousel.")],
                    ],
                    &[
                        &[Inline::Text("last_index")],
                        &[Inline::Text("fn() -> usize")],
                        &[
                            Inline::Text("The last reachable index, lower than the count with "),
                            Inline::Code("slides_per_view"),
                            Inline::Text("."),
                        ],
                    ],
                    &[
                        &[Inline::Text("can_go_next")],
                        &[Inline::Text("fn() -> bool")],
                        &[
                            Inline::Text("Whether "),
                            Inline::Code("next"),
                            Inline::Text(" moves."),
                        ],
                    ],
                    &[
                        &[Inline::Text("can_go_previous")],
                        &[Inline::Text("fn() -> bool")],
                        &[
                            Inline::Text("Whether "),
                            Inline::Code("previous"),
                            Inline::Text(" moves."),
                        ],
                    ],
                    &[
                        &[Inline::Text("next")],
                        &[Inline::Text("fn()")],
                        &[
                            Inline::Text("Goes to the next slide, wrapping with "),
                            Inline::Code("loop"),
                            Inline::Text("."),
                        ],
                    ],
                    &[
                        &[Inline::Text("previous")],
                        &[Inline::Text("fn()")],
                        &[
                            Inline::Text("Goes to the previous slide, wrapping with "),
                            Inline::Code("loop"),
                            Inline::Text("."),
                        ],
                    ],
                    &[
                        &[Inline::Text("autoplay_progress")],
                        &[Inline::Text("fn() -> f64")],
                        &[Inline::Text(
                            "The time spent on the current slide, from 0 to 1.",
                        )],
                    ],
                ],
            },
            Block::Paragraph(&[Inline::Text(
                "This hook provides context values related to the carousel's state, allowing components within the carousel to adjust based on the active item and total items.",
            )]),
        ],
    },
    DocsPage {
        slug: "code-tree-viewer",
        title: "Code Tree Viewer - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "code-tree-viewer",
                label: "Code Tree Viewer",
                children: &[Inline::Text("Code Tree Viewer")],
            },
            Block::Paragraph(&[Inline::Text(
                "A file tree beside a code panel: choose a file and its code appears in place, highlighted, with its name and a copy button above it.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "project",
                    label: "Project",
                    children: &[Inline::Text("Project")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Folders come first and open with a click or the arrow keys. Paths become the tree.",
                )]),
                Block::Preview(Example {
                    name: "code-tree-viewer-project",
                    title: "Code tree viewer project",
                    file: "docs/code_tree_viewer/code_tree_viewer_project.rs",
                    class: "p-4 sm:p-6",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "without-line-numbers",
                    label: "Without line numbers",
                    children: &[Inline::Text("Without line numbers")],
                },
                Block::Paragraph(&[Inline::Text(
                    "A shorter panel for a handful of configuration files.",
                )]),
                Block::Preview(Example {
                    name: "code-tree-viewer-config",
                    title: "Code tree viewer config",
                    file: "docs/code_tree_viewer/code_tree_viewer_config.rs",
                    class: "p-4 sm:p-6",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-code-tree-viewer",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/code_tree_viewer.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "codetreeviewer",
                label: "CodeTreeViewer",
                children: &[Inline::Text("CodeTreeViewer")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("files")],
                            &[Inline::Text("Vec<CodeTreeFile>")],
                            &[],
                            &[Inline::Text("The files to show.")],
                        ],
                        &[
                            &[Inline::Text("default_path")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("The file shown on mount.")],
                        ],
                        &[
                            &[Inline::Text("show_line_numbers")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("true")],
                            &[Inline::Text("Whether each line starts with its number.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes for the frame, such as its height.")],
                        ],
                        &[
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("Signal<String>")],
                            &[Inline::Text("\"Files\"")],
                            &[Inline::Text("The name of the tree.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("files")],
                            &[Inline::Text("Vec<CodeTreeFile>")],
                            &[],
                            &[Inline::Text("The files to show.")],
                        ],
                        &[
                            &[Inline::Text("default_path")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("The file shown on mount.")],
                        ],
                        &[
                            &[Inline::Text("show_line_numbers")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text("Whether each line starts with its number.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes for the frame, such as its height.")],
                        ],
                        &[
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("String")],
                            &[Inline::Text("\"Files\"")],
                            &[Inline::Text("The name of the tree.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "codetreefile",
                label: "CodeTreeFile",
                children: &[Inline::Text("CodeTreeFile")],
            },
            Block::Table {
                titles: &["Field", "Type", "Description"],
                rows: &[
                    &[
                        &[Inline::Text("path")],
                        &[Inline::Text("String")],
                        &[
                            Inline::Text("The file path with "),
                            Inline::Code("/"),
                            Inline::Text(" between folders, such as "),
                            Inline::Code("src/lib/format-day.ts"),
                            Inline::Text("."),
                        ],
                    ],
                    &[
                        &[Inline::Text("code")],
                        &[Inline::Text("String")],
                        &[Inline::Text("The content of the file.")],
                    ],
                    &[
                        &[Inline::Text("language")],
                        &[Inline::Text("Option<String>")],
                        &[
                            Inline::Text("The language of the code, such as "),
                            Inline::Code("rust"),
                            Inline::Text(". By default it comes from the file extension."),
                        ],
                    ],
                ],
            },
            Block::Heading {
                level: 2,
                id: "behaviour",
                label: "Behaviour",
                children: &[Inline::Text("Behaviour")],
            },
            Block::List(&[
                &[Inline::Text(
                    "Highlighting runs in the browser, in light and dark themes at once, so the panel follows the theme without highlighting again. Every file is highlighted once when the viewer mounts, so switching files shows colours at once; until then the code shows plain, at the same size.",
                )],
                &[Inline::Text(
                    "The panel changes its content in place. Only the row you choose and the folder you open respond.",
                )],
                &[Inline::Text(
                    "The tree is a list of buttons: arrows move between rows and open folders, Enter or Space shows a file.",
                )],
            ]),
        ],
    },
    DocsPage {
        slug: "confetti",
        title: "Confetti - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "confetti",
                label: "Confetti",
                children: &[Inline::Text("Confetti")],
            },
            Block::Paragraph(&[Inline::Text(
                "A burst of confetti for a rare moment worth marking: a first release, a finished setup. Pieces fly out from a button or any element, flutter as they fall and fade away. It is drawn on one canvas that exists only while pieces are on screen, with no package.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "button",
                    label: "Button",
                    children: &[Inline::Text("Button")],
                },
                Block::Paragraph(&[
                    Inline::Text("A "),
                    Inline::Code("Button"),
                    Inline::Text(" that throws a burst from its centre when clicked."),
                ]),
                Block::Preview(Example {
                    name: "confetti-button-example",
                    title: "Confetti button example",
                    file: "docs/confetti/confetti_button_example.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "from-a-function",
                    label: "From a function",
                    children: &[Inline::Text("From a function")],
                },
                Block::Paragraph(&[
                    Inline::Text("Tick the last step: "),
                    Inline::Code("confetti()"),
                    Inline::Text(" is called with the list as its origin."),
                ]),
                Block::Preview(Example {
                    name: "confetti-checklist",
                    title: "Confetti checklist",
                    file: "docs/confetti/confetti_checklist.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-confetti",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/confetti.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "confettioptions",
                label: "confetti(options)",
                children: &[Inline::Text("confetti(options)")],
            },
            Block::Paragraph(&[Inline::Text(
                "Throws one burst. Several bursts share the same canvas.",
            )]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Option", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("particle_count")],
                            &[Inline::Text("u32")],
                            &[Inline::Text("60")],
                            &[Inline::Text("How many pieces are thrown.")],
                        ],
                        &[
                            &[Inline::Text("origin")],
                            &[Inline::Text("Option<Element>")],
                            &[Inline::Text("None")],
                            &[
                                Inline::Text("The element whose centre the burst starts from. "),
                                Inline::Code("None"),
                                Inline::Text(" starts it from the middle of the viewport."),
                            ],
                        ],
                        &[
                            &[Inline::Text("angle")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("90.0")],
                            &[Inline::Text(
                                "The launch direction in degrees. 90 is straight up.",
                            )],
                        ],
                        &[
                            &[Inline::Text("spread")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("60.0")],
                            &[Inline::Text("How wide the burst opens, in degrees.")],
                        ],
                        &[
                            &[Inline::Text("velocity")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("32.0")],
                            &[Inline::Text(
                                "The launch speed, in px per frame at 60 frames per second.",
                            )],
                        ],
                        &[
                            &[Inline::Text("decay")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.9")],
                            &[Inline::Text(
                                "How much speed a piece keeps from one frame to the next.",
                            )],
                        ],
                        &[
                            &[Inline::Text("gravity")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text("How fast pieces fall once they slow down.")],
                        ],
                        &[
                            &[Inline::Text("drift")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[Inline::Text("A sideways push, negative to the left.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("3000.0")],
                            &[Inline::Text(
                                "How long a piece lives, in ms, give or take a little.",
                            )],
                        ],
                        &[
                            &[Inline::Text("colors")],
                            &[Inline::Text("&'static [&'static str]")],
                            &[Inline::Text(
                                "&[\"var(--primary)\", \"var(--primary-ink)\", \"var(--muted-foreground)\"]",
                            )],
                            &[
                                Inline::Text("CSS colours. "),
                                Inline::Code("var(--token)"),
                                Inline::Text(" values are read from the theme."),
                            ],
                        ],
                        &[
                            &[Inline::Text("shapes")],
                            &[Inline::Text("&'static [ConfettiShape]")],
                            &[Inline::Text(
                                "&[ConfettiShape::Ribbon, ConfettiShape::Square, ConfettiShape::Circle]",
                            )],
                            &[Inline::Text("The shapes to pick from.")],
                        ],
                        &[
                            &[Inline::Text("scalar")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text("A multiplier on the size of every piece.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Option", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("particle_count")],
                            &[Inline::Text("u32")],
                            &[Inline::Text("60")],
                            &[Inline::Text("How many pieces are thrown.")],
                        ],
                        &[
                            &[Inline::Text("origin")],
                            &[Inline::Text("Option<String>")],
                            &[Inline::Text("None")],
                            &[
                                Inline::Text(
                                    "The selector of the element whose centre the burst starts from. ",
                                ),
                                Inline::Code("None"),
                                Inline::Text(" starts it from the middle of the viewport."),
                            ],
                        ],
                        &[
                            &[Inline::Text("angle")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("90.0")],
                            &[Inline::Text(
                                "The launch direction in degrees. 90 is straight up.",
                            )],
                        ],
                        &[
                            &[Inline::Text("spread")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("60.0")],
                            &[Inline::Text("How wide the burst opens, in degrees.")],
                        ],
                        &[
                            &[Inline::Text("velocity")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("32.0")],
                            &[Inline::Text(
                                "The launch speed, in px per frame at 60 frames per second.",
                            )],
                        ],
                        &[
                            &[Inline::Text("decay")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.9")],
                            &[Inline::Text(
                                "How much speed a piece keeps from one frame to the next.",
                            )],
                        ],
                        &[
                            &[Inline::Text("gravity")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text("How fast pieces fall once they slow down.")],
                        ],
                        &[
                            &[Inline::Text("drift")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[Inline::Text("A sideways push, negative to the left.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("3000.0")],
                            &[Inline::Text(
                                "How long a piece lives, in ms, give or take a little.",
                            )],
                        ],
                        &[
                            &[Inline::Text("colors")],
                            &[Inline::Text("&'static [&'static str]")],
                            &[Inline::Text(
                                "&[\"var(--primary)\", \"var(--primary-ink)\", \"var(--muted-foreground)\"]",
                            )],
                            &[
                                Inline::Text("CSS colours. "),
                                Inline::Code("var(--token)"),
                                Inline::Text(" values are read from the theme."),
                            ],
                        ],
                        &[
                            &[Inline::Text("shapes")],
                            &[Inline::Text("&'static [ConfettiShape]")],
                            &[Inline::Text(
                                "&[ConfettiShape::Ribbon, ConfettiShape::Square, ConfettiShape::Circle]",
                            )],
                            &[Inline::Text("The shapes to pick from.")],
                        ],
                        &[
                            &[Inline::Text("scalar")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text("A multiplier on the size of every piece.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "confettibutton",
                label: "ConfettiButton",
                children: &[Inline::Text("ConfettiButton")],
            },
            Block::Paragraph(&[
                Inline::Text("Our "),
                Inline::Code("Button"),
                Inline::Text(", with every prop it takes, plus:"),
            ]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("options")],
                            &[Inline::Text("ConfettiOptions")],
                            &[],
                            &[Inline::Text(
                                "Options for the burst. The origin is the button unless you set one.",
                            )],
                        ],
                        &[
                            &[Inline::Text("variant")],
                            &[Inline::Text("Signal<ButtonVariant>")],
                            &[],
                            &[Inline::Text("How the button is drawn.")],
                        ],
                        &[
                            &[Inline::Text("size")],
                            &[Inline::Text("Signal<ButtonSize>")],
                            &[],
                            &[Inline::Text("How large the button is.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes for the button.")],
                        ],
                        &[
                            &[Inline::Text("disabled")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Whether the button ignores the user.")],
                        ],
                        &[
                            &[Inline::Text("on_click")],
                            &[Inline::Text("Option<Callback<MouseEvent>>")],
                            &[],
                            &[Inline::Text("Runs before the burst is thrown.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("What the button shows.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("options")],
                            &[Inline::Text("ConfettiOptions")],
                            &[],
                            &[Inline::Text(
                                "Options for the burst. The origin is the button unless you set one.",
                            )],
                        ],
                        &[
                            &[Inline::Text("variant")],
                            &[Inline::Text("ButtonVariant")],
                            &[],
                            &[Inline::Text("How the button is drawn.")],
                        ],
                        &[
                            &[Inline::Text("size")],
                            &[Inline::Text("ButtonSize")],
                            &[],
                            &[Inline::Text("How large the button is.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes for the button.")],
                        ],
                        &[
                            &[Inline::Text("disabled")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Whether the button ignores the user.")],
                        ],
                        &[
                            &[Inline::Text("onclick")],
                            &[Inline::Text("Option<EventHandler<MouseEvent>>")],
                            &[],
                            &[Inline::Text("Runs before the burst is thrown.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("What the button shows.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::List(&[
                &[Inline::Text(
                    "The canvas is hidden from assistive technology and never catches a click. Say what happened in text as well, as the checklist does with its count.",
                )],
                &[Inline::Text(
                    "Pieces turn and flip as they fall, then fade during the last third of their life.",
                )],
                &[Inline::Text(
                    "With reduced motion nothing flies: a few pieces appear around the origin and fade in and out in place, in under a second.",
                )],
                &[Inline::Text(
                    "Keep confetti for moments that happen once or rarely. An action repeated every day should not celebrate.",
                )],
            ]),
        ],
    },
    DocsPage {
        slug: "cursor",
        title: "Cursor - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "cursor",
                label: "Cursor",
                children: &[Inline::Text("Cursor")],
            },
            Block::Paragraph(&[Inline::Text(
                "A custom cursor component with optional spring animations. It can be globally applied to the page or attached specifically to a parent element.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "cursor-with-image-and-spring",
                    label: "Cursor with image and spring",
                    children: &[Inline::Text("Cursor with image and spring")],
                },
                Block::Preview(Example {
                    name: "cursor-1",
                    title: "Cursor 1",
                    file: "docs/cursor/cursor_1.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "cursor-with-custom-component",
                    label: "Cursor with custom component",
                    children: &[Inline::Text("Cursor with custom component")],
                },
                Block::Preview(Example {
                    name: "cursor-2",
                    title: "Cursor 2",
                    file: "docs/cursor/cursor_2.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "cursor-with-image-and-spring",
                    label: "Cursor with image and spring",
                    children: &[Inline::Text("Cursor with image and spring")],
                },
                Block::Preview(Example {
                    name: "cursor-3",
                    title: "Cursor 3",
                    file: "docs/cursor/cursor_3.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-cursor",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/cursor.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("ChildrenFn")],
                            &[],
                            &[Inline::Text(
                                "Children to be rendered within the custom cursor. Mandatory.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the custom cursor container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("spring_config")],
                            &[Inline::Text("SpringOptions")],
                            &[Inline::Text(
                                "SpringOptions { duration: Some(0.0), ..SpringOptions::NONE }",
                            )],
                            &[Inline::Text(
                                "Configuration for the spring physics used in the cursor's movement.",
                            )],
                        ],
                        &[
                            &[Inline::Text("attach_to_parent")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[
                                Inline::Text("If "),
                                Inline::Code("true"),
                                Inline::Text(
                                    ", the cursor will only be visible when hovering over its parent component.",
                                ),
                            ],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Option<Transition>")],
                            &[],
                            &[Inline::Text("Transition settings for animation effects.")],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("Option<CursorVariants>")],
                            &[],
                            &[Inline::Text(
                                "Variants for controlling the animation states with specific properties for initial, animate, and exit states.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_position_change")],
                            &[Inline::Text("Option<Callback<(f64, f64)>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function that is called when the cursor position changes.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "Children to be rendered within the custom cursor. Mandatory.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the custom cursor container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("spring_config")],
                            &[Inline::Text("SpringOptions")],
                            &[Inline::Text(
                                "SpringOptions { duration: Some(0.0), ..SpringOptions::NONE }",
                            )],
                            &[Inline::Text(
                                "Configuration for the spring physics used in the cursor's movement.",
                            )],
                        ],
                        &[
                            &[Inline::Text("attach_to_parent")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[
                                Inline::Text("If "),
                                Inline::Code("true"),
                                Inline::Text(
                                    ", the cursor will only be visible when hovering over its parent component.",
                                ),
                            ],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Option<Transition>")],
                            &[],
                            &[Inline::Text("Transition settings for animation effects.")],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("Option<CursorVariants>")],
                            &[],
                            &[Inline::Text(
                                "Variants for controlling the animation states with specific properties for initial, animate, and exit states.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_position_change")],
                            &[Inline::Text("Option<EventHandler<(f64, f64)>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function that is called when the cursor position changes.",
                            )],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "dialog",
        title: "Dialog - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "dialog",
                label: "Dialog",
                children: &[Inline::Text("Dialog")],
            },
            Block::Paragraph(&[Inline::Text(
                "A window overlaid on either the primary window or another dialog window, rendering the content underneath inert. Customize the dialog with variants and transition.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "basic-dialog",
                    label: "Basic Dialog",
                    children: &[Inline::Text("Basic Dialog")],
                },
                Block::Preview(Example {
                    name: "dialog-basic",
                    title: "Dialog basic",
                    file: "docs/dialog/dialog_basic.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "controlled-dialog",
                    label: "Controlled Dialog",
                    children: &[Inline::Text("Controlled Dialog")],
                },
                Block::Paragraph(&[
                    Inline::Text("You can control the open state of the dialog using the "),
                    Inline::Code("open"),
                    Inline::Text(" and "),
                    Inline::Code("on_open_change"),
                    Inline::Text(" props."),
                ]),
                Block::Preview(Example {
                    name: "dialog-controlled",
                    title: "Dialog controlled",
                    file: "docs/dialog/dialog_controlled.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "dialog-with-custom-variants-and-transition",
                    label: "Dialog with custom variants and transition",
                    children: &[Inline::Text("Dialog with custom variants and transition")],
                },
                Block::Preview(Example {
                    name: "dialog-custom-variants-transtion",
                    title: "Dialog custom variants transtion",
                    file: "docs/dialog/dialog_custom_variants_transtion.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "dialog-with-custom-exit-animation",
                    label: "Dialog with custom exit animation",
                    children: &[Inline::Text("Dialog with custom exit animation")],
                },
                Block::Paragraph(&[
                    Inline::Text("You can customize the exit animation by providing a custom "),
                    Inline::Code("exit"),
                    Inline::Text(" variant."),
                ]),
                Block::Preview(Example {
                    name: "dialog-custom-exit",
                    title: "Dialog custom exit",
                    file: "docs/dialog/dialog_custom_exit.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "dialog-with-custom-backdrop",
                    label: "Dialog with custom backdrop",
                    children: &[Inline::Text("Dialog with custom backdrop")],
                },
                Block::Paragraph(&[
                    Inline::Text("You can customize the backdrop using the "),
                    Inline::Code("backdrop:"),
                    Inline::Text(" prefix on "),
                    Inline::Code("DialogContent"),
                    Inline::Text(", e.g., "),
                    Inline::Code("backdrop:bg-white/20"),
                    Inline::Text("."),
                ]),
                Block::Preview(Example {
                    name: "dialog-custom-backdrop",
                    title: "Dialog custom backdrop",
                    file: "docs/dialog/dialog_custom_backdrop.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-dialog",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/dialog.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "dialog",
                label: "Dialog",
                children: &[Inline::Text("Dialog")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("Signal<DialogVariants>")],
                            &[],
                            &[Inline::Text(
                                "Variants for controlling the animation states with specific properties for initial, animate, and exit states.",
                            )],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Signal<Transition>")],
                            &[Inline::Text("Transition::tween(0.2, EASE_OUT)")],
                            &[Inline::Text("Transition settings for animation effects.")],
                        ],
                        &[
                            &[Inline::Text("default_open")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[
                                Inline::Text("If "),
                                Inline::Code("true"),
                                Inline::Text(", the dialog will be open by default."),
                            ],
                        ],
                        &[
                            &[Inline::Text("on_open_change")],
                            &[Inline::Text("Option<Callback<bool>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function that is called when the dialog's open state changes.",
                            )],
                        ],
                        &[
                            &[Inline::Text("open")],
                            &[Inline::Text("MaybeProp<bool>")],
                            &[],
                            &[Inline::Text("Controlled open state of the dialog.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("Children to be rendered within the dialog.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("DialogVariants")],
                            &[],
                            &[Inline::Text(
                                "Variants for controlling the animation states with specific properties for initial, animate, and exit states.",
                            )],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Transition")],
                            &[Inline::Text("Transition::tween(0.2, EASE_OUT)")],
                            &[Inline::Text("Transition settings for animation effects.")],
                        ],
                        &[
                            &[Inline::Text("default_open")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[
                                Inline::Text("If "),
                                Inline::Code("true"),
                                Inline::Text(", the dialog will be open by default."),
                            ],
                        ],
                        &[
                            &[Inline::Text("on_open_change")],
                            &[Inline::Text("Option<EventHandler<bool>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function that is called when the dialog's open state changes.",
                            )],
                        ],
                        &[
                            &[Inline::Text("open")],
                            &[Inline::Text("Option<bool>")],
                            &[],
                            &[Inline::Text("Controlled open state of the dialog.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("Children to be rendered within the dialog.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "dialogtrigger",
                label: "DialogTrigger",
                children: &[Inline::Text("DialogTrigger")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the trigger button.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text(
                                "The content to be rendered inside the trigger button.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the trigger button.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The content to be rendered inside the trigger button.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "dialogcontent",
                label: "DialogContent",
                children: &[Inline::Text("DialogContent")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the dialog content.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("ChildrenFn")],
                            &[],
                            &[Inline::Text(
                                "The content to be rendered inside the dialog.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the dialog content.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The content to be rendered inside the dialog.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "dialogheader",
                label: "DialogHeader",
                children: &[Inline::Text("DialogHeader")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the dialog header.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text(
                                "The content to be rendered inside the dialog header.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the dialog header.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The content to be rendered inside the dialog header.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "dialogtitle",
                label: "DialogTitle",
                children: &[Inline::Text("DialogTitle")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the dialog title.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text(
                                "The title content to be rendered inside the dialog.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the dialog title.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The title content to be rendered inside the dialog.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "dialogdescription",
                label: "DialogDescription",
                children: &[Inline::Text("DialogDescription")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the dialog description.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text(
                                "The description content to be rendered inside the dialog.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the dialog description.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The description content to be rendered inside the dialog.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "dialogclose",
                label: "DialogClose",
                children: &[Inline::Text("DialogClose")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the close button.",
                            )],
                        ],
                        &[
                            &[Inline::Text("disabled")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("false")],
                            &[
                                Inline::Text("If "),
                                Inline::Code("true"),
                                Inline::Text(", the close button will be disabled."),
                            ],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Option<Children>")],
                            &[],
                            &[Inline::Text(
                                "Optional content to be rendered inside the close button. If not provided, a default close icon will be used.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the close button.",
                            )],
                        ],
                        &[
                            &[Inline::Text("disabled")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[
                                Inline::Text("If "),
                                Inline::Code("true"),
                                Inline::Text(", the close button will be disabled."),
                            ],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Option<Element>")],
                            &[],
                            &[Inline::Text(
                                "Optional content to be rendered inside the close button. If not provided, a default close icon will be used.",
                            )],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "directional-drawer",
        title: "Directional Drawer - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "directional-drawer",
                label: "Directional Drawer",
                children: &[Inline::Text("Directional Drawer")],
            },
            Block::Paragraph(&[Inline::Text(
                "A drawer from any of the four sides that you can drag shut: it follows the pointer, closes on a flick and resists being pulled the wrong way.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "any-side",
                    label: "Any side",
                    children: &[Inline::Text("Any side")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Open the drawer from each edge, then drag it back toward that edge.",
                )]),
                Block::Preview(Example {
                    name: "directional-drawer-sides",
                    title: "Directional drawer sides",
                    file: "docs/directional_drawer/directional_drawer_sides.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "share-sheet",
                    label: "Share sheet",
                    children: &[Inline::Text("Share sheet")],
                },
                Block::Paragraph(&[Inline::Text(
                    "A bottom drawer whose rows close it when chosen.",
                )]),
                Block::Preview(Example {
                    name: "directional-drawer-share",
                    title: "Directional drawer share",
                    file: "docs/directional_drawer/directional_drawer_share.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "filters-panel",
                    label: "Filters panel",
                    children: &[Inline::Text("Filters panel")],
                },
                Block::Paragraph(&[Inline::Text(
                    "A right drawer with form controls. A drag that starts on a control is left to the control.",
                )]),
                Block::Preview(Example {
                    name: "directional-drawer-filters",
                    title: "Directional drawer filters",
                    file: "docs/directional_drawer/directional_drawer_filters.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-directional-drawer",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/directional_drawer.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "directionaldrawer",
                label: "DirectionalDrawer",
                children: &[Inline::Text("DirectionalDrawer")],
            },
            Block::Paragraph(&[Inline::Text(
                "The root. Open state can be controlled or left to the component.",
            )]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("open")],
                            &[Inline::Text("MaybeProp<bool>")],
                            &[],
                            &[Inline::Text("The open state, when you control it.")],
                        ],
                        &[
                            &[Inline::Text("default_open")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text("The open state on mount, when you do not.")],
                        ],
                        &[
                            &[Inline::Text("on_open_change")],
                            &[Inline::Text("Option<Callback<bool>>")],
                            &[],
                            &[Inline::Text("Called when the drawer opens or closes.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("The trigger and the content.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("open")],
                            &[Inline::Text("Option<bool>")],
                            &[],
                            &[Inline::Text("The open state, when you control it.")],
                        ],
                        &[
                            &[Inline::Text("default_open")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text("The open state on mount, when you do not.")],
                        ],
                        &[
                            &[Inline::Text("on_open_change")],
                            &[Inline::Text("Option<EventHandler<bool>>")],
                            &[],
                            &[Inline::Text("Called when the drawer opens or closes.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The trigger and the content.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "directionaldrawercontent",
                label: "DirectionalDrawerContent",
                children: &[Inline::Text("DirectionalDrawerContent")],
            },
            Block::Paragraph(&[Inline::Text("The panel.")]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("side")],
                            &[Inline::Text("Signal<DrawerSide>")],
                            &[],
                            &[Inline::Text(
                                "The edge the drawer opens from and returns to.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes for the panel.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("ChildrenFn")],
                            &[],
                            &[],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("side")],
                            &[Inline::Text("DrawerSide")],
                            &[],
                            &[Inline::Text(
                                "The edge the drawer opens from and returns to.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes for the panel.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "parts",
                label: "Parts",
                children: &[Inline::Text("Parts")],
            },
            Block::Paragraph(&[
                Inline::Code("DirectionalDrawerTrigger"),
                Inline::Text(", "),
                Inline::Code("DirectionalDrawerClose"),
                Inline::Text(", "),
                Inline::Code("DirectionalDrawerHeader"),
                Inline::Text(", "),
                Inline::Code("DirectionalDrawerTitle"),
                Inline::Text(", "),
                Inline::Code("DirectionalDrawerDescription"),
                Inline::Text(" and "),
                Inline::Code("DirectionalDrawerFooter"),
                Inline::Text(" are the sheet parts under drawer names."),
            ]),
            Block::Heading {
                level: 2,
                id: "behaviour",
                label: "Behaviour",
                children: &[Inline::Text("Behaviour")],
            },
            Block::List(&[
                &[Inline::Text(
                    "The panel follows the pointer one to one toward its edge. Pulled the other way, it moves less and less and stops near 28px.",
                )],
                &[Inline::Text(
                    "On release, it closes when the pointer was moving toward the edge faster than 0.11px per millisecond, or when it travelled more than 35% of its size without being pulled back. Otherwise it springs back with the drawer curve.",
                )],
                &[Inline::Text(
                    "The drag starts after 6px along the drawer's axis, keeps the pointer captured until release, and ignores a second finger.",
                )],
                &[
                    Inline::Text(
                        "A drag never starts on a button, a link, a field or anything marked ",
                    ),
                    Inline::Code("data-drawer-no-drag"),
                    Inline::Text(
                        ". On touch screens, side drawers keep vertical scrolling; for long content in a top or bottom drawer, put it in its own scroll area with ",
                    ),
                    Inline::Code("overflow-y-auto touch-pan-y"),
                    Inline::Text(" and "),
                    Inline::Code("data-drawer-no-drag"),
                    Inline::Text("."),
                ],
                &[Inline::Text(
                    "Focus moves into the drawer, stays there, and returns to the trigger. Escape closes it and the page behind does not scroll. This comes from the dialog under the sheet.",
                )],
                &[Inline::Text(
                    "With reduced motion, the drawer appears and leaves without sliding and does not spring back.",
                )],
            ]),
        ],
    },
    DocsPage {
        slug: "disclosure",
        title: "Disclosure - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "disclosure",
                label: "Disclosure",
                children: &[Inline::Text("Disclosure")],
            },
            Block::Paragraph(&[Inline::Text(
                "The Disclosure component allows users to toggle the visibility of content, either collapsed or expanded.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "basic-disclosure",
                    label: "Basic Disclosure",
                    children: &[Inline::Text("Basic Disclosure")],
                },
                Block::Preview(Example {
                    name: "disclosure-basic",
                    title: "Disclosure basic",
                    file: "docs/disclosure/disclosure_basic.rs",
                    class: "min-h-0 py-24 lg:px-32 px-8",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "disclosure-with-custom-animation",
                    label: "Disclosure with custom animation",
                    children: &[Inline::Text("Disclosure with custom animation")],
                },
                Block::Paragraph(&[
                    Inline::Text("Image from "),
                    Inline::Link {
                        href: "https://www.instagram.com/p/Crvt1j8tybi/?img_index=6",
                        children: &[Inline::Text("Les others studio")],
                    },
                ]),
                Block::Preview(Example {
                    name: "disclosure-card",
                    title: "Disclosure card",
                    file: "docs/disclosure/disclosure_card.rs",
                    class: "min-h-0 py-24 lg:px-32 px-8",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-disclosure",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/disclosure.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "disclosure",
                label: "Disclosure",
                children: &[Inline::Text("Disclosure")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("open")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Controls the visibility of the content.")],
                        ],
                        &[
                            &[Inline::Text("on_open_change")],
                            &[Inline::Text("Option<Callback<bool>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function to handle changes in the open state.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Additional CSS classes for the container.")],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("Signal<DisclosureVariants>")],
                            &[],
                            &[Inline::Text(
                                "Custom animation variants for expanded and collapsed states.",
                            )],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Signal<Transition>")],
                            &[Inline::Text(
                                "Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0))",
                            )],
                            &[Inline::Text(
                                "Custom transition settings for the motion animations.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[
                                Inline::Text("The content to be toggled, typically includes "),
                                Inline::Code("DisclosureTrigger"),
                                Inline::Text(" and "),
                                Inline::Code("DisclosureContent"),
                                Inline::Text("."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("open")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Controls the visibility of the content.")],
                        ],
                        &[
                            &[Inline::Text("on_open_change")],
                            &[Inline::Text("Option<EventHandler<bool>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function to handle changes in the open state.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Additional CSS classes for the container.")],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("DisclosureVariants")],
                            &[],
                            &[Inline::Text(
                                "Custom animation variants for expanded and collapsed states.",
                            )],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Transition")],
                            &[Inline::Text(
                                "Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0))",
                            )],
                            &[Inline::Text(
                                "Custom transition settings for the motion animations.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[
                                Inline::Text("The content to be toggled, typically includes "),
                                Inline::Code("DisclosureTrigger"),
                                Inline::Text(" and "),
                                Inline::Code("DisclosureContent"),
                                Inline::Text("."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "disclosuretrigger",
                label: "DisclosureTrigger",
                children: &[Inline::Text("DisclosureTrigger")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Additional CSS classes for the trigger element.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_click")],
                            &[Inline::Text("Option<Callback<ev::MouseEvent>>")],
                            &[],
                            &[
                                Inline::Text(
                                    "Runs on a click in place of the toggle, for a disclosure whose caller changes ",
                                ),
                                Inline::Code("open"),
                                Inline::Text(" itself."),
                            ],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text(
                                "The trigger element that will toggle the disclosure.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Additional CSS classes for the trigger element.",
                            )],
                        ],
                        &[
                            &[Inline::Text("onclick")],
                            &[Inline::Text("Option<EventHandler<MouseEvent>>")],
                            &[],
                            &[
                                Inline::Text(
                                    "Runs on a click in place of the toggle, for a disclosure whose caller changes ",
                                ),
                                Inline::Code("open"),
                                Inline::Text(" itself."),
                            ],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The trigger element that will toggle the disclosure.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "disclosurecontent",
                label: "DisclosureContent",
                children: &[Inline::Text("DisclosureContent")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Additional CSS classes for the content container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("ChildrenFn")],
                            &[],
                            &[Inline::Text(
                                "The content that will be shown or hidden by the disclosure.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Additional CSS classes for the content container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The content that will be shown or hidden by the disclosure.",
                            )],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "dock",
        title: "Dock - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "dock",
                label: "Dock",
                children: &[Inline::Text("Dock")],
            },
            Block::Paragraph(&[Inline::Text(
                "A versatile UI element that provides a flexible and customizable way to organize and display menu items within your application.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "apple-style-dock",
                    label: "Apple style dock",
                    children: &[Inline::Text("Apple style dock")],
                },
                Block::Preview(Example {
                    name: "apple-style-dock",
                    title: "Apple style dock",
                    file: "docs/dock/apple_style_dock.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "links-in-two-groups",
                    label: "Links in two groups",
                    children: &[Inline::Text("Links in two groups")],
                },
                Block::Paragraph(&[
                    Inline::Text("Items with "),
                    Inline::Code("href"),
                    Inline::Text(" render as links. A "),
                    Inline::Code("DockSeparator"),
                    Inline::Text(" splits the places from the tools, and "),
                    Inline::Code("item_size"),
                    Inline::Text(" with "),
                    Inline::Code("magnification"),
                    Inline::Text(" sets a smaller dock."),
                ]),
                Block::Preview(Example {
                    name: "dock-links",
                    title: "Dock links",
                    file: "docs/dock/dock_links.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-dock",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/dock.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "dock",
                label: "Dock",
                children: &[Inline::Text("Dock")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("distance")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("150.0")],
                            &[Inline::Text(
                                "The distance from the center of a dock item at which the magnification animation starts.",
                            )],
                        ],
                        &[
                            &[Inline::Text("panel_height")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("64.0")],
                            &[Inline::Text("The height of the panel at rest, in pixels.")],
                        ],
                        &[
                            &[Inline::Text("magnification")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("80.0")],
                            &[Inline::Text(
                                "The width of the item under the pointer, in pixels.",
                            )],
                        ],
                        &[
                            &[Inline::Text("item_size")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("40.0")],
                            &[Inline::Text(
                                "The width of an item away from the pointer, in pixels.",
                            )],
                        ],
                        &[
                            &[Inline::Text("disable_magnification")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[
                                Inline::Text("Keeps every item at "),
                                Inline::Code("item_size"),
                                Inline::Text(". Labels still appear."),
                            ],
                        ],
                        &[
                            &[Inline::Text("spring")],
                            &[Inline::Text("DockSpring")],
                            &[],
                            &[Inline::Text("Spring options for animation effects.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("The child elements to be animated.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("distance")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("150.0")],
                            &[Inline::Text(
                                "The distance from the center of a dock item at which the magnification animation starts.",
                            )],
                        ],
                        &[
                            &[Inline::Text("panel_height")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("64.0")],
                            &[Inline::Text("The height of the panel at rest, in pixels.")],
                        ],
                        &[
                            &[Inline::Text("magnification")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("80.0")],
                            &[Inline::Text(
                                "The width of the item under the pointer, in pixels.",
                            )],
                        ],
                        &[
                            &[Inline::Text("item_size")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("40.0")],
                            &[Inline::Text(
                                "The width of an item away from the pointer, in pixels.",
                            )],
                        ],
                        &[
                            &[Inline::Text("disable_magnification")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[
                                Inline::Text("Keeps every item at "),
                                Inline::Code("item_size"),
                                Inline::Text(". Labels still appear."),
                            ],
                        ],
                        &[
                            &[Inline::Text("spring")],
                            &[Inline::Text("DockSpring")],
                            &[],
                            &[Inline::Text("Spring options for animation effects.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The child elements to be animated.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "dockitem",
                label: "DockItem",
                children: &[Inline::Text("DockItem")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("href")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Renders the item as a link to this address.")],
                        ],
                        &[
                            &[Inline::Text("on_click")],
                            &[Inline::Text("Option<Callback<()>>")],
                            &[],
                            &[Inline::Text(
                                "Called when the item is clicked, or activated with Enter or Space.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("DockLabel and DockIcon")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("href")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Renders the item as a link to this address.")],
                        ],
                        &[
                            &[Inline::Text("onclick")],
                            &[Inline::Text("Option<EventHandler<()>>")],
                            &[],
                            &[Inline::Text(
                                "Runs when the item is clicked, or pressed with Enter or Space.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("DockLabel and DockIcon")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "docklabel",
                label: "DockLabel",
                children: &[Inline::Text("DockLabel")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("ChildrenFn")],
                            &[],
                            &[Inline::Text(
                                "Content of the label, typically a string or formatted text.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "Content of the label, typically a string or formatted text.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "dockicon",
                label: "DockIcon",
                children: &[Inline::Text("DockIcon")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("Icon")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("Icon")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "dockseparator",
                label: "DockSeparator",
                children: &[Inline::Text("DockSeparator")],
            },
            Block::Paragraph(&[Inline::Text(
                "A vertical hairline between two groups of items.",
            )]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[&[
                        &[Inline::Text("class")],
                        &[Inline::Text("MaybeProp<String>")],
                        &[],
                        &[Inline::Text(
                            "Classes for the line, for example its height and alignment.",
                        )],
                    ]],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[&[
                        &[Inline::Text("class")],
                        &[Inline::Text("Option<String>")],
                        &[],
                        &[Inline::Text(
                            "Classes for the line, for example its height and alignment.",
                        )],
                    ]],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility",
                label: "Accessibility",
                children: &[Inline::Text("Accessibility")],
            },
            Block::List(&[
                &[
                    Inline::Text("The text of "),
                    Inline::Code("DockLabel"),
                    Inline::Text(
                        " names its item for screen readers even while the label is hidden, so every icon has a name.",
                    ),
                ],
                &[
                    Inline::Text("An item without "),
                    Inline::Code("href"),
                    Inline::Text(
                        " is a button: it takes focus, and Enter or Space activates it. Focus shows its label.",
                    ),
                ],
                &[Inline::Text(
                    "The magnification follows the mouse only. With reduced motion, items resize without the spring.",
                )],
            ]),
            Block::Heading {
                level: 2,
                id: "credits",
                label: "Credits",
                children: &[Inline::Text("Credits")],
            },
            Block::Paragraph(&[
                Inline::Text("Created by "),
                Inline::Link {
                    href: "https://github.com/kashyap20",
                    children: &[Inline::Text("@kashyap20")],
                },
                Inline::Text("."),
            ]),
        ],
    },
    DocsPage {
        slug: "dotted-map",
        title: "Dotted Map - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "dotted-map",
                label: "Dotted Map",
                children: &[Inline::Text("Dotted Map")],
            },
            Block::Paragraph(&[Inline::Text(
                "A world map made of dots, with markers placed by latitude and longitude. The grid is generated once ahead of time, so the map renders without any work in the browser and without a mapping package.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "offices-with-labels",
                    label: "Offices with labels",
                    children: &[Inline::Text("Offices with labels")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Markers with a label and a slow pulse, staggered so they do not beat together.",
                )]),
                Block::Preview(Example {
                    name: "dotted-map-offices",
                    title: "Dotted map offices",
                    file: "docs/dotted_map/dotted_map_offices.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "inside-a-card",
                    label: "Inside a card",
                    children: &[Inline::Text("Inside a card")],
                },
                Block::Paragraph(&[
                    Inline::Text(
                        "A smaller map with lighter dots. Only two markers pulse, the ones that set ",
                    ),
                    Inline::Code("pulse"),
                    Inline::Text(" themselves."),
                ]),
                Block::Preview(Example {
                    name: "dotted-map-card",
                    title: "Dotted map card",
                    file: "docs/dotted_map/dotted_map_card.rs",
                    class: "p-4 sm:p-6",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-dotted-map",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-component-into-your-project",
                        label: "Copy and paste the component into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the component into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/dotted_map.rs",
                    },
                    Block::Step {
                        id: "copy-the-dot-grid-next-to-it-as-dotted_map_pointsrs",
                        label: "Copy the dot grid next to it, as dotted_map_points.rs.",
                        children: &[Inline::Text(
                            "Copy the dot grid next to it, as dotted_map_points.rs.",
                        )],
                    },
                    Block::Source {
                        file: "core/dotted_map_points.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "dottedmap",
                label: "DottedMap",
                children: &[Inline::Text("DottedMap")],
            },
            Block::Paragraph(&[Inline::Text(
                "Renders an SVG that fills the width of its container, with labels laid over it in HTML so they keep their size.",
            )]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("markers")],
                            &[Inline::Text("Signal<Vec<DottedMapMarker>>")],
                            &[],
                            &[Inline::Text("Points in the primary colour.")],
                        ],
                        &[
                            &[Inline::Text("pulse")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("false")],
                            &[
                                Inline::Text("Whether markers pulse. A marker's own "),
                                Inline::Code("pulse"),
                                Inline::Text(" wins over this one."),
                            ],
                        ],
                        &[
                            &[Inline::Text("dot_size")],
                            &[Inline::Text("Signal<f64>")],
                            &[Inline::Text("0.5")],
                            &[Inline::Text(
                                "The diameter of a land dot, in grid units. Dots sit one unit apart.",
                            )],
                        ],
                        &[
                            &[Inline::Text("marker_size")],
                            &[Inline::Text("Signal<f64>")],
                            &[Inline::Text("1.1")],
                            &[Inline::Text("The diameter of a marker, in grid units.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes for the wrapper.")],
                        ],
                        &[
                            &[Inline::Text("dot_class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text("Classes for the land dots, which take "),
                                Inline::Code("text-foreground/20"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("label")],
                            &[Inline::Text("Signal<String>")],
                            &[Inline::Text("\"World map\"")],
                            &[Inline::Text("The accessible name of the map.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("markers")],
                            &[Inline::Text("Vec<DottedMapMarker>")],
                            &[],
                            &[Inline::Text("Points in the primary colour.")],
                        ],
                        &[
                            &[Inline::Text("pulse")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[
                                Inline::Text("Whether markers pulse. A marker's own "),
                                Inline::Code("pulse"),
                                Inline::Text(" wins over this one."),
                            ],
                        ],
                        &[
                            &[Inline::Text("dot_size")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.5")],
                            &[Inline::Text(
                                "The diameter of a land dot, in grid units. Dots sit one unit apart.",
                            )],
                        ],
                        &[
                            &[Inline::Text("marker_size")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.1")],
                            &[Inline::Text("The diameter of a marker, in grid units.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes for the wrapper.")],
                        ],
                        &[
                            &[Inline::Text("dot_class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text("Classes for the land dots, which take "),
                                Inline::Code("text-foreground/20"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("label")],
                            &[Inline::Text("String")],
                            &[Inline::Text("\"World map\"")],
                            &[Inline::Text("The accessible name of the map.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "the-dot-grid",
                label: "The dot grid",
                children: &[Inline::Text("The dot grid")],
            },
            Block::Paragraph(&[
                Inline::Code("src/components/core/dotted_map_points.rs"),
                Inline::Text(
                    " holds the grid that the React edition of ndekoui generates with the ",
                ),
                Inline::Link {
                    href: "https://github.com/NTag/dotted-map",
                    children: &[Inline::Text("dotted-map")],
                },
                Inline::Text(
                    " package. It keeps 40 rows of an equirectangular projection from latitude -56 to 80, and stores each row as runs of dots in one SVG path of about 3 KB.",
                ),
            ]),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::List(&[
                &[Inline::Text(
                    "The map is an image with a name. Labels are plain text, so screen readers read them after the map.",
                )],
                &[Inline::Text(
                    "The pulse is a ring that grows and fades every 2.4 seconds. With reduced motion the ring is not drawn and the markers stay still.",
                )],
            ]),
            Block::Heading {
                level: 2,
                id: "credits",
                label: "Credits",
                children: &[Inline::Text("Credits")],
            },
            Block::Paragraph(&[
                Inline::Text("The grid comes from "),
                Inline::Link {
                    href: "https://github.com/NTag/dotted-map",
                    children: &[Inline::Text("dotted-map")],
                },
                Inline::Text(" by NTag (MIT)."),
            ]),
        ],
    },
    DocsPage {
        slug: "globe",
        title: "Globe - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "globe",
                label: "Globe",
                children: &[Inline::Text("Globe")],
            },
            Block::Paragraph(&[
                Inline::Text("A dotted globe drawn with WebGL, as "),
                Inline::Link {
                    href: "https://github.com/shuding/cobe",
                    children: &[Inline::Text("cobe")],
                },
                Inline::Text(
                    " draws it, and coloured from the theme tokens. It turns slowly on its own, follows a drag and keeps its momentum when released, and can glide to a location you pass in.",
                ),
            ]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "cities-and-routes",
                    label: "Cities and routes",
                    children: &[Inline::Text("Cities and routes")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Markers in the primary colour, with arcs between some of them. Drag the globe, or focus it and use the arrow keys.",
                )]),
                Block::Preview(Example {
                    name: "globe-cities",
                    title: "Globe cities",
                    file: "docs/globe/globe_cities.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "glide-to-a-city",
                    label: "Glide to a city",
                    children: &[Inline::Text("Glide to a city")],
                },
                Block::Paragraph(&[Inline::Text(
                    "The globe turns to the chosen city and holds it there. Press the chosen city again and it goes back to turning on its own.",
                )]),
                Block::Preview(Example {
                    name: "globe-focus",
                    title: "Globe focus",
                    file: "docs/globe/globe_focus.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-globe",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "add-the-crates-the-file-imports-to-your-cargotoml",
                        label: "Add the crates the file imports to your Cargo.toml.",
                        children: &[Inline::Text(
                            "Add the crates the file imports to your Cargo.toml.",
                        )],
                    },
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/globe.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "globe",
                label: "Globe",
                children: &[Inline::Text("Globe")],
            },
            Block::Paragraph(&[
                Inline::Text(
                    "Renders a square that fills the width of its container, up to 600px. The colours come from ",
                ),
                Inline::Code("--background"),
                Inline::Text(", "),
                Inline::Code("--foreground"),
                Inline::Text(", "),
                Inline::Code("--card"),
                Inline::Text(" and "),
                Inline::Code("--primary"),
                Inline::Text(", and follow the theme when it changes."),
            ]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("markers")],
                            &[Inline::Text("Signal<Vec<GlobeMarker>>")],
                            &[],
                            &[
                                Inline::Text("Points in the primary colour, each a "),
                                Inline::Code("GlobeMarker"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("arcs")],
                            &[Inline::Text("Signal<Vec<GlobeArc>>")],
                            &[],
                            &[
                                Inline::Text("Curved routes between two locations, each a "),
                                Inline::Code("GlobeArc"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("focus")],
                            &[Inline::Text("Signal<Option<GlobeLocation>>")],
                            &[],
                            &[
                                Inline::Text("A location to glide to and hold. "),
                                Inline::Code("None"),
                                Inline::Text(" lets the globe turn on its own again."),
                            ],
                        ],
                        &[
                            &[Inline::Text("auto_rotate")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Whether the globe turns on its own when nobody holds it.",
                            )],
                        ],
                        &[
                            &[Inline::Text("turn_duration")],
                            &[Inline::Text("Signal<f64>")],
                            &[Inline::Text("40.0")],
                            &[Inline::Text("Seconds for one full turn on its own.")],
                        ],
                        &[
                            &[Inline::Text("tilt")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("15.0")],
                            &[Inline::Text(
                                "The starting tilt in degrees, positive to show more of the northern hemisphere.",
                            )],
                        ],
                        &[
                            &[Inline::Text("marker_size")],
                            &[Inline::Text("Signal<f64>")],
                            &[Inline::Text("0.05")],
                            &[Inline::Text(
                                "The size of markers that do not set their own, relative to the globe.",
                            )],
                        ],
                        &[
                            &[Inline::Text("label")],
                            &[Inline::Text("Signal<String>")],
                            &[Inline::Text("\"Globe\"")],
                            &[Inline::Text("The accessible name of the globe.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text("Classes for the square wrapper, for example a "),
                                Inline::Code("max-w-*"),
                                Inline::Text("."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("markers")],
                            &[Inline::Text("Vec<GlobeMarker>")],
                            &[],
                            &[
                                Inline::Text("Points in the primary colour, each a "),
                                Inline::Code("GlobeMarker"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("arcs")],
                            &[Inline::Text("Vec<GlobeArc>")],
                            &[],
                            &[
                                Inline::Text("Curved routes between two locations, each a "),
                                Inline::Code("GlobeArc"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("focus")],
                            &[Inline::Text("Option<GlobeLocation>")],
                            &[],
                            &[
                                Inline::Text("A location to glide to and hold. "),
                                Inline::Code("None"),
                                Inline::Text(" lets the globe turn on its own again."),
                            ],
                        ],
                        &[
                            &[Inline::Text("auto_rotate")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Whether the globe turns on its own when nobody holds it.",
                            )],
                        ],
                        &[
                            &[Inline::Text("turn_duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("40.0")],
                            &[Inline::Text("Seconds for one full turn on its own.")],
                        ],
                        &[
                            &[Inline::Text("tilt")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("15.0")],
                            &[Inline::Text(
                                "The starting tilt in degrees, positive to show more of the northern hemisphere.",
                            )],
                        ],
                        &[
                            &[Inline::Text("marker_size")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.05")],
                            &[Inline::Text(
                                "The size of markers that do not set their own, relative to the globe.",
                            )],
                        ],
                        &[
                            &[Inline::Text("label")],
                            &[Inline::Text("String")],
                            &[Inline::Text("\"Globe\"")],
                            &[Inline::Text("The accessible name of the globe.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text("Classes for the square wrapper, for example a "),
                                Inline::Code("max-w-*"),
                                Inline::Text("."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::List(&[
                &[Inline::Text(
                    "The globe is a focusable group. The left and right arrow keys turn it, the up and down arrow keys tilt it. Marker labels are listed for screen readers.",
                )],
                &[Inline::Text(
                    "On touch screens a horizontal drag turns the globe and a vertical one scrolls the page.",
                )],
                &[Inline::Text(
                    "The globe draws frames only while it is on screen, and stops drawing once it has settled when it is not turning on its own.",
                )],
                &[
                    Inline::Text(
                        "With reduced motion it does not turn on its own, a release does not keep spinning, and ",
                    ),
                    Inline::Code("focus"),
                    Inline::Text(" jumps straight to the location. Dragging still works."),
                ],
                &[Inline::Text(
                    "The atmosphere around the sphere is tinted with the page colour, so there is no glow.",
                )],
            ]),
            Block::Heading {
                level: 2,
                id: "credits",
                label: "Credits",
                children: &[Inline::Text("Credits")],
            },
            Block::Paragraph(&[
                Inline::Text("The shaders and the dot map come from "),
                Inline::Link {
                    href: "https://github.com/shuding/cobe",
                    children: &[Inline::Text("cobe")],
                },
                Inline::Text(" 2 (MIT), the colours from our tokens."),
            ]),
        ],
    },
    DocsPage {
        slug: "glow-effect",
        title: "Glow Effect - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "glow-effect",
                label: "Glow Effect",
                children: &[Inline::Text("Glow Effect")],
            },
            Block::Paragraph(&[Inline::Text(
                "A customizable glow effect with animation modes, colors, blur, and transitions.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "glow-effect-static-background",
                    label: "Glow effect static background",
                    children: &[Inline::Text("Glow effect static background")],
                },
                Block::Preview(Example {
                    name: "glow-effect-card-background",
                    title: "Glow effect card background",
                    file: "docs/glow_effect/glow_effect_card_background.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "glow-effect-button",
                    label: "Glow effect button",
                    children: &[Inline::Text("Glow effect button")],
                },
                Block::Paragraph(&[
                    Inline::Text("You can use different "),
                    Inline::Code("modes"),
                    Inline::Text(" to animate the glow effect."),
                ]),
                Block::Preview(Example {
                    name: "glow-effect-button",
                    title: "Glow effect button",
                    file: "docs/glow_effect/glow_effect_button.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "glow-effect-card-mode",
                    label: "Glow effect card mode",
                    children: &[Inline::Text("Glow effect card mode")],
                },
                Block::Preview(Example {
                    name: "glow-effect-card-mode",
                    title: "Glow effect card mode",
                    file: "docs/glow_effect/glow_effect_card_mode.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-glow-effect",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/glow_effect.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "gloweffect",
                label: "GlowEffect",
                children: &[Inline::Text("GlowEffect")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS properties for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("colors")],
                            &[Inline::Text("Option<Vec<String>>")],
                            &[],
                            &[Inline::Text("The colors to use for the glow effect.")],
                        ],
                        &[
                            &[Inline::Text("mode")],
                            &[Inline::Text("GlowEffectMode")],
                            &[Inline::Text("GlowEffectMode::Rotate")],
                            &[Inline::Text("The mode to use for the glow effect.")],
                        ],
                        &[
                            &[Inline::Text("blur")],
                            &[Inline::Text("GlowEffectBlur")],
                            &[Inline::Text("GlowEffectBlur::Medium")],
                            &[Inline::Text("The blur to use for the glow effect.")],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Option<Transition>")],
                            &[],
                            &[Inline::Text("The transition to use for the glow effect.")],
                        ],
                        &[
                            &[Inline::Text("scale")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text("The scale to use for the glow effect.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("5.0")],
                            &[Inline::Text("The duration to use for the glow effect.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS properties for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("colors")],
                            &[Inline::Text("Option<Vec<String>>")],
                            &[],
                            &[Inline::Text("The colors to use for the glow effect.")],
                        ],
                        &[
                            &[Inline::Text("mode")],
                            &[Inline::Text("GlowEffectMode")],
                            &[Inline::Text("GlowEffectMode::Rotate")],
                            &[Inline::Text("The mode to use for the glow effect.")],
                        ],
                        &[
                            &[Inline::Text("blur")],
                            &[Inline::Text("GlowEffectBlur")],
                            &[Inline::Text("GlowEffectBlur::Medium")],
                            &[Inline::Text("The blur to use for the glow effect.")],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Option<Transition>")],
                            &[],
                            &[Inline::Text("The transition to use for the glow effect.")],
                        ],
                        &[
                            &[Inline::Text("scale")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text("The scale to use for the glow effect.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("5.0")],
                            &[Inline::Text("The duration to use for the glow effect.")],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "highlighter",
        title: "Highlighter - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "highlighter",
                label: "Highlighter",
                children: &[Inline::Text("Highlighter")],
            },
            Block::Paragraph(&[Inline::Text(
                "Marks drawn by hand over a few words: a marker band behind them, a line under or through them, a box or a loop around them. Each mark draws in the first time the text comes into view, and keeps its shape when the text wraps again.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "in-a-paragraph",
                    label: "In a paragraph",
                    children: &[Inline::Text("In a paragraph")],
                },
                Block::Paragraph(&[Inline::Text(
                    "The marker band sits behind the text, so the words stay sharp. The underline waits until the band is done.",
                )]),
                Block::Preview(Example {
                    name: "highlighter-paragraph",
                    title: "Highlighter paragraph",
                    file: "docs/highlighter/highlighter_paragraph.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "every-mark",
                    label: "Every mark",
                    children: &[Inline::Text("Every mark")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Five marks, each in a tone that keeps its meaning. Lines and loops go over twice, as a pen would.",
                )]),
                Block::Preview(Example {
                    name: "highlighter-actions",
                    title: "Highlighter actions",
                    file: "docs/highlighter/highlighter_actions.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "shown-on-demand",
                    label: "Shown on demand",
                    children: &[Inline::Text("Shown on demand")],
                },
                Block::Paragraph(&[
                    Inline::Text("With "),
                    Inline::Code("show"),
                    Inline::Text(
                        ", the marks follow your state: they draw when it turns true and fade out faster when it turns false.",
                    ),
                ]),
                Block::Preview(Example {
                    name: "highlighter-toggle",
                    title: "Highlighter toggle",
                    file: "docs/highlighter/highlighter_toggle.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "across-lines",
                    label: "Across lines",
                    children: &[Inline::Text("Across lines")],
                },
                Block::Paragraph(&[Inline::Text(
                    "A phrase that wraps gets one mark per line, drawn one line after the other, each for its share of the duration.",
                )]),
                Block::Preview(Example {
                    name: "highlighter-multiline",
                    title: "Highlighter multiline",
                    file: "docs/highlighter/highlighter_multiline.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-highlighter",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/highlighter.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "highlighter",
                label: "Highlighter",
                children: &[Inline::Text("Highlighter")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("action")],
                            &[Inline::Text("Signal<HighlighterAction>")],
                            &[Inline::Text("HighlighterAction::Highlight")],
                            &[Inline::Text("The mark to draw.")],
                        ],
                        &[
                            &[Inline::Text("tone")],
                            &[Inline::Text("MaybeProp<HighlighterTone>")],
                            &[],
                            &[Inline::Text("The colour token of the mark.")],
                        ],
                        &[
                            &[Inline::Text("stroke_width")],
                            &[Inline::Text("Signal<f64>")],
                            &[Inline::Text("2.0")],
                            &[Inline::Text(
                                "Width of lines and loops, in pixels. The marker band follows the text height.",
                            )],
                        ],
                        &[
                            &[Inline::Text("padding")],
                            &[Inline::Text("MaybeProp<f64>")],
                            &[],
                            &[Inline::Text(
                                "Room between the text and the mark, in pixels.",
                            )],
                        ],
                        &[
                            &[Inline::Text("passes")],
                            &[Inline::Text("MaybeProp<u32>")],
                            &[],
                            &[Inline::Text("How many times the pen goes over the mark.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("Signal<f64>")],
                            &[Inline::Text("0.8")],
                            &[Inline::Text(
                                "Seconds to draw the whole mark, shared between the lines it covers.",
                            )],
                        ],
                        &[
                            &[Inline::Text("delay")],
                            &[Inline::Text("Signal<f64>")],
                            &[Inline::Text("0.0")],
                            &[Inline::Text("Seconds before drawing starts.")],
                        ],
                        &[
                            &[Inline::Text("show")],
                            &[Inline::Text("MaybeProp<bool>")],
                            &[],
                            &[Inline::Text(
                                "Controls the mark. When it is not set, the mark draws once the text is in view.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text("Classes for the wrapping "),
                                Inline::Code("span"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[
                                Inline::Text("The words to mark. Keep them inline: text, links, "),
                                Inline::Code("strong"),
                                Inline::Text("."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("action")],
                            &[Inline::Text("HighlighterAction")],
                            &[Inline::Text("HighlighterAction::Highlight")],
                            &[Inline::Text("The mark to draw.")],
                        ],
                        &[
                            &[Inline::Text("tone")],
                            &[Inline::Text("Option<HighlighterTone>")],
                            &[],
                            &[Inline::Text("The colour token of the mark.")],
                        ],
                        &[
                            &[Inline::Text("stroke_width")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("2.0")],
                            &[Inline::Text(
                                "Width of lines and loops, in pixels. The marker band follows the text height.",
                            )],
                        ],
                        &[
                            &[Inline::Text("padding")],
                            &[Inline::Text("Option<f64>")],
                            &[],
                            &[Inline::Text(
                                "Room between the text and the mark, in pixels.",
                            )],
                        ],
                        &[
                            &[Inline::Text("passes")],
                            &[Inline::Text("Option<u32>")],
                            &[],
                            &[Inline::Text("How many times the pen goes over the mark.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.8")],
                            &[Inline::Text(
                                "Seconds to draw the whole mark, shared between the lines it covers.",
                            )],
                        ],
                        &[
                            &[Inline::Text("delay")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[Inline::Text("Seconds before drawing starts.")],
                        ],
                        &[
                            &[Inline::Text("show")],
                            &[Inline::Text("Option<bool>")],
                            &[],
                            &[Inline::Text(
                                "Controls the mark. When it is not set, the mark draws once the text is in view.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text("Classes for the wrapping "),
                                Inline::Code("span"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[
                                Inline::Text("The words to mark. Keep them inline: text, links, "),
                                Inline::Code("strong"),
                                Inline::Text("."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::List(&[
                &[
                    Inline::Text(
                        "The marks are a decorative SVG hidden from assistive technology. When a mark carries meaning, such as a price that no longer applies, say it in the text too, or wrap it in ",
                    ),
                    Inline::Code("del"),
                    Inline::Text(" and "),
                    Inline::Code("ins"),
                    Inline::Text("."),
                ],
                &[
                    Inline::Text(
                        "Marker bands use the fill tokens at 35% opacity behind the text. Lines use the status text pairs (",
                    ),
                    Inline::Code("text-warning-foreground"),
                    Inline::Text(", "),
                    Inline::Code("text-destructive-ink"),
                    Inline::Text("...), measured for both themes, and the primary colour."),
                ],
                &[Inline::Text(
                    "The shapes come from a seeded generator, so a mark keeps its shape when the window is resized and only its position follows the new line breaks.",
                )],
                &[Inline::Text(
                    "With reduced motion, the marks fade in at full length instead of being drawn.",
                )],
            ]),
        ],
    },
    DocsPage {
        slug: "horizontal-scroll",
        title: "Horizontal Scroll - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "horizontal-scroll",
                label: "Horizontal Scroll",
                children: &[Inline::Text("Horizontal Scroll")],
            },
            Block::Paragraph(&[Inline::Text(
                "A tall section whose pinned row of cards travels sideways as the page scrolls down, one pixel of scroll for one pixel of travel.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "cards-with-scenes",
                    label: "Cards with scenes",
                    children: &[Inline::Text("Cards with scenes")],
                },
                Block::Preview(Example {
                    name: "horizontal-scroll-scenes",
                    title: "Horizontal scroll scenes",
                    file: "docs/horizontal_scroll/horizontal_scroll_scenes.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "progress-under-the-row",
                    label: "Progress under the row",
                    children: &[Inline::Text("Progress under the row")],
                },
                Block::Preview(Example {
                    name: "horizontal-scroll-progress",
                    title: "Horizontal scroll progress",
                    file: "docs/horizontal_scroll/horizontal_scroll_progress.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-horizontal-scroll",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/horizontal_scroll.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "horizontalscroll",
                label: "HorizontalScroll",
                children: &[Inline::Text("HorizontalScroll")],
            },
            Block::Paragraph(&[Inline::Text(
                "The section is as tall as the frame plus the width the row overflows, so the row has finished its travel exactly when the section ends. With reduced motion, the frame stops pinning and the row becomes a normal horizontally scrollable row. When a card or a link inside it receives keyboard focus, the page scrolls to the point where it is in view.",
            )]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[
                                Inline::Text("The cards of the row. Give them a fixed width and "),
                                Inline::Code("shrink-0"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the section.")],
                        ],
                        &[
                            &[Inline::Text("frame_class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes of the pinned frame. Its height should match the height of the scrolling area.",
                            )],
                        ],
                        &[
                            &[Inline::Text("track_class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text("Classes of the row, merged over "),
                                Inline::Code("flex w-max gap-4 px-6"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<NodeRef<Div>>")],
                            &[],
                            &[Inline::Text(
                                "The scrolling element, when it is not the page. It needs a non-static position.",
                            )],
                        ],
                        &[
                            &[Inline::Text("show_progress")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Shows a thin bar under the row that fills as the row travels.",
                            )],
                        ],
                        &[
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "A name for the section, read by screen readers.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the section.")],
                        ],
                        &[
                            &[Inline::Text("frame_class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes of the pinned frame. Its height should match the height of the scrolling area.",
                            )],
                        ],
                        &[
                            &[Inline::Text("track_class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text("Classes of the row, merged over "),
                                Inline::Code("flex w-max gap-4 px-6"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<ScrollContainer>")],
                            &[],
                            &[Inline::Text(
                                "The scrolling element, when it is not the page. It needs a non-static position.",
                            )],
                        ],
                        &[
                            &[Inline::Text("show_progress")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Shows a thin bar under the row that fills as the row travels.",
                            )],
                        ],
                        &[
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "A name for the section, read by screen readers.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[
                                Inline::Text("The cards of the row. Give them a fixed width and "),
                                Inline::Code("shrink-0"),
                                Inline::Text("."),
                            ],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "hover-cards",
        title: "Hover Cards - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "hover-cards",
                label: "Hover Cards",
                children: &[Inline::Text("Hover Cards")],
            },
            Block::Paragraph(&[Inline::Text(
                "Link cards that answer the pointer with one of four treatments, and only where a pointer can hover.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "zoom",
                    label: "Zoom",
                    children: &[Inline::Text("Zoom")],
                },
                Block::Paragraph(&[Inline::Text(
                    "The image grows inside its frame while the card keeps its size.",
                )]),
                Block::Preview(Example {
                    name: "hover-cards-zoom",
                    title: "Hover cards zoom",
                    file: "docs/hover_cards/hover_cards_zoom.rs",
                    class: "p-4 sm:p-6",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "rise",
                    label: "Rise",
                    children: &[Inline::Text("Rise")],
                },
                Block::Paragraph(&[Inline::Text(
                    "The details rise over the image on hover or keyboard focus. On touch screens they stay visible.",
                )]),
                Block::Preview(Example {
                    name: "hover-cards-rise",
                    title: "Hover cards rise",
                    file: "docs/hover_cards/hover_cards_rise.rs",
                    class: "p-4 sm:p-6",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "tilt",
                    label: "Tilt",
                    children: &[Inline::Text("Tilt")],
                },
                Block::Paragraph(&[Inline::Text(
                    "The card leans toward the mouse on a spring and its edge catches the light where the pointer is.",
                )]),
                Block::Preview(Example {
                    name: "hover-cards-tilt",
                    title: "Hover cards tilt",
                    file: "docs/hover_cards/hover_cards_tilt.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "trace",
                    label: "Trace",
                    children: &[Inline::Text("Trace")],
                },
                Block::Paragraph(&[Inline::Text(
                    "A border draws itself around the card, and leaves faster than it came.",
                )]),
                Block::Preview(Example {
                    name: "hover-cards-trace",
                    title: "Hover cards trace",
                    file: "docs/hover_cards/hover_cards_trace.rs",
                    class: "p-4 sm:p-6",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-hover-cards",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/hover_cards.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "hovereffectcard",
                label: "HoverEffectCard",
                children: &[Inline::Text("HoverEffectCard")],
            },
            Block::Paragraph(&[
                Inline::Text("Renders an "),
                Inline::Code("<a>"),
                Inline::Text(": every other anchor attribute ("),
                Inline::Code("href"),
                Inline::Text(", "),
                Inline::Code("target"),
                Inline::Text(", "),
                Inline::Code("rel"),
                Inline::Text(") passes through."),
            ]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("effect")],
                            &[Inline::Text("HoverEffect")],
                            &[],
                            &[Inline::Text("The hover treatment.")],
                        ],
                        &[
                            &[Inline::Text("href")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Where the card leads.")],
                        ],
                        &[
                            &[Inline::Text("title")],
                            &[Inline::Text("Signal<String>")],
                            &[],
                            &[Inline::Text("The card title.")],
                        ],
                        &[
                            &[Inline::Text("description")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("A short line under the title.")],
                        ],
                        &[
                            &[Inline::Text("meta")],
                            &[Inline::Text("Option<ViewFn>")],
                            &[],
                            &[
                                Inline::Text("A small row of details. With "),
                                Inline::Code("rise"),
                                Inline::Text(", it is the panel that rises in."),
                            ],
                        ],
                        &[
                            &[Inline::Text("image")],
                            &[Inline::Text("Option<HoverEffectCardImage>")],
                            &[],
                            &[Inline::Text("The card image.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes for the link.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("effect")],
                            &[Inline::Text("HoverEffect")],
                            &[],
                            &[Inline::Text("The hover treatment.")],
                        ],
                        &[
                            &[Inline::Text("href")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Where the card leads.")],
                        ],
                        &[
                            &[Inline::Text("title")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The card title.")],
                        ],
                        &[
                            &[Inline::Text("description")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("A short line under the title.")],
                        ],
                        &[
                            &[Inline::Text("meta")],
                            &[Inline::Text("Option<Element>")],
                            &[],
                            &[
                                Inline::Text("A small row of details. With "),
                                Inline::Code("rise"),
                                Inline::Text(", it is the panel that rises in."),
                            ],
                        ],
                        &[
                            &[Inline::Text("image")],
                            &[Inline::Text("Option<HoverEffectCardImage>")],
                            &[],
                            &[Inline::Text("The card image.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes for the link.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::List(&[
                &[Inline::Text(
                    "Every card is a link with a visible focus outline. Keyboard focus also brings up the rising details and the traced border.",
                )],
                &[Inline::Text(
                    "Hover effects run only on devices that can hover. The tilt follows a mouse, never a finger.",
                )],
                &[Inline::Text(
                    "With reduced motion, the zoom and the tilt are off, the rising details only fade and the border appears without drawing.",
                )],
            ]),
        ],
    },
    DocsPage {
        slug: "image-accordion",
        title: "Image Accordion - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "image-accordion",
                label: "Image Accordion",
                children: &[Inline::Text("Image Accordion")],
            },
            Block::Paragraph(&[Inline::Text(
                "A row of image panels where the hovered or focused one widens to show its caption.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "image-accordion-basic",
                    label: "Image accordion basic",
                    children: &[Inline::Text("Image accordion basic")],
                },
                Block::Paragraph(&[
                    Inline::Text(
                        "Hover a panel with the mouse, tab to it with the keyboard, or tap it. Below the ",
                    ),
                    Inline::Code("sm"),
                    Inline::Text(" breakpoint the panels stack and grow in height."),
                ]),
                Block::Preview(Example {
                    name: "image-accordion-basic",
                    title: "Image accordion basic",
                    file: "docs/image_accordion/image_accordion_basic.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "panels-as-links",
                    label: "Panels as links",
                    children: &[Inline::Text("Panels as links")],
                },
                Block::Paragraph(&[
                    Inline::Text("Give an item an "),
                    Inline::Code("href"),
                    Inline::Text(
                        " and its panel becomes a link. Focus opens it before Enter follows it, and on a touch screen the first tap opens it and the second follows it.",
                    ),
                ]),
                Block::Preview(Example {
                    name: "image-accordion-links",
                    title: "Image accordion links",
                    file: "docs/image_accordion/image_accordion_links.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "vertical",
                    label: "Vertical",
                    children: &[Inline::Text("Vertical")],
                },
                Block::ByFlavour(ByFlavour {
                    leptos: &[Block::Paragraph(&[
                        Inline::Code("orientation=Orientation::Vertical"),
                        Inline::Text(
                            " keeps the panels stacked at every width, for a narrow column.",
                        ),
                    ])],
                    dioxus: &[Block::Paragraph(&[
                        Inline::Code("orientation: Orientation::Vertical"),
                        Inline::Text(
                            " keeps the panels stacked at every width, for a narrow column.",
                        ),
                    ])],
                }),
                Block::Preview(Example {
                    name: "image-accordion-vertical",
                    title: "Image accordion vertical",
                    file: "docs/image_accordion/image_accordion_vertical.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-image-accordion",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/image_accordion.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "imageaccordion",
                label: "ImageAccordion",
                children: &[Inline::Text("ImageAccordion")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("items")],
                            &[Inline::Text("Signal<Vec<ImageAccordionItem>>")],
                            &[],
                            &[Inline::Text("The panels.")],
                        ],
                        &[
                            &[Inline::Text("default_value")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("The panel open first.")],
                        ],
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("The open panel, when controlled.")],
                        ],
                        &[
                            &[Inline::Text("on_value_change")],
                            &[Inline::Text("Option<Callback<String>>")],
                            &[],
                            &[Inline::Text("Called when another panel opens.")],
                        ],
                        &[
                            &[Inline::Text("orientation")],
                            &[Inline::Text("Signal<Orientation>")],
                            &[],
                            &[
                                Inline::Text("Horizontal stacks below "),
                                Inline::Code("sm"),
                                Inline::Text("; vertical stacks at every width."),
                            ],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text("Classes of the list. The height lives here ("),
                                Inline::Code("h-[28rem] sm:h-80"),
                                Inline::Text(" by default)."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("items")],
                            &[Inline::Text("Vec<ImageAccordionItem>")],
                            &[],
                            &[Inline::Text("The panels.")],
                        ],
                        &[
                            &[Inline::Text("default_value")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("The panel open first.")],
                        ],
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("The open panel, when controlled.")],
                        ],
                        &[
                            &[Inline::Text("on_value_change")],
                            &[Inline::Text("Option<EventHandler<String>>")],
                            &[],
                            &[Inline::Text("Called when another panel opens.")],
                        ],
                        &[
                            &[Inline::Text("orientation")],
                            &[Inline::Text("Orientation")],
                            &[],
                            &[
                                Inline::Text("Horizontal stacks below "),
                                Inline::Code("sm"),
                                Inline::Text("; vertical stacks at every width."),
                            ],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text("Classes of the list. The height lives here ("),
                                Inline::Code("h-[28rem] sm:h-80"),
                                Inline::Text(" by default)."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "imageaccordionitem",
                label: "ImageAccordionItem",
                children: &[Inline::Text("ImageAccordionItem")],
            },
            Block::Table {
                titles: &["Field", "Type", "Description"],
                rows: &[
                    &[
                        &[Inline::Text("id")],
                        &[Inline::Text("String")],
                        &[Inline::Text("A unique id.")],
                    ],
                    &[
                        &[Inline::Text("src")],
                        &[Inline::Text("String")],
                        &[Inline::Text("The image source.")],
                    ],
                    &[
                        &[Inline::Text("alt")],
                        &[Inline::Text("String")],
                        &[Inline::Text("The description of the image.")],
                    ],
                    &[
                        &[Inline::Text("title")],
                        &[Inline::Text("String")],
                        &[Inline::Text(
                            "The caption title, also the name of the panel.",
                        )],
                    ],
                    &[
                        &[Inline::Text("description")],
                        &[Inline::Text("Option<String>")],
                        &[Inline::Text("An optional second line in the caption.")],
                    ],
                    &[
                        &[Inline::Text("href")],
                        &[Inline::Text("Option<String>")],
                        &[Inline::Text("Turns the panel into a link.")],
                    ],
                ],
            },
            Block::Paragraph(&[
                Inline::Text("The open panel grows through a "),
                Inline::Code("flex-grow"),
                Inline::Text(" transition of 500ms on "),
                Inline::Code("--ease-out-strong"),
                Inline::Text(
                    ", so the panels share the row without measuring anything. The image stays centred and the panel crops it, so a widening panel reads as a window opening rather than a picture stretching. The caption arrives 150ms later and leaves in 100ms.",
                ),
            ]),
        ],
    },
    DocsPage {
        slug: "image-comparison",
        title: "Image Comparison - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "image-comparison",
                label: "Image Comparison",
                children: &[Inline::Text("Image Comparison")],
            },
            Block::Paragraph(&[Inline::Text(
                "Interactively compare two images with a draggable slider to reveal differences.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "image-comparison-basic",
                    label: "Image Comparison Basic",
                    children: &[Inline::Text("Image Comparison Basic")],
                },
                Block::Preview(Example {
                    name: "image-comparison-basic",
                    title: "Image comparison basic",
                    file: "docs/image_comparison/image_comparison_basic.rs",
                    class: "px-6 py-24 lg:px-8",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "image-comparison-with-hover",
                    label: "Image Comparison with hover",
                    children: &[Inline::Text("Image Comparison with hover")],
                },
                Block::Preview(Example {
                    name: "image-comparison-hover",
                    title: "Image comparison hover",
                    file: "docs/image_comparison/image_comparison_hover.rs",
                    class: "px-6 py-24 lg:px-8",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "image-comparison-with-spring-options",
                    label: "Image Comparison with spring options",
                    children: &[Inline::Text("Image Comparison with spring options")],
                },
                Block::Preview(Example {
                    name: "image-comparison-spring",
                    title: "Image comparison spring",
                    file: "docs/image_comparison/image_comparison_spring.rs",
                    class: "px-6 py-24 lg:px-8",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "image-comparison-with-custom-slider",
                    label: "Image Comparison with custom slider",
                    children: &[Inline::Text("Image Comparison with custom slider")],
                },
                Block::Preview(Example {
                    name: "image-comparison-custom-slider",
                    title: "Image comparison custom slider",
                    file: "docs/image_comparison/image_comparison_custom_slider.rs",
                    class: "px-6 py-24 lg:px-8",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-image-comparison",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/image_comparison.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "imagecomparison",
                label: "ImageComparison",
                children: &[Inline::Text("ImageComparison")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("ImageComparisonImage components.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("enable_hover")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Controls whether hover effects are enabled.")],
                        ],
                        &[
                            &[Inline::Text("spring_options")],
                            &[Inline::Text("SpringOptions")],
                            &[Inline::Text("SpringOptions::timed(0.0, 0.0)")],
                            &[Inline::Text(
                                "Options for customizing the spring animation.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("ImageComparisonImage components.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("enable_hover")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Controls whether hover effects are enabled.")],
                        ],
                        &[
                            &[Inline::Text("spring_options")],
                            &[Inline::Text("SpringOptions")],
                            &[Inline::Text("SpringOptions::timed(0.0, 0.0)")],
                            &[Inline::Text(
                                "Options for customizing the spring animation.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "imagecomparisonimage",
                label: "ImageComparisonImage",
                children: &[Inline::Text("ImageComparisonImage")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("alt")],
                            &[Inline::Text("Signal<String>")],
                            &[],
                            &[Inline::Text("The alt text for the image.")],
                        ],
                        &[
                            &[Inline::Text("src")],
                            &[Inline::Text("Signal<String>")],
                            &[],
                            &[Inline::Text("The source URL of the image.")],
                        ],
                        &[
                            &[Inline::Text("position")],
                            &[Inline::Text("ImageComparisonPosition")],
                            &[],
                            &[Inline::Text("The position of the image.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("alt")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The alt text for the image.")],
                        ],
                        &[
                            &[Inline::Text("src")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The source URL of the image.")],
                        ],
                        &[
                            &[Inline::Text("position")],
                            &[Inline::Text("ImageComparisonPosition")],
                            &[],
                            &[Inline::Text("The position of the image.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "imagecomparisonslider",
                label: "ImageComparisonSlider",
                children: &[Inline::Text("ImageComparisonSlider")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Option<Children>")],
                            &[],
                            &[Inline::Text("The handle.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The handle.")],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "image-reveal",
        title: "Image Reveal - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "image-reveal",
                label: "Image Reveal",
                children: &[Inline::Text("Image Reveal")],
            },
            Block::Paragraph(&[Inline::Text(
                "A list of titles where the hovered row shows its picture beside the pointer.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "portfolio",
                    label: "Portfolio",
                    children: &[Inline::Text("Portfolio")],
                },
                Block::Paragraph(&[Inline::Text(
                    "One frame follows the pointer and changes its picture in place when the pointer reaches another row. It sits beside the pointer, so the title under it stays readable, and moves to the other side near the right edge.",
                )]),
                Block::Preview(Example {
                    name: "image-reveal-portfolio",
                    title: "Image reveal portfolio",
                    file: "docs/image_reveal/image_reveal_portfolio.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "compact-list",
                    label: "Compact list",
                    children: &[Inline::Text("Compact list")],
                },
                Block::Paragraph(&[
                    Inline::Code("row_class"),
                    Inline::Text(", "),
                    Inline::Code("title_class"),
                    Inline::Text(" and "),
                    Inline::Code("image_class"),
                    Inline::Text(
                        " size the rows, the titles and the frame. Press Tab to reach a row: the picture appears fixed at its end, without moving.",
                    ),
                ]),
                Block::Preview(Example {
                    name: "image-reveal-compact",
                    title: "Image reveal compact",
                    file: "docs/image_reveal/image_reveal_compact.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-image-reveal",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/image_reveal.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "imagereveal",
                label: "ImageReveal",
                children: &[Inline::Text("ImageReveal")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("items")],
                            &[Inline::Text("Signal<Vec<ImageRevealItem>>")],
                            &[],
                            &[Inline::Text("The rows.")],
                        ],
                        &[
                            &[Inline::Text("on_select")],
                            &[Inline::Text("Option<Callback<ImageRevealItem>>")],
                            &[],
                            &[
                                Inline::Text("Called when a row without "),
                                Inline::Code("href"),
                                Inline::Text(" is pressed."),
                            ],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes of the wrapper.")],
                        ],
                        &[
                            &[Inline::Text("row_class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes of each row.")],
                        ],
                        &[
                            &[Inline::Text("title_class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text("Classes of each title, "),
                                Inline::Code("text-2xl font-semibold sm:text-3xl"),
                                Inline::Text(" by default."),
                            ],
                        ],
                        &[
                            &[Inline::Text("image_class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text("Classes of the frame, "),
                                Inline::Code("aspect-[3/2] w-60"),
                                Inline::Text(" by default."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("items")],
                            &[Inline::Text("Vec<ImageRevealItem>")],
                            &[],
                            &[Inline::Text("The rows.")],
                        ],
                        &[
                            &[Inline::Text("on_select")],
                            &[Inline::Text("Option<EventHandler<ImageRevealItem>>")],
                            &[],
                            &[
                                Inline::Text("Called when a row without "),
                                Inline::Code("href"),
                                Inline::Text(" is pressed."),
                            ],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes of the wrapper.")],
                        ],
                        &[
                            &[Inline::Text("row_class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes of each row.")],
                        ],
                        &[
                            &[Inline::Text("title_class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text("Classes of each title, "),
                                Inline::Code("text-2xl font-semibold sm:text-3xl"),
                                Inline::Text(" by default."),
                            ],
                        ],
                        &[
                            &[Inline::Text("image_class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text("Classes of the frame, "),
                                Inline::Code("aspect-[3/2] w-60"),
                                Inline::Text(" by default."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "imagerevealitem",
                label: "ImageRevealItem",
                children: &[Inline::Text("ImageRevealItem")],
            },
            Block::Table {
                titles: &["Field", "Type", "Description"],
                rows: &[
                    &[
                        &[Inline::Text("id")],
                        &[Inline::Text("String")],
                        &[Inline::Text("A unique id.")],
                    ],
                    &[
                        &[Inline::Text("title")],
                        &[Inline::Text("String")],
                        &[Inline::Text("The row title.")],
                    ],
                    &[
                        &[Inline::Text("meta")],
                        &[Inline::Text("Option<String>")],
                        &[Inline::Text("A short value at the end of the row.")],
                    ],
                    &[
                        &[Inline::Text("src")],
                        &[Inline::Text("String")],
                        &[Inline::Text("The picture shown on hover or focus.")],
                    ],
                    &[
                        &[Inline::Text("href")],
                        &[Inline::Text("Option<String>")],
                        &[Inline::Text(
                            "Turns the row into a link, otherwise a button.",
                        )],
                    ],
                ],
            },
            Block::Paragraph(&[Inline::Text(
                "The frame is decorative and hidden from assistive technology: the row title carries the meaning. It never shows on touch screens. Under reduced motion it jumps to the pointer instead of following it with a spring.",
            )]),
        ],
    },
    DocsPage {
        slug: "image-tabs",
        title: "Image Tabs - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "image-tabs",
                label: "Image Tabs",
                children: &[Inline::Text("Image Tabs")],
            },
            Block::Paragraph(&[Inline::Text(
                "Tabs that change an image in place while the indicator travels to the chosen tab.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "tabs-with-text-and-image",
                    label: "Tabs with text and image",
                    children: &[Inline::Text("Tabs with text and image")],
                },
                Block::Paragraph(&[Inline::Text(
                    "The frame crossfades: the new image fades in over the previous one, so nothing slides and no background shows through.",
                )]),
                Block::Preview(Example {
                    name: "image-tabs-features",
                    title: "Image tabs features",
                    file: "docs/image_tabs/image_tabs_features.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "image-thumbnails-as-tabs",
                    label: "Image thumbnails as tabs",
                    children: &[Inline::Text("Image thumbnails as tabs")],
                },
                Block::ByFlavour(ByFlavour {
                    leptos: &[Block::Paragraph(&[
                        Inline::Code("variant=ImageTabsListVariant::Thumbnails"),
                        Inline::Text(" turns the list into a strip of images. With "),
                        Inline::Code("transition=ImageTabsTransition::Clip"),
                        Inline::Text(
                            ", the new image wipes in from the side of the thumbnail that was chosen.",
                        ),
                    ])],
                    dioxus: &[Block::Paragraph(&[
                        Inline::Code("variant: ImageTabsListVariant::Thumbnails"),
                        Inline::Text(" turns the list into a strip of images. With "),
                        Inline::Code("transition: ImageTabsTransition::Clip"),
                        Inline::Text(
                            ", the new image wipes in from the side of the thumbnail that was chosen.",
                        ),
                    ])],
                }),
                Block::Preview(Example {
                    name: "image-tabs-thumbnails",
                    title: "Image tabs thumbnails",
                    file: "docs/image_tabs/image_tabs_thumbnails.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "image-first",
                    label: "Image first",
                    children: &[Inline::Text("Image first")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Put the frame before the list to mirror the layout. In a vertical list, the clip wipes up or down depending on the direction of the change.",
                )]),
                Block::Preview(Example {
                    name: "image-tabs-seasons",
                    title: "Image tabs seasons",
                    file: "docs/image_tabs/image_tabs_seasons.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-image-tabs",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/image_tabs.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "imagetabs",
                label: "ImageTabs",
                children: &[Inline::Text("ImageTabs")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes of the root, a grid with a gap by default, for the layout.",
                            )],
                        ],
                        &[
                            &[Inline::Text("default_value")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The tab selected first.")],
                        ],
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("The selected tab, when controlled.")],
                        ],
                        &[
                            &[Inline::Text("on_value_change")],
                            &[Inline::Text("Option<Callback<String>>")],
                            &[],
                            &[Inline::Text("Called when another tab is chosen.")],
                        ],
                        &[
                            &[Inline::Text("orientation")],
                            &[Inline::Text("Signal<Orientation>")],
                            &[Inline::Text("Orientation::Vertical")],
                            &[Inline::Text(
                                "Arrow keys follow it, and the clip wipes along it.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("The list and the frame.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes of the root, a grid with a gap by default, for the layout.",
                            )],
                        ],
                        &[
                            &[Inline::Text("default_value")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The tab selected first.")],
                        ],
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("The selected tab, when controlled.")],
                        ],
                        &[
                            &[Inline::Text("on_value_change")],
                            &[Inline::Text("Option<EventHandler<String>>")],
                            &[],
                            &[Inline::Text("Called when another tab is chosen.")],
                        ],
                        &[
                            &[Inline::Text("orientation")],
                            &[Inline::Text("Orientation")],
                            &[Inline::Text("Orientation::Vertical")],
                            &[Inline::Text(
                                "Arrow keys follow it, and the clip wipes along it.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The list and the frame.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "imagetabslist",
                label: "ImageTabsList",
                children: &[Inline::Text("ImageTabsList")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional classes of the list.")],
                        ],
                        &[
                            &[Inline::Text("variant")],
                            &[Inline::Text("ImageTabsListVariant")],
                            &[Inline::Text("ImageTabsListVariant::List")],
                            &[Inline::Text(
                                "A list of text tabs on a travelling surface, or a strip of thumbnails.",
                            )],
                        ],
                        &[
                            &[Inline::Text("activate_on_focus")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Arrow keys select the tab they reach. The images are mounted, so no wait.",
                            )],
                        ],
                        &[
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("The name of the tab list.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[
                                Inline::Text("The "),
                                Inline::Code("ImageTabsTab"),
                                Inline::Text("s."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional classes of the list.")],
                        ],
                        &[
                            &[Inline::Text("variant")],
                            &[Inline::Text("ImageTabsListVariant")],
                            &[Inline::Text("ImageTabsListVariant::List")],
                            &[Inline::Text(
                                "A list of text tabs on a travelling surface, or a strip of thumbnails.",
                            )],
                        ],
                        &[
                            &[Inline::Text("activate_on_focus")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Arrow keys select the tab they reach. The images are mounted, so no wait.",
                            )],
                        ],
                        &[
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("The name of the tab list.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[
                                Inline::Text("The "),
                                Inline::Code("ImageTabsTab"),
                                Inline::Text("s."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "imagetabstab",
                label: "ImageTabsTab",
                children: &[Inline::Text("ImageTabsTab")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The value shared with its panel.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional classes of the tab.")],
                        ],
                        &[
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Required when the tab only holds an image.")],
                        ],
                        &[
                            &[Inline::Text("disabled")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Whether the tab can be chosen.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[
                                Inline::Code("ImageTabsTitle"),
                                Inline::Text(" and "),
                                Inline::Code("ImageTabsDescription"),
                                Inline::Text(", or an image."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The value shared with its panel.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional classes of the tab.")],
                        ],
                        &[
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Required when the tab only holds an image.")],
                        ],
                        &[
                            &[Inline::Text("disabled")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Whether the tab can be chosen.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[
                                Inline::Code("ImageTabsTitle"),
                                Inline::Text(" and "),
                                Inline::Code("ImageTabsDescription"),
                                Inline::Text(", or an image."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "imagetabsframe",
                label: "ImageTabsFrame",
                children: &[Inline::Text("ImageTabsFrame")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text("Classes of the frame, "),
                                Inline::Code("aspect-[3/2]"),
                                Inline::Text(" by default."),
                            ],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("ImageTabsTransition")],
                            &[Inline::Text("ImageTabsTransition::Fade")],
                            &[Inline::Text(
                                "A 200ms crossfade, or a 320ms wipe. Reduced motion always fades.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[
                                Inline::Text("One "),
                                Inline::Code("ImageTabsImage"),
                                Inline::Text(" or "),
                                Inline::Code("ImageTabsPanel"),
                                Inline::Text(" per tab."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text("Classes of the frame, "),
                                Inline::Code("aspect-[3/2]"),
                                Inline::Text(" by default."),
                            ],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("ImageTabsTransition")],
                            &[Inline::Text("ImageTabsTransition::Fade")],
                            &[Inline::Text(
                                "A 200ms crossfade, or a 320ms wipe. Reduced motion always fades.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[
                                Inline::Text("One "),
                                Inline::Code("ImageTabsImage"),
                                Inline::Text(" or "),
                                Inline::Code("ImageTabsPanel"),
                                Inline::Text(" per tab."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "imagetabsimage",
                label: "ImageTabsImage",
                children: &[Inline::Text("ImageTabsImage")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The value of its tab.")],
                        ],
                        &[
                            &[Inline::Text("src")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The image source.")],
                        ],
                        &[
                            &[Inline::Text("alt")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The description of the image.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional classes of the image.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The value of its tab.")],
                        ],
                        &[
                            &[Inline::Text("src")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The image source.")],
                        ],
                        &[
                            &[Inline::Text("alt")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The description of the image.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional classes of the image.")],
                        ],
                    ],
                }],
            }),
            Block::Paragraph(&[
                Inline::Code("ImageTabsPanel"),
                Inline::Text(" takes "),
                Inline::Code("value"),
                Inline::Text(", "),
                Inline::Code("children"),
                Inline::Text(" and "),
                Inline::Code("class"),
                Inline::Text(" and shows any content in the frame with the same transition. "),
                Inline::Code("use_image_tabs"),
                Inline::Text(" returns the selected "),
                Inline::Code("value"),
                Inline::Text(", the "),
                Inline::Code("previous_value"),
                Inline::Text(" and the "),
                Inline::Code("orientation"),
                Inline::Text("."),
            ]),
        ],
    },
    DocsPage {
        slug: "image-trail",
        title: "Image Trail - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "image-trail",
                label: "Image Trail",
                children: &[Inline::Text("Image Trail")],
            },
            Block::Paragraph(&[Inline::Text(
                "Images that land along the pointer path, then fade and shrink away.",
            )]),
            Block::Paragraph(&[Inline::Text(
                "The trail answers a mouse or a pen. It stays off on touch screens and when the system asks for reduced motion, and the content inside stays readable on its own.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "image-trail-basic",
                    label: "Image trail basic",
                    children: &[Inline::Text("Image trail basic")],
                },
                Block::Preview(Example {
                    name: "image-trail-basic",
                    title: "Image trail basic",
                    file: "docs/image_trail/image_trail_basic.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "persistent-stack",
                    label: "Persistent stack",
                    children: &[Inline::Text("Persistent stack")],
                },
                Block::Paragraph(&[
                    Inline::Text("With "),
                    Inline::Code("persist"),
                    Inline::Text(", images stay until newer ones push them out, so the last "),
                    Inline::Code("max_visible"),
                    Inline::Text(" pictures remain after the pointer stops."),
                ]),
                Block::Preview(Example {
                    name: "image-trail-stack",
                    title: "Image trail stack",
                    file: "docs/image_trail/image_trail_stack.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "small-tiles",
                    label: "Small tiles",
                    children: &[Inline::Text("Small tiles")],
                },
                Block::Paragraph(&[
                    Inline::Text("A short "),
                    Inline::Code("distance"),
                    Inline::Text(" and a short "),
                    Inline::Code("lifetime"),
                    Inline::Text(" give a dense trail of small tiles."),
                ]),
                Block::Preview(Example {
                    name: "image-trail-small",
                    title: "Image trail small",
                    file: "docs/image_trail/image_trail_small.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-image-trail",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/image_trail.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "imagetrail",
                label: "ImageTrail",
                children: &[Inline::Text("ImageTrail")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("images")],
                            &[Inline::Text("Signal<Vec<ImageTrailImage>>")],
                            &[],
                            &[Inline::Text(
                                "The images, used in order and then from the start again.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Option<Children>")],
                            &[],
                            &[Inline::Text("The content laid above the trail.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes of the container. Give it a height.")],
                        ],
                        &[
                            &[Inline::Text("image_class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text("Classes of each image, "),
                                Inline::Code("h-40 w-32 rounded-lg"),
                                Inline::Text(" by default."),
                            ],
                        ],
                        &[
                            &[Inline::Text("distance")],
                            &[Inline::Text("Signal<f64>")],
                            &[Inline::Text("80.0")],
                            &[Inline::Text(
                                "The distance in pixels the pointer travels before the next image lands.",
                            )],
                        ],
                        &[
                            &[Inline::Text("max_visible")],
                            &[Inline::Text("Signal<usize>")],
                            &[Inline::Text("5")],
                            &[Inline::Text(
                                "How many images stay on screen; older ones leave when a new one lands.",
                            )],
                        ],
                        &[
                            &[Inline::Text("lifetime")],
                            &[Inline::Text("Signal<u64>")],
                            &[Inline::Text("900")],
                            &[Inline::Text(
                                "How long, in milliseconds, an image stays before it leaves on its own.",
                            )],
                        ],
                        &[
                            &[Inline::Text("persist")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("false")],
                            &[
                                Inline::Text(
                                    "Keep images until newer ones push them out, instead of after ",
                                ),
                                Inline::Code("lifetime"),
                                Inline::Text("."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("images")],
                            &[Inline::Text("Vec<ImageTrailImage>")],
                            &[],
                            &[Inline::Text(
                                "The images, used in order and then from the start again.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The content laid above the trail.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes of the container. Give it a height.")],
                        ],
                        &[
                            &[Inline::Text("image_class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text("Classes of each image, "),
                                Inline::Code("h-40 w-32 rounded-lg"),
                                Inline::Text(" by default."),
                            ],
                        ],
                        &[
                            &[Inline::Text("distance")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("80.0")],
                            &[Inline::Text(
                                "The distance in pixels the pointer travels before the next image lands.",
                            )],
                        ],
                        &[
                            &[Inline::Text("max_visible")],
                            &[Inline::Text("usize")],
                            &[Inline::Text("5")],
                            &[Inline::Text(
                                "How many images stay on screen; older ones leave when a new one lands.",
                            )],
                        ],
                        &[
                            &[Inline::Text("lifetime")],
                            &[Inline::Text("u64")],
                            &[Inline::Text("900")],
                            &[Inline::Text(
                                "How long, in milliseconds, an image stays before it leaves on its own.",
                            )],
                        ],
                        &[
                            &[Inline::Text("persist")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[
                                Inline::Text(
                                    "Keep images until newer ones push them out, instead of after ",
                                ),
                                Inline::Code("lifetime"),
                                Inline::Text("."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Paragraph(&[
                Inline::Text(
                    "The images are decorative and hidden from assistive technology. The trail recycles a fixed set of ",
                ),
                Inline::Code("maxVisible * 2"),
                Inline::Text(" elements and animates only "),
                Inline::Code("transform"),
                Inline::Text(" and "),
                Inline::Code("opacity"),
                Inline::Text(
                    " with the Web Animations API, so moving the pointer never draws the component again.",
                ),
            ]),
        ],
    },
    DocsPage {
        slug: "in-view",
        title: "In view - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "in-view",
                label: "In View",
                children: &[Inline::Text("In View")],
            },
            Block::Paragraph(&[Inline::Text(
                "Easily animate elements when they come into view. You can apply animations to elements when they enter the viewport, or when they are fully visible.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "basic-in-view",
                    label: "Basic in view",
                    children: &[Inline::Text("Basic in view")],
                },
                Block::Preview(Example {
                    name: "in-view-basic",
                    title: "In view basic",
                    file: "docs/in_view/in_view_basic.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "basic-in-view-with-margin-option",
                    label: "Basic in view with margin option",
                    children: &[Inline::Text("Basic in view with margin option")],
                },
                Block::Preview(Example {
                    name: "in-view-basic-multiple",
                    title: "In view basic multiple",
                    file: "docs/in_view/in_view_basic_multiple.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "in-view-with-images-and-margin-option",
                    label: "In view with images and margin option",
                    children: &[Inline::Text("In view with images and margin option")],
                },
                Block::Preview(Example {
                    name: "in-view-images-grid",
                    title: "In view images grid",
                    file: "docs/in_view/in_view_images_grid.rs",
                    class: "h-[600px]",
                    is_replayable: true,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-in-view",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/in_view.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[
                                Inline::Text("The content inside the "),
                                Inline::Code("InView"),
                                Inline::Text(" component."),
                            ],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("InViewVariants")],
                            &[Inline::Text("InViewVariants::FADE")],
                            &[Inline::Text("Variants to define the animation states.")],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Option<Transition>")],
                            &[],
                            &[Inline::Text("Specifies the animation transitions.")],
                        ],
                        &[
                            &[Inline::Text("view_options")],
                            &[Inline::Text("InViewOptions")],
                            &[],
                            &[Inline::Text("Options to configure the in-view behavior.")],
                        ],
                        &[
                            &[Inline::Text("once")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[
                                Inline::Text("If "),
                                Inline::Code("true"),
                                Inline::Text(", the animation will play only once."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("InViewVariants")],
                            &[Inline::Text("InViewVariants::FADE")],
                            &[Inline::Text("Variants to define the animation states.")],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Option<Transition>")],
                            &[],
                            &[Inline::Text("Specifies the animation transitions.")],
                        ],
                        &[
                            &[Inline::Text("view_options")],
                            &[Inline::Text("InViewOptions")],
                            &[],
                            &[Inline::Text("Options to configure the in-view behavior.")],
                        ],
                        &[
                            &[Inline::Text("once")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[
                                Inline::Text("If "),
                                Inline::Code("true"),
                                Inline::Text(", the animation will play only once."),
                            ],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[
                                Inline::Text("The content inside the "),
                                Inline::Code("InView"),
                                Inline::Text(" component."),
                            ],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "infinite-slider",
        title: "Infinite Slider - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "infinite-slider",
                label: "Infinite Slider",
                children: &[Inline::Text("Infinite Slider")],
            },
            Block::Paragraph(&[Inline::Text(
                "Infinite scrolling slider component that smoothly loops through its children. It supports both horizontal and vertical directions, with customizable speed and speed on hover. Ideal for creating continuous carousels, marquee displays, or dynamic content showcases.",
            )]),
            Block::Heading {
                level: 2,
                id: "example",
                label: "Example",
                children: &[Inline::Text("Example")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "infinite-slider-basic",
                    label: "Infinite Slider basic",
                    children: &[Inline::Text("Infinite Slider basic")],
                },
                Block::Preview(Example {
                    name: "infinite-slider-basic",
                    title: "Infinite slider basic",
                    file: "docs/infinite_slider/infinite_slider_basic.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "infinite-slider-hover-speed",
                    label: "Infinite Slider hover speed",
                    children: &[Inline::Text("Infinite Slider hover speed")],
                },
                Block::Preview(Example {
                    name: "infinite-slider-hover-speed",
                    title: "Infinite slider hover speed",
                    file: "docs/infinite_slider/infinite_slider_hover_speed.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "infinite-slider-vertical",
                    label: "Infinite Slider vertical",
                    children: &[Inline::Text("Infinite Slider vertical")],
                },
                Block::Preview(Example {
                    name: "infinite-slider-vertical",
                    title: "Infinite slider vertical",
                    file: "docs/infinite_slider/infinite_slider_vertical.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-infinite-slider",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/infinite_slider.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "infiniteslider",
                label: "InfiniteSlider",
                children: &[Inline::Text("InfiniteSlider")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("ChildrenFn")],
                            &[],
                            &[Inline::Text(
                                "The child elements to be displayed in the slider.",
                            )],
                        ],
                        &[
                            &[Inline::Text("gap")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("16.0")],
                            &[Inline::Text("The gap between child elements in pixels.")],
                        ],
                        &[
                            &[Inline::Text("speed")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("100.0")],
                            &[Inline::Text(
                                "The speed of the slider animation in pixels per second.",
                            )],
                        ],
                        &[
                            &[Inline::Text("speed_on_hover")],
                            &[Inline::Text("Option<f64>")],
                            &[],
                            &[Inline::Text(
                                "The speed of the slider animation when hovered, in pixels per second.",
                            )],
                        ],
                        &[
                            &[Inline::Text("direction")],
                            &[Inline::Text("InfiniteSliderDirection")],
                            &[Inline::Text("InfiniteSliderDirection::Horizontal")],
                            &[Inline::Text("The direction of the slider movement.")],
                        ],
                        &[
                            &[Inline::Text("reverse")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Whether to reverse the direction of the slider movement.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The child elements to be displayed in the slider.",
                            )],
                        ],
                        &[
                            &[Inline::Text("gap")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("16.0")],
                            &[Inline::Text("The gap between child elements in pixels.")],
                        ],
                        &[
                            &[Inline::Text("speed")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("100.0")],
                            &[Inline::Text(
                                "The speed of the slider animation in pixels per second.",
                            )],
                        ],
                        &[
                            &[Inline::Text("speed_on_hover")],
                            &[Inline::Text("Option<f64>")],
                            &[],
                            &[Inline::Text(
                                "The speed of the slider animation when hovered, in pixels per second.",
                            )],
                        ],
                        &[
                            &[Inline::Text("direction")],
                            &[Inline::Text("InfiniteSliderDirection")],
                            &[Inline::Text("InfiniteSliderDirection::Horizontal")],
                            &[Inline::Text("The direction of the slider movement.")],
                        ],
                        &[
                            &[Inline::Text("reverse")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Whether to reverse the direction of the slider movement.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "installation",
        title: "Installation - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::Paragraph(&[
                Inline::Text("ndekoui is a registry of Rust source files. "),
                Inline::Code("cargo ndekoui"),
                Inline::Text(
                    " copies an item into your project, with the pieces it uses, and the files become your own code. It works with Leptos and Dioxus, and with Tailwind CSS 4.",
                ),
            ]),
            Block::Paragraph(&[
                Inline::Text(
                    "Nothing is ready to install yet. The command reads the public registry, which serves nothing until the site publishes it, and the crates the items use come through git once the repository is published. Until then, ",
                ),
                Inline::Code("--registry"),
                Inline::Text(" takes a folder on disk: "),
                Inline::Code("dist/r/rs"),
                Inline::Text(" in a copy of the ndekoui-rs repository."),
            ]),
            Block::Steps(&[
                Block::Step {
                    id: "set-the-project-up",
                    label: "Set the project up",
                    children: &[Inline::Text("Set the project up")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Once per project. It lays the theme beside your Tailwind input and adds the import: tokens for light and dark, the hairline utilities, the 3D materials and the reduced-motion switch.",
                )]),
                Block::Code {
                    code: "cargo ndekoui init",
                    language: "bash",
                    class: "h-[52px]",
                },
                Block::Paragraph(&[
                    Inline::Text("The command reads your "),
                    Inline::Code("Cargo.toml"),
                    Inline::Text(
                        " to tell Leptos from Dioxus, and finds the Tailwind input that your build tool names. If it cannot, ",
                    ),
                    Inline::Code("--flavour"),
                    Inline::Text(" and "),
                    Inline::Code("--tailwind-input"),
                    Inline::Text(" say so."),
                ]),
                Block::Step {
                    id: "add-a-component",
                    label: "Add a component",
                    children: &[Inline::Text("Add a component")],
                },
                Block::Install {
                    item: "motion-word-roll",
                },
                Block::Paragraph(&[
                    Inline::Text("The command above adds the Word Roll component to "),
                    Inline::Code("src/components/core"),
                    Inline::Text(", with the items it uses. It also writes the "),
                    Inline::Code("mod"),
                    Inline::Text(" lines that declare the files, and the crates they need in "),
                    Inline::Code("Cargo.toml"),
                    Inline::Text(
                        ". The icons come from those crates, so there is no icon package to install by hand.",
                    ),
                ]),
                Block::Paragraph(&[
                    Inline::Text(
                        "A file you have edited stays as it is, and the command says so. Add ",
                    ),
                    Inline::Code("--overwrite"),
                    Inline::Text(" to replace it, or "),
                    Inline::Code("--dry-run"),
                    Inline::Text(" to see what would be written first."),
                ]),
                Block::Paragraph(&[Inline::Text(
                    "You can also copy the code by hand from the component's page.",
                )]),
                Block::Step {
                    id: "see-what-there-is",
                    label: "See what there is",
                    children: &[Inline::Text("See what there is")],
                },
                Block::Paragraph(&[Inline::Text(
                    "It lists the items of your framework, with their titles.",
                )]),
                Block::Code {
                    code: "cargo ndekoui list",
                    language: "bash",
                    class: "h-[52px]",
                },
            ]),
            Block::Heading {
                level: 2,
                id: "reduced-motion",
                label: "Reduced motion",
                children: &[Inline::Text("Reduced motion")],
            },
            Block::Paragraph(&[Inline::Text(
                "The theme drops movement when the system asks for reduced motion, and every ndekoui component reads the same setting before it moves. A spinner keeps turning, as people expect a loader to.",
            )]),
            Block::Heading {
                level: 2,
                id: "in-an-ai-editor",
                label: "In an AI editor",
                children: &[Inline::Text("In an AI editor")],
            },
            Block::Paragraph(&[
                Inline::Code("cargo ndekoui mcp"),
                Inline::Text(
                    " serves the registry over MCP. An editor searches the items, reads one and gets the command that installs it. It never changes your project itself.",
                ),
            ]),
            Block::Code {
                code: "cargo ndekoui mcp init --client claude",
                language: "bash",
                class: "h-[52px]",
            },
            Block::Paragraph(&[
                Inline::Text(
                    "This writes the setting that starts the server, beside the project's other servers. ",
                ),
                Inline::Code("--client"),
                Inline::Text(" also takes "),
                Inline::Code("cursor"),
                Inline::Text(", "),
                Inline::Code("vscode"),
                Inline::Text(" and "),
                Inline::Code("codex"),
                Inline::Text("."),
            ]),
        ],
    },
    DocsPage {
        slug: "iphone",
        title: "iPhone - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "iphone",
                label: "iPhone",
                children: &[Inline::Text("iPhone")],
            },
            Block::Paragraph(&[Inline::Text(
                "A modern iPhone drawn in SVG and CSS around a picture, a video or live UI: a titanium frame with its side buttons, a Dynamic Island, a drawn status bar and the home indicator. It scales with its width and keeps the proportions of the real device.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "live-ui",
                    label: "Live UI",
                    children: &[Inline::Text("Live UI")],
                },
                Block::Paragraph(&[Inline::Text(
                    "A small screen built from our primitives. The status bar and the home indicator take the colour of the text, so they follow the theme with the screen.",
                )]),
                Block::Preview(Example {
                    name: "iphone-tasks",
                    title: "Iphone tasks",
                    file: "docs/iphone/iphone_tasks.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "changing-screens",
                    label: "Changing screens",
                    children: &[Inline::Text("Changing screens")],
                },
                Block::Paragraph(&[Inline::Text(
                    "A picture with live UI on top of it. When the picture changes, the new one fades in over the old one and the status bar takes the tone of the new picture.",
                )]),
                Block::Preview(Example {
                    name: "iphone-screens",
                    title: "Iphone screens",
                    file: "docs/iphone/iphone_screens.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "finishes",
                    label: "Finishes",
                    children: &[Inline::Text("Finishes")],
                },
                Block::Preview(Example {
                    name: "iphone-finishes",
                    title: "Iphone finishes",
                    file: "docs/iphone/iphone_finishes.rs",
                    class: "",
                    is_replayable: false,
                }),
                Block::Paragraph(&[
                    Inline::Text("The "),
                    Inline::Link {
                        href: "/docs/safari#hero-arrangement",
                        children: &[Inline::Text("Safari")],
                    },
                    Inline::Text(
                        " page composes the iPhone with the browser and the Android phone for a landing page.",
                    ),
                ]),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-iphone",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/iphone.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "iphone",
                label: "Iphone",
                children: &[Inline::Text("Iphone")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("image_src")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("A picture covering the screen.")],
                        ],
                        &[
                            &[Inline::Text("video_src")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text(
                                    "A muted looping video covering the screen. It wins over ",
                                ),
                                Inline::Code("image_src"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("alt")],
                            &[Inline::Text("Signal<String>")],
                            &[],
                            &[
                                Inline::Text(
                                    "The text alternative of the picture or the video. Leave it empty when ",
                                ),
                                Inline::Code("label"),
                                Inline::Text(" already says what the screen shows."),
                            ],
                        ],
                        &[
                            &[Inline::Text("finish")],
                            &[Inline::Text("Signal<IphoneFinish>")],
                            &[Inline::Text("IphoneFinish::Black")],
                            &[Inline::Text("The titanium of the frame and the buttons.")],
                        ],
                        &[
                            &[Inline::Text("status_bar")],
                            &[Inline::Text("Signal<IphoneStatusBar>")],
                            &[Inline::Text("IphoneStatusBar::Auto")],
                            &[
                                Inline::Text(
                                    "The colour of the status bar and the home indicator. ",
                                ),
                                Inline::Code("auto"),
                                Inline::Text(
                                    " uses the text colour of the theme; set it for a picture.",
                                ),
                            ],
                        ],
                        &[
                            &[Inline::Text("time")],
                            &[Inline::Text("Signal<String>")],
                            &[Inline::Text("\"9:41\"")],
                            &[Inline::Text(
                                "The time in the status bar. An empty string leaves it out, as on a lock screen.",
                            )],
                        ],
                        &[
                            &[Inline::Text("safe_area")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Keeps live UI below the status bar and above the home indicator. Turn it off to draw under them.",
                            )],
                        ],
                        &[
                            &[Inline::Text("label")],
                            &[Inline::Text("Signal<String>")],
                            &[Inline::Text("\"Phone screen\"")],
                            &[Inline::Text("The accessible name of the figure.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for the device. Its width sets the size, up to the 438px of the real device.",
                            )],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Your own inline style, written after the phone's.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Option<Children>")],
                            &[],
                            &[Inline::Text(
                                "Live UI for the screen, drawn above the picture or the video when both are given. It scrolls when it is taller.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("image_src")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("A picture covering the screen.")],
                        ],
                        &[
                            &[Inline::Text("video_src")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text(
                                    "A muted looping video covering the screen. It wins over ",
                                ),
                                Inline::Code("image_src"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("alt")],
                            &[Inline::Text("String")],
                            &[],
                            &[
                                Inline::Text(
                                    "The text alternative of the picture or the video. Leave it empty when ",
                                ),
                                Inline::Code("label"),
                                Inline::Text(" already says what the screen shows."),
                            ],
                        ],
                        &[
                            &[Inline::Text("finish")],
                            &[Inline::Text("IphoneFinish")],
                            &[Inline::Text("IphoneFinish::Black")],
                            &[Inline::Text("The titanium of the frame and the buttons.")],
                        ],
                        &[
                            &[Inline::Text("status_bar")],
                            &[Inline::Text("IphoneStatusBar")],
                            &[Inline::Text("IphoneStatusBar::Auto")],
                            &[
                                Inline::Text(
                                    "The colour of the status bar and the home indicator. ",
                                ),
                                Inline::Code("auto"),
                                Inline::Text(
                                    " uses the text colour of the theme; set it for a picture.",
                                ),
                            ],
                        ],
                        &[
                            &[Inline::Text("time")],
                            &[Inline::Text("String")],
                            &[Inline::Text("\"9:41\"")],
                            &[Inline::Text(
                                "The time in the status bar. An empty string leaves it out, as on a lock screen.",
                            )],
                        ],
                        &[
                            &[Inline::Text("safe_area")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Keeps live UI below the status bar and above the home indicator. Turn it off to draw under them.",
                            )],
                        ],
                        &[
                            &[Inline::Text("label")],
                            &[Inline::Text("String")],
                            &[Inline::Text("\"Phone screen\"")],
                            &[Inline::Text("The accessible name of the figure.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for the device. Its width sets the size, up to the 438px of the real device.",
                            )],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Your own inline style, written after the phone's.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Option<Element>")],
                            &[],
                            &[Inline::Text(
                                "Live UI for the screen, drawn above the picture or the video when both are given. It scrolls when it is taller.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Paragraph(&[
                Inline::Text(
                    "Everything is clipped to the corner radius of the screen. Live UI renders at its own size; the hardware, the status bar and the Dynamic Island scale with the width. The device is a size container, so live UI can scale with it too through ",
                ),
                Inline::Code("cqw"),
                Inline::Text(" units, as the lock screen of the second example does."),
            ]),
            Block::Paragraph(&[
                Inline::Text("The device is a "),
                Inline::Code("figure"),
                Inline::Text(" named by "),
                Inline::Code("label"),
                Inline::Text(
                    "; the frame, the status bar, the Dynamic Island and the home indicator are hidden from assistive technologies. When ",
                ),
                Inline::Code("image_src"),
                Inline::Text(" or "),
                Inline::Code("video_src"),
                Inline::Text(
                    " changes, the new picture fades in over the old one in 240ms. Under reduced motion the fade stays, the video does not play by itself and shows its controls instead.",
                ),
            ]),
        ],
    },
    DocsPage {
        slug: "lens",
        title: "Lens - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "lens",
                label: "Lens",
                children: &[Inline::Text("Lens")],
            },
            Block::Paragraph(&[Inline::Text(
                "A round magnifier over an image or any content. It opens where the pointer enters, follows it exactly, and closes when the pointer leaves. Focus it with the keyboard and the arrow keys move it.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "over-an-image",
                    label: "Over an image",
                    children: &[Inline::Text("Over an image")],
                },
                Block::Preview(Example {
                    name: "lens-image",
                    title: "Lens image",
                    file: "docs/lens/lens_image.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "always-shown",
                    label: "Always shown",
                    children: &[Inline::Text("Always shown")],
                },
                Block::Paragraph(&[Inline::Text(
                    "The lens rests on the lines of an invoice until the pointer moves it. Text stays sharp because the magnified copy is drawn again at its new size.",
                )]),
                Block::Preview(Example {
                    name: "lens-fine-print",
                    title: "Lens fine print",
                    file: "docs/lens/lens_fine_print.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-lens",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/lens.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "lens",
                label: "Lens",
                children: &[Inline::Text("Lens")],
            },
            Block::Paragraph(&[
                Inline::Text("Renders a focusable "),
                Inline::Code("<div>"),
                Inline::Text(" with "),
                Inline::Code("overflow: hidden"),
                Inline::Text(" and "),
                Inline::Code("rounded-xl"),
                Inline::Text(
                    ". The children are drawn twice: once as they are, once magnified inside the lens. The magnified copy is hidden from assistive technology and cannot be clicked, so keep ids and live regions out of the children.",
                ),
            ]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("ChildrenFn")],
                            &[],
                            &[Inline::Text("The image or content to magnify.")],
                        ],
                        &[
                            &[Inline::Text("zoom")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("2.0")],
                            &[Inline::Text(
                                "How many times the content is enlarged inside the lens.",
                            )],
                        ],
                        &[
                            &[Inline::Text("size")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("160.0")],
                            &[Inline::Text("The diameter of the lens, in px.")],
                        ],
                        &[
                            &[Inline::Text("default_position")],
                            &[Inline::Text("Option<LensPosition>")],
                            &[],
                            &[Inline::Text(
                                "Where the lens starts, in px from the top left corner.",
                            )],
                        ],
                        &[
                            &[Inline::Text("always_visible")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Whether the lens stays shown when the pointer leaves.",
                            )],
                        ],
                        &[
                            &[Inline::Text("label")],
                            &[Inline::Text("String")],
                            &[Inline::Text("\"Magnifier\"")],
                            &[Inline::Text("The accessible name of the magnifier.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes for the wrapper.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The image or content to magnify.")],
                        ],
                        &[
                            &[Inline::Text("zoom")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("2.0")],
                            &[Inline::Text(
                                "How many times the content is enlarged inside the lens.",
                            )],
                        ],
                        &[
                            &[Inline::Text("size")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("160.0")],
                            &[Inline::Text("The diameter of the lens, in px.")],
                        ],
                        &[
                            &[Inline::Text("default_position")],
                            &[Inline::Text("Option<LensPosition>")],
                            &[],
                            &[Inline::Text(
                                "Where the lens starts, in px from the top left corner.",
                            )],
                        ],
                        &[
                            &[Inline::Text("always_visible")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Whether the lens stays shown when the pointer leaves.",
                            )],
                        ],
                        &[
                            &[Inline::Text("label")],
                            &[Inline::Text("String")],
                            &[Inline::Text("\"Magnifier\"")],
                            &[Inline::Text("The accessible name of the magnifier.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes for the wrapper.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::List(&[
                &[Inline::Text(
                    "Tab to the magnifier and it shows the lens. The arrow keys move it by 12px, by 48px with Shift held, and Escape hides it.",
                )],
                &[Inline::Text(
                    "The lens sits exactly under the pointer, with no lag. It opens in 180ms from 90% of its size and closes faster, in 120ms. Keyboard moves glide for 160ms.",
                )],
                &[Inline::Text(
                    "With reduced motion the lens only fades in and out, and keyboard moves are instant.",
                )],
                &[Inline::Text(
                    "On a touch screen a press shows the lens, a sideways drag moves it and a vertical one scrolls the page.",
                )],
            ]),
        ],
    },
    DocsPage {
        slug: "linear-modal",
        title: "Linear Modal - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "linear-modal",
                label: "Linear Modal",
                children: &[Inline::Text("Linear Modal")],
            },
            Block::Paragraph(&[Inline::Text(
                "Feature cards that grow into a modal: the card frame, its image and its title travel to their place in the dialog, and return to the card when it closes.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "feature-grid",
                    label: "Feature grid",
                    children: &[Inline::Text("Feature grid")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Each card opens its feature, with a description and the points that make it up.",
                )]),
                Block::Preview(Example {
                    name: "linear-modal-features",
                    title: "Linear modal features",
                    file: "docs/linear_modal/linear_modal_features.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "release-notes",
                    label: "Release notes",
                    children: &[Inline::Text("Release notes")],
                },
                Block::Paragraph(&[Inline::Text(
                    "One column, and no list of points: the modal shows the description alone.",
                )]),
                Block::Preview(Example {
                    name: "linear-modal-release-notes",
                    title: "Linear modal release notes",
                    file: "docs/linear_modal/linear_modal_release_notes.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-linear-modal",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/linear_modal.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "linearmodal",
                label: "LinearModal",
                children: &[Inline::Text("LinearModal")],
            },
            Block::Paragraph(&[Inline::Text(
                "Renders the grid of cards and the one modal they share.",
            )]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("features")],
                            &[Inline::Text("Vec<LinearModalFeature>")],
                            &[],
                            &[Inline::Text("One card per feature.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text("Classes for the grid. It starts as "),
                                Inline::Code("grid gap-3 sm:grid-cols-2"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("close_label")],
                            &[Inline::Text("String")],
                            &[Inline::Text("\"Close\"")],
                            &[Inline::Text("The accessible name of the close button.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("features")],
                            &[Inline::Text("Vec<LinearModalFeature>")],
                            &[],
                            &[Inline::Text("One card per feature.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text("Classes for the grid. It starts as "),
                                Inline::Code("grid gap-3 sm:grid-cols-2"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("close_label")],
                            &[Inline::Text("String")],
                            &[Inline::Text("\"Close\"")],
                            &[Inline::Text("The accessible name of the close button.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "linearmodalfeature",
                label: "LinearModalFeature",
                children: &[Inline::Text("LinearModalFeature")],
            },
            Block::Table {
                titles: &["Field", "Type", "Description"],
                rows: &[
                    &[
                        &[Inline::Text("id")],
                        &[Inline::Text("String")],
                        &[Inline::Text("A stable id for the feature.")],
                    ],
                    &[
                        &[Inline::Text("title")],
                        &[Inline::Text("String")],
                        &[Inline::Text("The title on the card and in the modal.")],
                    ],
                    &[
                        &[Inline::Text("summary")],
                        &[Inline::Text("String")],
                        &[Inline::Text("One line under the title on the card.")],
                    ],
                    &[
                        &[Inline::Text("description")],
                        &[Inline::Text("String")],
                        &[Inline::Text("The paragraph in the modal.")],
                    ],
                    &[
                        &[Inline::Text("image")],
                        &[Inline::Text("LinearModalImage")],
                        &[Inline::Text(
                            "The image on the card and at the top of the modal.",
                        )],
                    ],
                    &[
                        &[Inline::Text("points")],
                        &[Inline::Text("Vec<LinearModalPoint>")],
                        &[
                            Inline::Text("The list in the modal: "),
                            Inline::Code("title"),
                            Inline::Text(", "),
                            Inline::Code("description"),
                            Inline::Text(" and an optional "),
                            Inline::Code("icon"),
                            Inline::Text("."),
                        ],
                    ],
                ],
            },
            Block::Heading {
                level: 2,
                id: "how-it-differs-from-morphing-dialog",
                label: "How it differs from Morphing Dialog",
                children: &[Inline::Text("How it differs from Morphing Dialog")],
            },
            Block::Paragraph(&[
                Inline::Link {
                    href: "/docs/morphing-dialog",
                    children: &[Inline::Text("Morphing Dialog")],
                },
                Inline::Text(
                    " gives you the parts to build any card that opens into a dialog. Linear Modal is the finished section: a grid of cards, one modal and the content layout, on our dialog for its keyboard and focus handling.",
                ),
            ]),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::List(&[
                &[Inline::Text(
                    "Each card is a button. The modal moves focus to its close button, keeps it inside, closes with Escape or a click on the backdrop, and returns focus to the card that opened it. The page behind does not scroll.",
                )],
                &[Inline::Text(
                    "The frame, image and title travel on a spring with no bounce, in 360ms to open and 280ms to close. The text of the modal fades in once the frame has nearly arrived.",
                )],
                &[Inline::Text(
                    "With reduced motion, the modal appears in place with a fade and nothing travels.",
                )],
            ]),
        ],
    },
    DocsPage {
        slug: "magic-card",
        title: "Magic Card - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "magic-card",
                label: "Magic Card",
                children: &[Inline::Text("Magic Card")],
            },
            Block::Paragraph(&[Inline::Text(
                "A card that notices the pointer coming. As the pointer gets close, the stretch of border facing it lights up and turns to follow it around the card. Inside the card, a soft wash sits under the pointer.",
            )]),
            Block::Paragraph(&[
                Inline::Text(
                    "The light belongs to one card and holds any content, buttons included. ",
                ),
                Inline::Link {
                    href: "/docs/spotlight-cards",
                    children: &[Inline::Text("Spotlight Cards")],
                },
                Inline::Text(
                    " shares one light across a grid of link cards and lights only the edges near the pointer once it is over the grid; ",
                ),
                Inline::Link {
                    href: "/docs/spotlight",
                    children: &[Inline::Text("Spotlight")],
                },
                Inline::Text(" is a soft blob that follows the pointer inside any element."),
            ]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "usage-cards",
                    label: "Usage cards",
                    children: &[Inline::Text("Usage cards")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Two cards side by side. Move the pointer between them: each one lights on the side that faces it.",
                )]),
                Block::Preview(Example {
                    name: "magic-card-usage",
                    title: "Magic card usage",
                    file: "docs/magic_card/magic_card_usage.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "neutral-tint",
                    label: "Neutral tint",
                    children: &[Inline::Text("Neutral tint")],
                },
                Block::Paragraph(&[Inline::Text(
                    "The same light in the foreground colour, reacting from further away.",
                )]),
                Block::Preview(Example {
                    name: "magic-card-neutral",
                    title: "Magic card neutral",
                    file: "docs/magic_card/magic_card_neutral.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-magic-card",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/magic_card.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "magiccard",
                label: "MagicCard",
                children: &[Inline::Text("MagicCard")],
            },
            Block::Paragraph(&[
                Inline::Text("Renders a "),
                Inline::Code("<div>"),
                Inline::Text(" card with "),
                Inline::Code("rounded-xl"),
                Inline::Text(", the card background and a hairline. Every other "),
                Inline::Code("div"),
                Inline::Text(" attribute passes through."),
            ]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("tint")],
                            &[Inline::Text("MagicCardTint")],
                            &[Inline::Text("MagicCardTint::Primary")],
                            &[Inline::Text("The colour of the light.")],
                        ],
                        &[
                            &[Inline::Text("proximity")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("120.0")],
                            &[Inline::Text(
                                "How far from the card, in px, the edge starts to light up.",
                            )],
                        ],
                        &[
                            &[Inline::Text("spread")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("70.0")],
                            &[Inline::Text(
                                "Half the width of the lit stretch of border, in degrees around the card.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes for the card, such as its padding.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("The card content.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("tint")],
                            &[Inline::Text("MagicCardTint")],
                            &[Inline::Text("MagicCardTint::Primary")],
                            &[Inline::Text("The colour of the light.")],
                        ],
                        &[
                            &[Inline::Text("proximity")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("120.0")],
                            &[Inline::Text(
                                "How far from the card, in px, the edge starts to light up.",
                            )],
                        ],
                        &[
                            &[Inline::Text("spread")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("70.0")],
                            &[Inline::Text(
                                "Half the width of the lit stretch of border, in degrees around the card.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes for the card, such as its padding.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The card content.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::List(&[
                &[Inline::Text(
                    "The light follows a mouse only. Touch and pen leave the card as it is.",
                )],
                &[Inline::Text(
                    "The card listens to the pointer only while it is on screen or close to it.",
                )],
                &[Inline::Text(
                    "The lit edge turns on a spring with no bounce and brightens as the pointer gets closer. The wash fades in over 300ms and out over 150ms.",
                )],
                &[Inline::Text(
                    "With reduced motion the edge sits exactly where the pointer is, with no spring. It still fades.",
                )],
                &[Inline::Text(
                    "The light layers are decorative and hidden from assistive technology.",
                )],
            ]),
        ],
    },
    DocsPage {
        slug: "magnetic",
        title: "Magnetic - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "magnetic",
                label: "Magnetic",
                children: &[Inline::Text("Magnetic")],
            },
            Block::Paragraph(&[Inline::Text(
                "A magnetic effect for elements that allows them to be attracted to the mouse cursor.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "magnetic-basic",
                    label: "Magnetic Basic",
                    children: &[Inline::Text("Magnetic Basic")],
                },
                Block::Preview(Example {
                    name: "magnetic-basic",
                    title: "Magnetic basic",
                    file: "docs/magnetic/magnetic_basic.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "magnetic-nested",
                    label: "Magnetic Nested",
                    children: &[Inline::Text("Magnetic Nested")],
                },
                Block::ByFlavour(ByFlavour {
                    leptos: &[Block::Paragraph(&[
                        Inline::Text(
                            "You can nest the Magnetic component to create a more complex effect. Here we use ",
                        ),
                        Inline::Code("action_area=MagneticActionArea::Global"),
                        Inline::Text(
                            " to make the magnetic effect apply to the global area. We also use custom range to make the magnetic effect apply to a larger area.",
                        ),
                    ])],
                    dioxus: &[Block::Paragraph(&[
                        Inline::Text(
                            "You can nest the Magnetic component to create a more complex effect. Here we use ",
                        ),
                        Inline::Code("action_area: MagneticActionArea::Global"),
                        Inline::Text(
                            " to make the magnetic effect apply to the global area. We also use custom range to make the magnetic effect apply to a larger area.",
                        ),
                    ])],
                }),
                Block::Preview(Example {
                    name: "magnetic-nested",
                    title: "Magnetic nested",
                    file: "docs/magnetic/magnetic_nested.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-magnetic",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/magnetic.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "magnetic",
                label: "Magnetic",
                children: &[Inline::Text("Magnetic")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text(
                                "The child elements to be displayed within the magnetic effect.",
                            )],
                        ],
                        &[
                            &[Inline::Text("intensity")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.6")],
                            &[Inline::Text(
                                "The strength of the magnetic effect, scaling the distance effect.",
                            )],
                        ],
                        &[
                            &[Inline::Text("range")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("100.0")],
                            &[Inline::Text(
                                "The effective range in pixels within which the magnetic effect is applied.",
                            )],
                        ],
                        &[
                            &[Inline::Text("action_area")],
                            &[Inline::Text("MagneticActionArea")],
                            &[Inline::Text("MagneticActionArea::Itself")],
                            &[Inline::Text(
                                "Determines whether the magnetic effect is triggered by the component, its parent, or globally.",
                            )],
                        ],
                        &[
                            &[Inline::Text("spring_options")],
                            &[Inline::Text("SpringOptions")],
                            &[Inline::Text("SpringOptions::physical(26.7, 4.1, 0.2)")],
                            &[Inline::Text(
                                "The spring options to be used for the magnetic effect.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The child elements to be displayed within the magnetic effect.",
                            )],
                        ],
                        &[
                            &[Inline::Text("intensity")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.6")],
                            &[Inline::Text(
                                "The strength of the magnetic effect, scaling the distance effect.",
                            )],
                        ],
                        &[
                            &[Inline::Text("range")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("100.0")],
                            &[Inline::Text(
                                "The effective range in pixels within which the magnetic effect is applied.",
                            )],
                        ],
                        &[
                            &[Inline::Text("action_area")],
                            &[Inline::Text("MagneticActionArea")],
                            &[Inline::Text("MagneticActionArea::Itself")],
                            &[Inline::Text(
                                "Determines whether the magnetic effect is triggered by the component, its parent, or globally.",
                            )],
                        ],
                        &[
                            &[Inline::Text("spring_options")],
                            &[Inline::Text("SpringOptions")],
                            &[Inline::Text("SpringOptions::physical(26.7, 4.1, 0.2)")],
                            &[Inline::Text(
                                "The spring options to be used for the magnetic effect.",
                            )],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "magnified-doc",
        title: "Magnified Doc - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "magnified-doc",
                label: "Magnified Doc",
                children: &[Inline::Text("Magnified Doc")],
            },
            Block::Paragraph(&[Inline::Text(
                "A dock of icons that magnify near the pointer and switch the content of the stage above them.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "workspace",
                    label: "Workspace",
                    children: &[Inline::Text("Workspace")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Each icon is a tab. The stage shows live content per app, and the dot under the icon marks the open one.",
                )]),
                Block::Preview(Example {
                    name: "magnified-doc-workspace",
                    title: "Magnified doc workspace",
                    file: "docs/magnified_doc/magnified_doc_workspace.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "wallpapers",
                    label: "Wallpapers",
                    children: &[Inline::Text("Wallpapers")],
                },
                Block::Paragraph(&[
                    Inline::Text(
                        "Images work as icons too. The stage wipes to the chosen wallpaper with ",
                    ),
                    Inline::Code("transition='clip'"),
                    Inline::Text("."),
                ]),
                Block::Preview(Example {
                    name: "magnified-doc-wallpapers",
                    title: "Magnified doc wallpapers",
                    file: "docs/magnified_doc/magnified_doc_wallpapers.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-magnified-doc",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project-it-builds-on-image_tabsrs-which-goes-next-to-it",
                        label: "Copy and paste the following code into your project. It builds on image_tabs.rs, which goes next to it.",
                        children: &[
                            Inline::Text(
                                "Copy and paste the following code into your project. It builds on ",
                            ),
                            Inline::Code("image_tabs.rs"),
                            Inline::Text(", which goes next to it."),
                        ],
                    },
                    Block::Source {
                        file: "core/magnified_doc.rs",
                    },
                    Block::Source {
                        file: "core/image_tabs.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "magnifieddoc",
                label: "MagnifiedDoc",
                children: &[Inline::Text("MagnifiedDoc")],
            },
            Block::Paragraph(&[
                Inline::Text("Takes the props of "),
                Inline::Code("ImageTabs"),
                Inline::Text(" except "),
                Inline::Code("orientation"),
                Inline::Text(", which is always horizontal: "),
                Inline::Code("default_value"),
                Inline::Text(", "),
                Inline::Code("value"),
                Inline::Text(", "),
                Inline::Code("on_value_change"),
                Inline::Text(", "),
                Inline::Code("class"),
                Inline::Text(" and "),
                Inline::Code("children"),
                Inline::Text("."),
            ]),
            Block::Heading {
                level: 3,
                id: "magnifieddocdock",
                label: "MagnifiedDocDock",
                children: &[Inline::Text("MagnifiedDocDock")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes of the dock, laid over the bottom of the stage by default.",
                            )],
                        ],
                        &[
                            &[Inline::Text("magnification")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.6")],
                            &[Inline::Text(
                                "The scale of the icon right under the pointer.",
                            )],
                        ],
                        &[
                            &[Inline::Text("distance")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("120.0")],
                            &[Inline::Text(
                                "How far from the pointer, in pixels, the icons still grow.",
                            )],
                        ],
                        &[
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("The name of the dock.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[
                                Inline::Text("The "),
                                Inline::Code("MagnifiedDocItem"),
                                Inline::Text(" elements."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes of the dock, laid over the bottom of the stage by default.",
                            )],
                        ],
                        &[
                            &[Inline::Text("magnification")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.6")],
                            &[Inline::Text(
                                "The scale of the icon right under the pointer.",
                            )],
                        ],
                        &[
                            &[Inline::Text("distance")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("120.0")],
                            &[Inline::Text(
                                "How far from the pointer, in pixels, the icons still grow.",
                            )],
                        ],
                        &[
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("The name of the dock.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[
                                Inline::Text("The "),
                                Inline::Code("MagnifiedDocItem"),
                                Inline::Text(" elements."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "magnifieddocitem",
                label: "MagnifiedDocItem",
                children: &[Inline::Text("MagnifiedDocItem")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The value of the panel it opens.")],
                        ],
                        &[
                            &[Inline::Text("label")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text(
                                "The name shown above the icon and read by assistive technology.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional classes of the icon tile.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("An icon or an image.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The value of the panel it opens.")],
                        ],
                        &[
                            &[Inline::Text("label")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text(
                                "The name shown above the icon and read by assistive technology.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional classes of the icon tile.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("An icon or an image.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "magnifieddocstage-magnifieddocpanel-magnifieddocimage",
                label: "MagnifiedDocStage, MagnifiedDocPanel, MagnifiedDocImage",
                children: &[Inline::Text(
                    "MagnifiedDocStage, MagnifiedDocPanel, MagnifiedDocImage",
                )],
            },
            Block::Paragraph(&[
                Inline::Text("The same parts as "),
                Inline::Code("ImageTabsFrame"),
                Inline::Text(", "),
                Inline::Code("ImageTabsPanel"),
                Inline::Text(" and "),
                Inline::Code("ImageTabsImage"),
                Inline::Text(": the stage takes "),
                Inline::Code("transition"),
                Inline::Text(" (a fade or a clip), a panel takes a "),
                Inline::Code("value"),
                Inline::Text(" and any content, an image takes "),
                Inline::Code("value"),
                Inline::Text(", "),
                Inline::Code("src"),
                Inline::Text(" and "),
                Inline::Code("alt"),
                Inline::Text("."),
            ]),
        ],
    },
    DocsPage {
        slug: "marquee",
        title: "Marquee - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "marquee",
                label: "Marquee",
                children: &[Inline::Text("Marquee")],
            },
            Block::Paragraph(&[Inline::Text(
                "A loop of logos, chips or cards that runs on a CSS animation, so it keeps its pace while the page is busy.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "wordmarks",
                    label: "Wordmarks",
                    children: &[Inline::Text("Wordmarks")],
                },
                Block::Preview(Example {
                    name: "marquee-wordmarks",
                    title: "Marquee wordmarks",
                    file: "docs/marquee/marquee_wordmarks.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "two-rows-in-opposite-directions",
                    label: "Two rows in opposite directions",
                    children: &[Inline::Text("Two rows in opposite directions")],
                },
                Block::Preview(Example {
                    name: "marquee-rows",
                    title: "Marquee rows",
                    file: "docs/marquee/marquee_rows.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "vertical",
                    label: "Vertical",
                    children: &[Inline::Text("Vertical")],
                },
                Block::Preview(Example {
                    name: "marquee-vertical",
                    title: "Marquee vertical",
                    file: "docs/marquee/marquee_vertical.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-marquee",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/marquee.rs",
                    },
                    Block::Step {
                        id: "add-the-marquee-keyframes-to-your-css-if-your-project-does-not-use-the-ndeko-theme",
                        label: "Add the marquee keyframes to your CSS if your project does not use the Ndeko theme.",
                        children: &[Inline::Text(
                            "Add the marquee keyframes to your CSS if your project does not use the Ndeko theme.",
                        )],
                    },
                    Block::Code {
                        code: "@theme {\n  --animate-marquee: marquee var(--marquee-duration, 40s) linear infinite;\n  --animate-marquee-y: marquee-y var(--marquee-duration, 60s) linear infinite;\n\n@keyframes marquee {\nto {\ntranslate: -50% 0;\n}\n}\n\n@keyframes marquee-y {\nto {\ntranslate: 0 -50%;\n}\n}\n}",
                        language: "css",
                        class: "",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "marquee",
                label: "Marquee",
                children: &[Inline::Text("Marquee")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("ChildrenFn")],
                            &[],
                            &[Inline::Text("The items of one loop.")],
                        ],
                        &[
                            &[Inline::Text("direction")],
                            &[Inline::Text("MarqueeDirection")],
                            &[Inline::Text("MarqueeDirection::Horizontal")],
                            &[Inline::Text(
                                "The axis of the loop. A vertical marquee needs a height.",
                            )],
                        ],
                        &[
                            &[Inline::Text("reverse")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Runs the loop the other way.")],
                        ],
                        &[
                            &[Inline::Text("pause_on_hover")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Pauses under the pointer and while an item inside has focus.",
                            )],
                        ],
                        &[
                            &[Inline::Text("gap")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("16.0")],
                            &[Inline::Text("The space between items, in pixels.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("Option<f64>")],
                            &[],
                            &[Inline::Text(
                                "Seconds for one loop. Without it, the theme default applies: 40 seconds across, 60 down.",
                            )],
                        ],
                        &[
                            &[Inline::Text("repeat")],
                            &[Inline::Text("usize")],
                            &[Inline::Text("2")],
                            &[Inline::Text(
                                "Copies of the items in each half of the loop. Raise it when one copy is narrower than the container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("fade")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text("Fades the items out at both edges.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the container.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("direction")],
                            &[Inline::Text("MarqueeDirection")],
                            &[Inline::Text("MarqueeDirection::Horizontal")],
                            &[Inline::Text(
                                "The axis of the loop. A vertical marquee needs a height.",
                            )],
                        ],
                        &[
                            &[Inline::Text("reverse")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Runs the loop the other way.")],
                        ],
                        &[
                            &[Inline::Text("pause_on_hover")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Pauses under the pointer and while an item inside has focus.",
                            )],
                        ],
                        &[
                            &[Inline::Text("gap")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("16.0")],
                            &[Inline::Text("The space between items, in pixels.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("Option<f64>")],
                            &[],
                            &[Inline::Text(
                                "Seconds for one loop. Without it, the theme default applies: 40 seconds across, 60 down.",
                            )],
                        ],
                        &[
                            &[Inline::Text("repeat")],
                            &[Inline::Text("usize")],
                            &[Inline::Text("2")],
                            &[Inline::Text(
                                "Copies of the items in each half of the loop. Raise it when one copy is narrower than the container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("fade")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text("Fades the items out at both edges.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the container.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The items of one loop.")],
                        ],
                    ],
                }],
            }),
            Block::Paragraph(&[Inline::Text(
                "Only the first copy is read by screen readers and reached with the keyboard; the copies are hidden from both. Under reduced motion the loop stops: a horizontal marquee shows one copy, wrapped and centred, and a vertical one shows its first items.",
            )]),
            Block::Paragraph(&[Inline::Text(
                "Marquees are ambient motion: keep them on marketing pages, never inside the application.",
            )]),
            Block::Heading {
                level: 3,
                id: "compared-with-infinite-slider",
                label: "Compared with Infinite Slider",
                children: &[Inline::Text("Compared with Infinite Slider")],
            },
            Block::Paragraph(&[
                Inline::Text(
                    "Infinite Slider moves its row from code, measures it, and can slow down smoothly under the pointer with ",
                ),
                Inline::Code("speed_on_hover"),
                Inline::Text(
                    ". Marquee hands the loop to the browser, so it stays smooth when the page is busy, and it pauses under the pointer. Prefer Marquee for a constant loop and Infinite Slider when the speed has to change.",
                ),
            ]),
        ],
    },
    DocsPage {
        slug: "masonry-grid",
        title: "Masonry Grid - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "masonry-grid",
                label: "Masonry Grid",
                children: &[Inline::Text("Masonry Grid")],
            },
            Block::Paragraph(&[Inline::Text(
                "A responsive masonry layout for items of different heights.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "images",
                    label: "Images",
                    children: &[Inline::Text("Images")],
                },
                Block::Paragraph(&[
                    Inline::Text(
                        "The default layout uses CSS columns: no code places the items, and they read down each column. ",
                    ),
                    Inline::Code("reveal_on_view"),
                    Inline::Text(
                        " lets each item rise into place once, the first time it comes into view.",
                    ),
                ]),
                Block::Preview(Example {
                    name: "masonry-grid-images",
                    title: "Masonry grid images",
                    file: "docs/masonry_grid/masonry_grid_images.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "mixed-cards",
                    label: "Mixed cards",
                    children: &[Inline::Text("Mixed cards")],
                },
                Block::ByFlavour(ByFlavour {
                    leptos: &[Block::Paragraph(&[
                        Inline::Code("layout=MasonryGridLayout::Balanced"),
                        Inline::Text(
                            " keeps the reading order from left to right: each item goes to the bottom of the shortest column. Use it when the order matters, as in a feed.",
                        ),
                    ])],
                    dioxus: &[Block::Paragraph(&[
                        Inline::Code("layout: MasonryGridLayout::Balanced"),
                        Inline::Text(
                            " keeps the reading order from left to right: each item goes to the bottom of the shortest column. Use it when the order matters, as in a feed.",
                        ),
                    ])],
                }),
                Block::Preview(Example {
                    name: "masonry-grid-mixed",
                    title: "Masonry grid mixed",
                    file: "docs/masonry_grid/masonry_grid_mixed.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-masonry-grid",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/masonry_grid.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "masonrygrid",
                label: "MasonryGrid",
                children: &[Inline::Text("MasonryGrid")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("items")],
                            &[Inline::Text("Signal<Vec<MasonryGridItem>>")],
                            &[],
                            &[Inline::Text("The items, each with a key.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes of the grid.")],
                        ],
                        &[
                            &[Inline::Text("layout")],
                            &[Inline::Text("Signal<MasonryGridLayout>")],
                            &[Inline::Text("MasonryGridLayout::Columns")],
                            &[Inline::Text(
                                "CSS columns read down each column; balanced keeps the order across the columns.",
                            )],
                        ],
                        &[
                            &[Inline::Text("column_width")],
                            &[Inline::Text("Signal<f64>")],
                            &[Inline::Text("220.0")],
                            &[Inline::Text(
                                "The narrowest a column may get, in pixels. It sets how many columns fit.",
                            )],
                        ],
                        &[
                            &[Inline::Text("max_columns")],
                            &[Inline::Text("Signal<usize>")],
                            &[Inline::Text("4")],
                            &[Inline::Text("The most columns, however wide the grid.")],
                        ],
                        &[
                            &[Inline::Text("gap")],
                            &[Inline::Text("Signal<f64>")],
                            &[Inline::Text("16.0")],
                            &[Inline::Text(
                                "The space between columns and between items, in pixels.",
                            )],
                        ],
                        &[
                            &[Inline::Text("reveal_on_view")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Each item fades and rises 12px in 320ms, once, when it first comes into view.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("items")],
                            &[Inline::Text("Vec<MasonryGridItem>")],
                            &[],
                            &[Inline::Text("The items, each with a key.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes of the grid.")],
                        ],
                        &[
                            &[Inline::Text("layout")],
                            &[Inline::Text("MasonryGridLayout")],
                            &[Inline::Text("MasonryGridLayout::Columns")],
                            &[Inline::Text(
                                "CSS columns read down each column; balanced keeps the order across the columns.",
                            )],
                        ],
                        &[
                            &[Inline::Text("column_width")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("220.0")],
                            &[Inline::Text(
                                "The narrowest a column may get, in pixels. It sets how many columns fit.",
                            )],
                        ],
                        &[
                            &[Inline::Text("max_columns")],
                            &[Inline::Text("usize")],
                            &[Inline::Text("4")],
                            &[Inline::Text("The most columns, however wide the grid.")],
                        ],
                        &[
                            &[Inline::Text("gap")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("16.0")],
                            &[Inline::Text(
                                "The space between columns and between items, in pixels.",
                            )],
                        ],
                        &[
                            &[Inline::Text("reveal_on_view")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Each item fades and rises 12px in 320ms, once, when it first comes into view.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Paragraph(&[Inline::Text(
                "The entrance is off by default: inside an application, content should not wait for the scroll to appear. Turn it on for marketing pages. Under reduced motion the items are always shown as they are. Items of the same row enter 40ms apart in the balanced layout.",
            )]),
            Block::Paragraph(&[Inline::Text(
                "The balanced layout measures the items once they are rendered, before the browser paints, and again when the number of columns changes. Give images a fixed aspect ratio so their height is known before they load.",
            )]),
        ],
    },
    DocsPage {
        slug: "morphing-dialog",
        title: "Morphing Dialog - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "morphing-dialog",
                label: "Morphing Dialog",
                children: &[Inline::Text("Morphing Dialog")],
            },
            Block::Paragraph(&[Inline::Text(
                "A dialog that uses layout animations to transition content into a focused view. It supports click-outside and escape key functionalities for closing.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "morphing-dialog-basic",
                    label: "Morphing Dialog Basic",
                    children: &[Inline::Text("Morphing Dialog Basic")],
                },
                Block::Preview(Example {
                    name: "morphing-dialog-basic-1",
                    title: "Morphing dialog basic 1",
                    file: "docs/morphing_dialog/morphing_dialog_basic_1.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "morphing-dialog-basic-2",
                    label: "Morphing Dialog Basic 2",
                    children: &[Inline::Text("Morphing Dialog Basic 2")],
                },
                Block::Preview(Example {
                    name: "morphing-dialog-basic-2",
                    title: "Morphing dialog basic 2",
                    file: "docs/morphing_dialog/morphing_dialog_basic_2.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "morphing-dialog-image",
                    label: "Morphing Dialog Image",
                    children: &[Inline::Text("Morphing Dialog Image")],
                },
                Block::Preview(Example {
                    name: "morphing-dialog-image",
                    title: "Morphing dialog image",
                    file: "docs/morphing_dialog/morphing_dialog_image.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-morphing-dialog",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/morphing_dialog.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "morphingdialog",
                label: "MorphingDialog",
                children: &[Inline::Text("MorphingDialog")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Signal<Transition>")],
                            &[Inline::Text("MORPH_TRANSITION")],
                            &[Inline::Text("Transition settings for animation effects.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text(
                                "The content of the dialog which could include triggers and content.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Transition")],
                            &[Inline::Text("MORPH_TRANSITION")],
                            &[Inline::Text("Transition settings for animation effects.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The content of the dialog which could include triggers and content.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "morphingdialogtrigger",
                label: "MorphingDialogTrigger",
                children: &[Inline::Text("MorphingDialogTrigger")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the trigger element.",
                            )],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Inline styles for the trigger element.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text(
                                "Content of the trigger, typically a string or formatted text.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the trigger element.",
                            )],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Inline styles for the trigger element.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "Content of the trigger, typically a string or formatted text.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "morphingdialogcontent",
                label: "MorphingDialogContent",
                children: &[Inline::Text("MorphingDialogContent")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the content container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Inline styles for the content container.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text(
                                "The content displayed within the dialog when it is open.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the content container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Inline styles for the content container.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The content displayed within the dialog when it is open.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "morphingdialogtitle",
                label: "MorphingDialogTitle",
                children: &[Inline::Text("MorphingDialogTitle")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the title element.")],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Inline styles for the title element.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("The title content of the dialog.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the title element.")],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Inline styles for the title element.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The title content of the dialog.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "morphingdialogsubtitle",
                label: "MorphingDialogSubtitle",
                children: &[Inline::Text("MorphingDialogSubtitle")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the subtitle element.")],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Inline styles for the subtitle element.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("The subtitle content of the dialog.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the subtitle element.")],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Inline styles for the subtitle element.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The subtitle content of the dialog.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "morphingdialogdescription",
                label: "MorphingDialogDescription",
                children: &[Inline::Text("MorphingDialogDescription")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for the description container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("disable_layout_animation")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "If true, disables layout animations for the description.",
                            )],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("Signal<MorphingDialogVariants>")],
                            &[],
                            &[Inline::Text(
                                "Variants for the animation states of the description.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("ChildrenFn")],
                            &[],
                            &[Inline::Text("The descriptive content of the dialog.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for the description container.",
                            )],
                        ],
                        &[
                            &[Inline::Text("disable_layout_animation")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "If true, disables layout animations for the description.",
                            )],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("MorphingDialogVariants")],
                            &[],
                            &[Inline::Text(
                                "Variants for the animation states of the description.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The descriptive content of the dialog.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "morphingdialogimage",
                label: "MorphingDialogImage",
                children: &[Inline::Text("MorphingDialogImage")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("src")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("Image source URL.")],
                        ],
                        &[
                            &[Inline::Text("alt")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("Alternative text for the image.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the image element.")],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Inline styles for the image element.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("src")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("Image source URL.")],
                        ],
                        &[
                            &[Inline::Text("alt")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("Alternative text for the image.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the image element.")],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Inline styles for the image element.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "morphingdialogclose",
                label: "MorphingDialogClose",
                children: &[Inline::Text("MorphingDialogClose")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the close button.")],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("Signal<MorphingDialogVariants>")],
                            &[],
                            &[Inline::Text(
                                "Variants for the animation states of the close button.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Option<ChildrenFn>")],
                            &[],
                            &[Inline::Text(
                                "Optional custom content for the close button, defaults to X icon.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the close button.")],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("MorphingDialogVariants")],
                            &[],
                            &[Inline::Text(
                                "Variants for the animation states of the close button.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Option<Element>")],
                            &[],
                            &[Inline::Text(
                                "Optional custom content for the close button, defaults to X icon.",
                            )],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "morphing-popover",
        title: "Morphing Popover - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "morphing-popover",
                label: "Morphing Popover",
                children: &[Inline::Text("Morphing Popover")],
            },
            Block::Paragraph(&[Inline::Text(
                "A popover that transforms from its trigger into the content using layout animations. It visually morphs instead of appearing as a separate element.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "morphing-popover-basic",
                    label: "Morphing popover basic",
                    children: &[Inline::Text("Morphing popover basic")],
                },
                Block::Preview(Example {
                    name: "morphing-popover-basic",
                    title: "Morphing popover basic",
                    file: "docs/morphing_popover/morphing_popover_basic.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "morphing-popover-with-custom-transition-variants",
                    label: "Morphing popover with custom transition variants",
                    children: &[Inline::Text(
                        "Morphing popover with custom transition variants",
                    )],
                },
                Block::Paragraph(&[
                    Inline::Text(
                        "You can pass a custom transition and variants to the popover with the ",
                    ),
                    Inline::Code("variants"),
                    Inline::Text(" and "),
                    Inline::Code("transition"),
                    Inline::Text(" props."),
                ]),
                Block::Preview(Example {
                    name: "morphing-popover-custom-transition-variants",
                    title: "Morphing popover custom transition variants",
                    file: "docs/morphing_popover/morphing_popover_custom_transition_variants.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "morphing-popover-with-textarea",
                    label: "Morphing popover with textarea",
                    children: &[Inline::Text("Morphing popover with textarea")],
                },
                Block::Preview(Example {
                    name: "morphing-popover-textarea",
                    title: "Morphing popover textarea",
                    file: "docs/morphing_popover/morphing_popover_textarea.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-morphing-popover",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/morphing_popover.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "morphingpopover",
                label: "MorphingPopover",
                children: &[Inline::Text("MorphingPopover")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Signal<Transition>")],
                            &[Inline::Text("Transition::spring(0.4, 0.1)")],
                            &[Inline::Text(
                                "Custom transition settings for the animations",
                            )],
                        ],
                        &[
                            &[Inline::Text("default_open")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Whether the popover is open by default")],
                        ],
                        &[
                            &[Inline::Text("open")],
                            &[Inline::Text("MaybeProp<bool>")],
                            &[],
                            &[Inline::Text("Controlled open state")],
                        ],
                        &[
                            &[Inline::Text("on_open_change")],
                            &[Inline::Text("Option<Callback<bool>>")],
                            &[],
                            &[Inline::Text("Callback fired when open state changes")],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("Signal<MorphingPopoverVariants>")],
                            &[],
                            &[Inline::Text("Custom variants for the animation")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Additional CSS classes")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text(
                                "The content of the popover (trigger and content)",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Transition")],
                            &[Inline::Text("Transition::spring(0.4, 0.1)")],
                            &[Inline::Text(
                                "Custom transition settings for the animations",
                            )],
                        ],
                        &[
                            &[Inline::Text("default_open")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Whether the popover is open by default")],
                        ],
                        &[
                            &[Inline::Text("open")],
                            &[Inline::Text("Option<bool>")],
                            &[],
                            &[Inline::Text("Controlled open state")],
                        ],
                        &[
                            &[Inline::Text("on_open_change")],
                            &[Inline::Text("Option<EventHandler<bool>>")],
                            &[],
                            &[Inline::Text("Callback fired when open state changes")],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("MorphingPopoverVariants")],
                            &[],
                            &[Inline::Text("Custom variants for the animation")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Additional CSS classes")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The content of the popover (trigger and content)",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "morphingpopovertrigger",
                label: "MorphingPopoverTrigger",
                children: &[Inline::Text("MorphingPopoverTrigger")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("as_child")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Whether to merge props onto the child element",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Additional CSS classes")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("The trigger element content")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("as_child")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Whether to merge props onto the child element",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Additional CSS classes")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The trigger element content")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "morphingpopovercontent",
                label: "MorphingPopoverContent",
                children: &[Inline::Text("MorphingPopoverContent")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Additional CSS classes")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("ChildrenFn")],
                            &[],
                            &[Inline::Text("The content to display in the popover")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Additional CSS classes")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The content to display in the popover")],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "motion-number",
        title: "Motion Number - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "motion-number",
                label: "Motion Number",
                children: &[Inline::Text("Motion Number")],
            },
            Block::Paragraph(&[Inline::Text(
                "A formatted number whose digits roll to their new value, upward when it grows and downward when it shrinks.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "price-with-a-plan-switch",
                    label: "Price with a plan switch",
                    children: &[Inline::Text("Price with a plan switch")],
                },
                Block::Preview(Example {
                    name: "motion-number-price",
                    title: "Motion number price",
                    file: "docs/motion_number/motion_number_price.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "counter",
                    label: "Counter",
                    children: &[Inline::Text("Counter")],
                },
                Block::Preview(Example {
                    name: "motion-number-counter",
                    title: "Motion number counter",
                    file: "docs/motion_number/motion_number_counter.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "compact-count",
                    label: "Compact count",
                    children: &[Inline::Text("Compact count")],
                },
                Block::Preview(Example {
                    name: "motion-number-followers",
                    title: "Motion number followers",
                    file: "docs/motion_number/motion_number_followers.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "signed-percent-change",
                    label: "Signed percent change",
                    children: &[Inline::Text("Signed percent change")],
                },
                Block::Preview(Example {
                    name: "motion-number-change",
                    title: "Motion number change",
                    file: "docs/motion_number/motion_number_change.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-number",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/motion_number.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "motionnumber",
                label: "MotionNumber",
                children: &[Inline::Text("MotionNumber")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("Signal<f64>")],
                            &[],
                            &[Inline::Text(
                                "The number to display. Digits roll when it changes; the first render shows it without motion.",
                            )],
                        ],
                        &[
                            &[Inline::Text("locale")],
                            &[Inline::Text("MaybeProp<NumberLocale>")],
                            &[],
                            &[Inline::Text(
                                "The locale the number is written for. Fixed by default so the server and the browser agree.",
                            )],
                        ],
                        &[
                            &[Inline::Text("format")],
                            &[Inline::Text("MaybeProp<NumberFormatOptions>")],
                            &[],
                            &[
                                Inline::Text("Formatting options, as "),
                                Inline::Code("Intl.NumberFormat"),
                                Inline::Text(
                                    " takes them: the style, the notation, the fraction digits and the sign.",
                                ),
                            ],
                        ],
                        &[
                            &[Inline::Text("prefix")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Text placed before the number and read with it.",
                            )],
                        ],
                        &[
                            &[Inline::Text("suffix")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Text placed after the number and read with it.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for the wrapper. The font size and weight are inherited.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("f64")],
                            &[],
                            &[Inline::Text(
                                "The number to display. Digits roll when it changes; the first render shows it without motion.",
                            )],
                        ],
                        &[
                            &[Inline::Text("locale")],
                            &[Inline::Text("NumberLocale")],
                            &[],
                            &[Inline::Text(
                                "The locale the number is written for. Fixed by default so the server and the browser agree.",
                            )],
                        ],
                        &[
                            &[Inline::Text("format")],
                            &[Inline::Text("NumberFormatOptions")],
                            &[],
                            &[
                                Inline::Text("Formatting options, as "),
                                Inline::Code("Intl.NumberFormat"),
                                Inline::Text(
                                    " takes them: the style, the notation, the fraction digits and the sign.",
                                ),
                            ],
                        ],
                        &[
                            &[Inline::Text("prefix")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Text placed before the number and read with it.",
                            )],
                        ],
                        &[
                            &[Inline::Text("suffix")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Text placed after the number and read with it.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for the wrapper. The font size and weight are inherited.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Paragraph(&[
                Inline::Text(
                    "Screen readers hear the formatted value once, never the rolling digits. Wrap a number that changes on a press in an ",
                ),
                Inline::Code("<output>"),
                Inline::Text(" to announce it. Under reduced motion the value changes instantly."),
            ]),
            Block::Heading {
                level: 3,
                id: "compared-with-sliding-number-and-animated-number",
                label: "Compared with Sliding Number and Animated Number",
                children: &[Inline::Text(
                    "Compared with Sliding Number and Animated Number",
                )],
            },
            Block::Paragraph(&[
                Inline::Text(
                    "Sliding Number takes a plain number and moves each digit on its own, so 19 to 20 rolls the last digit back from 9 to 0. Animated Number counts through every value in between. Motion Number writes the number as ",
                ),
                Inline::Code("Intl.NumberFormat"),
                Inline::Text(
                    " does, rolls every digit in the direction of the whole change, and slides its neighbours when a digit is added or removed.",
                ),
            ]),
        ],
    },
    DocsPage {
        slug: "orbiting-circles",
        title: "Orbiting Circles - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "orbiting-circles",
                label: "Orbiting Circles",
                children: &[Inline::Text("Orbiting Circles")],
            },
            Block::Paragraph(&[Inline::Text(
                "Items spread evenly on a circle that turns around a centre, for showing what connects to a product on a marketing page. Each orbit is one component; stack several with different radii and directions.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "two-orbits",
                    label: "Two orbits",
                    children: &[Inline::Text("Two orbits")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Three sources on a quick inner orbit, five on a slower outer one turning the other way.",
                )]),
                Block::Preview(Example {
                    name: "orbiting-circles-integrations",
                    title: "Orbiting circles integrations",
                    file: "docs/orbiting_circles/orbiting_circles_integrations.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "pause",
                    label: "Pause",
                    children: &[Inline::Text("Pause")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Avatars on one orbit, with a button that pauses them where they are.",
                )]),
                Block::Preview(Example {
                    name: "orbiting-circles-team",
                    title: "Orbiting circles team",
                    file: "docs/orbiting_circles/orbiting_circles_team.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-orbiting-circles",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/orbiting_circles.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "orbitingcircles",
                label: "OrbitingCircles",
                children: &[Inline::Text("OrbitingCircles")],
            },
            Block::Paragraph(&[
                Inline::Text("Draws one orbit centred in its container, which needs "),
                Inline::Code("position: relative"),
                Inline::Text(", a height and "),
                Inline::Code("overflow: hidden"),
                Inline::Text(". Every child becomes one item on the orbit."),
            ]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("items")],
                            &[Inline::Text("Vec<AnyView>")],
                            &[],
                            &[Inline::Text("What turns, evenly spread round the circle.")],
                        ],
                        &[
                            &[Inline::Text("radius")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("120.0")],
                            &[Inline::Text("The radius of the orbit, in px.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("24.0")],
                            &[Inline::Text("Seconds for one full turn.")],
                        ],
                        &[
                            &[Inline::Text("speed")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text(
                                "A multiplier on the speed: 2 turns twice as fast.",
                            )],
                        ],
                        &[
                            &[Inline::Text("reverse")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Whether the orbit turns anticlockwise.")],
                        ],
                        &[
                            &[Inline::Text("start_angle")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("-90.0")],
                            &[Inline::Text(
                                "Where the first item sits, in degrees. -90 is the top of the circle.",
                            )],
                        ],
                        &[
                            &[Inline::Text("icon_size")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("40.0")],
                            &[Inline::Text(
                                "The width and height of each item slot, in px.",
                            )],
                        ],
                        &[
                            &[Inline::Text("path")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Whether the orbit is drawn as a hairline circle.",
                            )],
                        ],
                        &[
                            &[Inline::Text("paused")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Whether the orbit stops where it is.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes for the orbit circle.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("items")],
                            &[Inline::Text("Vec<Element>")],
                            &[],
                            &[Inline::Text("What turns, evenly spread round the circle.")],
                        ],
                        &[
                            &[Inline::Text("radius")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("120.0")],
                            &[Inline::Text("The radius of the orbit, in px.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("24.0")],
                            &[Inline::Text("Seconds for one full turn.")],
                        ],
                        &[
                            &[Inline::Text("speed")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text(
                                "A multiplier on the speed: 2 turns twice as fast.",
                            )],
                        ],
                        &[
                            &[Inline::Text("reverse")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Whether the orbit turns anticlockwise.")],
                        ],
                        &[
                            &[Inline::Text("start_angle")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("-90.0")],
                            &[Inline::Text(
                                "Where the first item sits, in degrees. -90 is the top of the circle.",
                            )],
                        ],
                        &[
                            &[Inline::Text("icon_size")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("40.0")],
                            &[Inline::Text(
                                "The width and height of each item slot, in px.",
                            )],
                        ],
                        &[
                            &[Inline::Text("path")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Whether the orbit is drawn as a hairline circle.",
                            )],
                        ],
                        &[
                            &[Inline::Text("paused")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Whether the orbit stops where it is.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes for the orbit circle.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::List(&[
                    &[Inline::Text(
                        "The orbit turns with a CSS animation, so it keeps running smoothly while the page is busy. Each item turns the other way at the same pace and stays upright.",
                    )],
                    &[Inline::Text(
                        "With reduced motion the items stay where they are, evenly spread on the circle.",
                    )],
                    &[
                        Inline::Text("Orbiting items are usually decorative: give the container "),
                        Inline::Code("role=\"img\""),
                        Inline::Text(" and an "),
                        Inline::Code("aria-label"),
                        Inline::Text(" that says what the picture shows."),
                    ],
                ])],
                dioxus: &[Block::List(&[
                    &[Inline::Text(
                        "The orbit turns with a CSS animation, so it keeps running smoothly while the page is busy. Each item turns the other way at the same pace and stays upright.",
                    )],
                    &[Inline::Text(
                        "With reduced motion the items stay where they are, evenly spread on the circle.",
                    )],
                    &[
                        Inline::Text("Orbiting items are usually decorative: give the container "),
                        Inline::Code("role: \"img\""),
                        Inline::Text(" and an "),
                        Inline::Code("aria-label"),
                        Inline::Text(" that says what the picture shows."),
                    ],
                ])],
            }),
        ],
    },
    DocsPage {
        slug: "post-card",
        title: "Post Card - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "post-card",
                label: "Post Card",
                children: &[Inline::Text("Post Card")],
            },
            Block::Paragraph(&[Inline::Text(
                "A card in the shape of a post on a social network, for quoting a post on a marketing page or a changelog. Everything comes from props: the component never fetches a post and carries no network's logo, so it fits whatever network the post came from.",
            )]),
            Block::Paragraph(&[Inline::Text(
                "Only show posts that were really published, by people who agreed to it. The examples below are fictional and say so.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-post",
                    label: "Text post",
                    children: &[Inline::Text("Text post")],
                },
                Block::Paragraph(&[Inline::Text(
                    "A verified author, a hashtag picked out in the brand colour, and every count.",
                )]),
                Block::Preview(Example {
                    name: "post-card-text",
                    title: "Post card text",
                    file: "docs/post_card/post_card_text.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "with-pictures",
                    label: "With pictures",
                    children: &[Inline::Text("With pictures")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Two pictures side by side. The time links to the original post, and a count of one reads \"1 reply\".",
                )]),
                Block::Preview(Example {
                    name: "post-card-media",
                    title: "Post card media",
                    file: "docs/post_card/post_card_media.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-post-card",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "add-the-avatar-primitive-to-your-project",
                        label: "Add the Avatar primitive to your project.",
                        children: &[Inline::Text("Add the Avatar primitive to your project.")],
                    },
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/post_card.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "postcard",
                label: "PostCard",
                children: &[Inline::Text("PostCard")],
            },
            Block::Paragraph(&[
                Inline::Text("Renders an "),
                Inline::Code("<article>"),
                Inline::Text(
                    ". It has no state, so it renders on the server as well as in the browser. Other ",
                ),
                Inline::Code("article"),
                Inline::Text(" attributes pass through."),
            ]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("author")],
                            &[Inline::Text("Signal<PostAuthor>")],
                            &[],
                            &[
                                Inline::Text(
                                    "Who wrote the post. The handle is written without the ",
                                ),
                                Inline::Code("@"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("Signal<String>")],
                            &[],
                            &[Inline::Text(
                                "The post. Line breaks are kept; mentions, hashtags and links take the brand colour.",
                            )],
                        ],
                        &[
                            &[Inline::Text("date")],
                            &[Inline::Text("Signal<String>")],
                            &[],
                            &[Inline::Text(
                                "When it was posted. A string is read as an ISO date.",
                            )],
                        ],
                        &[
                            &[Inline::Text("media")],
                            &[Inline::Text("Signal<Vec<PostMedia>>")],
                            &[],
                            &[Inline::Text("Up to four pictures, laid out in a grid.")],
                        ],
                        &[
                            &[Inline::Text("counts")],
                            &[Inline::Text("Signal<PostCounts>")],
                            &[],
                            &[Inline::Text(
                                "Replies, reposts, likes, bookmarks and views. Missing counts are not shown.",
                            )],
                        ],
                        &[
                            &[Inline::Text("href")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "The address of the original post. The time becomes a link to it.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes for the card.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("author")],
                            &[Inline::Text("PostAuthor")],
                            &[],
                            &[
                                Inline::Text(
                                    "Who wrote the post. The handle is written without the ",
                                ),
                                Inline::Code("@"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text(
                                "The post. Line breaks are kept; mentions, hashtags and links take the brand colour.",
                            )],
                        ],
                        &[
                            &[Inline::Text("date")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text(
                                "When it was posted. A string is read as an ISO date.",
                            )],
                        ],
                        &[
                            &[Inline::Text("media")],
                            &[Inline::Text("Vec<PostMedia>")],
                            &[],
                            &[Inline::Text("Up to four pictures, laid out in a grid.")],
                        ],
                        &[
                            &[Inline::Text("counts")],
                            &[Inline::Text("PostCounts")],
                            &[],
                            &[Inline::Text(
                                "Replies, reposts, likes, bookmarks and views. Missing counts are not shown.",
                            )],
                        ],
                        &[
                            &[Inline::Text("href")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "The address of the original post. The time becomes a link to it.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes for the card.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::List(&[
                &[Inline::Text(
                    "Each count is read in full, with its singular when it is one: \"18 replies\", \"1 reply\".",
                )],
                &[Inline::Text(
                    "The verified mark is announced as \"Verified account\".",
                )],
                &[
                    Inline::Text("Every picture needs its own "),
                    Inline::Code("alt"),
                    Inline::Text(
                        " text. The avatar is decorative, since the name is right beside it.",
                    ),
                ],
                &[Inline::Text(
                    "The card does not move. When it is a link, only the time is, so the rest of the text can be selected.",
                )],
            ]),
        ],
    },
    DocsPage {
        slug: "progressive-blur",
        title: "Progressive blur - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "progressive-blur",
                label: "Progressive blur",
                children: &[Inline::Text("Progressive blur")],
            },
            Block::Paragraph(&[Inline::Text(
                "A Progressive Blur component creates a layered blur effect using motion and gradient masks. It progressively blurs layers based on direction and intensity, adding visual depth.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "progressive-blur-basic",
                    label: "Progressive blur basic",
                    children: &[Inline::Text("Progressive blur basic")],
                },
                Block::Preview(Example {
                    name: "progressive-blur-basic",
                    title: "Progressive blur basic",
                    file: "docs/progressive_blur/progressive_blur_basic.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "progressive-blur-with-hover",
                    label: "Progressive blur with hover",
                    children: &[Inline::Text("Progressive blur with hover")],
                },
                Block::Preview(Example {
                    name: "progressive-blur-hover",
                    title: "Progressive blur hover",
                    file: "docs/progressive_blur/progressive_blur_hover.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "progressive-blur-with-slider-and-different-directions",
                    label: "Progressive blur with slider and different directions",
                    children: &[Inline::Text(
                        "Progressive blur with slider and different directions",
                    )],
                },
                Block::Paragraph(&[
                    Inline::Text("You can change the direction of the blur effect with the "),
                    Inline::Code("direction"),
                    Inline::Text(" prop."),
                ]),
                Block::Preview(Example {
                    name: "progressive-blur-slider",
                    title: "Progressive blur slider",
                    file: "docs/progressive_blur/progressive_blur_slider.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "progressive-blur-over-a-scrolling-list",
                    label: "Progressive blur over a scrolling list",
                    children: &[Inline::Text("Progressive blur over a scrolling list")],
                },
                Block::Paragraph(&[
                    Inline::Code("blur_levels"),
                    Inline::Text(
                        " sets the blur of each layer in pixels. Levels that double (0.5, 1, 2, 4...) read as an even fade, since the eye judges blur by ratio rather than by pixels. Two blurs sit over the list, a short one at the top and a longer one at the bottom, and stay in place while the list scrolls.",
                    ),
                ]),
                Block::Preview(Example {
                    name: "progressive-blur-scroll",
                    title: "Progressive blur scroll",
                    file: "docs/progressive_blur/progressive_blur_scroll.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-progressive-blur",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/progressive_blur.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "progressiveblur",
                label: "ProgressiveBlur",
                children: &[Inline::Text("ProgressiveBlur")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("direction")],
                            &[Inline::Text("ProgressiveBlurDirection")],
                            &[Inline::Text("ProgressiveBlurDirection::Bottom")],
                            &[Inline::Text("The edge where the blur is strongest.")],
                        ],
                        &[
                            &[Inline::Text("blur_layers")],
                            &[Inline::Text("usize")],
                            &[Inline::Text("8")],
                            &[Inline::Text("The number of blur layers.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("The class name to apply to the component.")],
                        ],
                        &[
                            &[Inline::Text("blur_intensity")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.25")],
                            &[
                                Inline::Text("Pixels of blur added by each layer: layer n blurs "),
                                Inline::Code("n * blurIntensity"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("blur_levels")],
                            &[Inline::Text("&'static [f64]")],
                            &[],
                            &[
                                Inline::Text(
                                    "The blur of each layer, in pixels, from the clear side to the edge. Replaces ",
                                ),
                                Inline::Code("blur_layers"),
                                Inline::Text(" and "),
                                Inline::Code("blur_intensity"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("layer_style")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "More inline styles for each layer, such as its opacity and the transition that moves it.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("direction")],
                            &[Inline::Text("ProgressiveBlurDirection")],
                            &[Inline::Text("ProgressiveBlurDirection::Bottom")],
                            &[Inline::Text("The edge where the blur is strongest.")],
                        ],
                        &[
                            &[Inline::Text("blur_layers")],
                            &[Inline::Text("usize")],
                            &[Inline::Text("8")],
                            &[Inline::Text("The number of blur layers.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("The class name to apply to the component.")],
                        ],
                        &[
                            &[Inline::Text("blur_intensity")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.25")],
                            &[
                                Inline::Text("Pixels of blur added by each layer: layer n blurs "),
                                Inline::Code("n * blurIntensity"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("blur_levels")],
                            &[Inline::Text("&'static [f64]")],
                            &[],
                            &[
                                Inline::Text(
                                    "The blur of each layer, in pixels, from the clear side to the edge. Replaces ",
                                ),
                                Inline::Code("blur_layers"),
                                Inline::Text(" and "),
                                Inline::Code("blur_intensity"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("layer_style")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "More inline styles for each layer, such as its opacity and the transition that moves it.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Paragraph(&[
                Inline::Text(
                    "The blur is decorative and hidden from assistive technology. Put it over the content with ",
                ),
                Inline::Code("pointer-events-none"),
                Inline::Text(", so clicks and scrolling reach what is under it."),
            ]),
        ],
    },
    DocsPage {
        slug: "reorder-list",
        title: "Reorder List - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "reorder-list",
                label: "Reorder List",
                children: &[Inline::Text("Reorder List")],
            },
            Block::Paragraph(&[Inline::Text(
                "A list reordered by dragging a handle: the other rows make room as the dragged one passes, and buttons do the same from the keyboard.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "priorities",
                    label: "Priorities",
                    children: &[Inline::Text("Priorities")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Drag a row by its handle, or use the arrows at the end of each row.",
                )]),
                Block::Preview(Example {
                    name: "reorder-list-priorities",
                    title: "Reorder list priorities",
                    file: "docs/reorder_list/reorder_list_priorities.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "play-queue",
                    label: "Play queue",
                    children: &[Inline::Text("Play queue")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Rows can carry any content: here a length on the right, in tabular figures.",
                )]),
                Block::Preview(Example {
                    name: "reorder-list-queue",
                    title: "Reorder list queue",
                    file: "docs/reorder_list/reorder_list_queue.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "sidebar-order",
                    label: "Sidebar order",
                    children: &[Inline::Text("Sidebar order")],
                },
                Block::Paragraph(&[Inline::Text(
                    "A short list with icon tiles, for a settings page.",
                )]),
                Block::Preview(Example {
                    name: "reorder-list-sidebar",
                    title: "Reorder list sidebar",
                    file: "docs/reorder_list/reorder_list_sidebar.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-reorder-list",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/reorder_list.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "reorderlist",
                label: "ReorderList",
                children: &[Inline::Text("ReorderList")],
            },
            Block::Paragraph(&[
                Inline::Text("A controlled list: keep the items in a signal and set it from "),
                Inline::Code("on_reorder"),
                Inline::Text("."),
            ]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("items")],
                            &[Inline::Text("Signal<Vec<T>>")],
                            &[],
                            &[Inline::Text("The items, in their current order.")],
                        ],
                        &[
                            &[Inline::Text("on_reorder")],
                            &[Inline::Text("Callback<Vec<T>>")],
                            &[],
                            &[Inline::Text(
                                "Called with the new order after a drag step, a button press or a key.",
                            )],
                        ],
                        &[
                            &[Inline::Text("get_key")],
                            &[Inline::Text("Callback<T, String>")],
                            &[],
                            &[Inline::Text("A stable key for each item.")],
                        ],
                        &[
                            &[Inline::Text("get_label")],
                            &[Inline::Text("Callback<T, String>")],
                            &[],
                            &[Inline::Text(
                                "The name read in the move buttons and in the announcements.",
                            )],
                        ],
                        &[
                            &[Inline::Text("render_item")],
                            &[Inline::Text("Callback<T, AnyView>")],
                            &[],
                            &[Inline::Text(
                                "The content of a row, between the handle and the move buttons.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes for the list.")],
                        ],
                        &[
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("The name of the list.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("items")],
                            &[Inline::Text("Vec<T>")],
                            &[],
                            &[Inline::Text("The items, in their current order.")],
                        ],
                        &[
                            &[Inline::Text("on_reorder")],
                            &[Inline::Text("EventHandler<Vec<T>>")],
                            &[],
                            &[Inline::Text(
                                "Called with the new order after a drag step, a button press or a key.",
                            )],
                        ],
                        &[
                            &[Inline::Text("get_key")],
                            &[Inline::Text("Callback<T, String>")],
                            &[],
                            &[Inline::Text("A stable key for each item.")],
                        ],
                        &[
                            &[Inline::Text("get_label")],
                            &[Inline::Text("Callback<T, String>")],
                            &[],
                            &[Inline::Text(
                                "The name read in the move buttons and in the announcements.",
                            )],
                        ],
                        &[
                            &[Inline::Text("render_item")],
                            &[Inline::Text("Callback<T, Element>")],
                            &[],
                            &[Inline::Text(
                                "The content of a row, between the handle and the move buttons.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes for the list.")],
                        ],
                        &[
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("The name of the list.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::List(&[
                &[Inline::Text(
                    "Three ways to move a row: drag the handle; press the move up or move down button; or focus the row, press Space to pick it up, the arrow keys to move it, Space to drop it and Escape to put it back.",
                )],
                &[Inline::Text(
                    "Each move is announced with the new position, for example \"Low Tide moved to position 2 of 5\". A drag is announced once, when it ends.",
                )],
                &[Inline::Text(
                    "The first row's move up button and the last row's move down button stay focusable but do nothing, so focus never jumps away after a move.",
                )],
                &[Inline::Text(
                    "Rows settle on a spring with no bounce, and the dragged row lifts slightly. The list holds the row near its ends with a little give. With reduced motion, rows change place at once and the dragged row does not lift.",
                )],
            ]),
        ],
    },
    DocsPage {
        slug: "safari",
        title: "Safari - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "safari",
                label: "Safari",
                children: &[Inline::Text("Safari")],
            },
            Block::Paragraph(&[Inline::Text(
                "A macOS browser window drawn in CSS around a picture, a video or live UI. The chrome follows the theme, stays sharp at any size and gives way gracefully when the window gets narrow.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "picture",
                    label: "Picture",
                    children: &[Inline::Text("Picture")],
                },
                Block::Preview(Example {
                    name: "safari-picture",
                    title: "Safari picture",
                    file: "docs/safari/safari_picture.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "live-ui",
                    label: "Live UI",
                    children: &[Inline::Text("Live UI")],
                },
                Block::Paragraph(&[
                    Inline::Text(
                        "A block rendered inside the window, in the simple chrome. With a fixed ",
                    ),
                    Inline::Code("aspect_ratio"),
                    Inline::Text(", the page scrolls inside the window like a real one."),
                ]),
                Block::Preview(Example {
                    name: "safari-block",
                    title: "Safari block",
                    file: "docs/safari/safari_block.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "changing-pages",
                    label: "Changing pages",
                    children: &[Inline::Text("Changing pages")],
                },
                Block::Paragraph(&[Inline::Text(
                    "When the picture changes, the new page fades in over the old one, so the window never flashes empty.",
                )]),
                Block::Preview(Example {
                    name: "safari-pages",
                    title: "Safari pages",
                    file: "docs/safari/safari_pages.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "dark-chrome",
                    label: "Dark chrome",
                    children: &[Inline::Text("Dark chrome")],
                },
                Block::Paragraph(&[
                    Inline::Text(
                        "The chrome reads the theme tokens. Wrap the window in an element with the ",
                    ),
                    Inline::Code("dark"),
                    Inline::Text(" class to show the dark chrome on a light page."),
                ]),
                Block::Preview(Example {
                    name: "safari-dark",
                    title: "Safari dark",
                    file: "docs/safari/safari_dark.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "hero-arrangement",
                    label: "Hero arrangement",
                    children: &[Inline::Text("Hero arrangement")],
                },
                Block::Paragraph(&[
                    Inline::Text("The browser, the "),
                    Inline::Link {
                        href: "/docs/iphone",
                        children: &[Inline::Text("iPhone")],
                    },
                    Inline::Text(" and the "),
                    Inline::Link {
                        href: "/docs/android",
                        children: &[Inline::Text("Android")],
                    },
                    Inline::Text(" phone composed for a landing page."),
                ]),
                Block::Preview(Example {
                    name: "devices-hero",
                    title: "Devices hero",
                    file: "docs/safari/devices_hero.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-safari",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/safari.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "safari",
                label: "Safari",
                children: &[Inline::Text("Safari")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("url")],
                            &[Inline::Text("Signal<String>")],
                            &[Inline::Text("\"example.com\"")],
                            &[Inline::Text(
                                "The address in the field. The protocol and a trailing slash are left out, as Safari shows them.",
                            )],
                        ],
                        &[
                            &[Inline::Text("image_src")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "A picture for the page, covering the content area from the top.",
                            )],
                        ],
                        &[
                            &[Inline::Text("video_src")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text("A muted looping video for the page. It wins over "),
                                Inline::Code("image_src"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("alt")],
                            &[Inline::Text("Signal<String>")],
                            &[],
                            &[
                                Inline::Text(
                                    "The text alternative of the picture or the video. Leave it empty when ",
                                ),
                                Inline::Code("label"),
                                Inline::Text(" already says what the window shows."),
                            ],
                        ],
                        &[
                            &[Inline::Text("mode")],
                            &[Inline::Text("Signal<SafariMode>")],
                            &[Inline::Text("SafariMode::Full")],
                            &[
                                Inline::Code("full"),
                                Inline::Text(
                                    " draws the sidebar, back, forward, share, new tab and tab overview buttons; ",
                                ),
                                Inline::Code("simple"),
                                Inline::Text(" keeps the address only."),
                            ],
                        ],
                        &[
                            &[Inline::Text("aspect_ratio")],
                            &[Inline::Text("MaybeProp<f64>")],
                            &[],
                            &[Inline::Text(
                                "Width over height of the content area. Without it, live UI sets the height of the window.",
                            )],
                        ],
                        &[
                            &[Inline::Text("label")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("The accessible name of the figure.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for the window. Its width sets the size.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Option<Children>")],
                            &[],
                            &[Inline::Text(
                                "Live UI for the page, drawn above the picture or the video when both are given.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("url")],
                            &[Inline::Text("String")],
                            &[Inline::Text("\"example.com\"")],
                            &[Inline::Text(
                                "The address in the field. The protocol and a trailing slash are left out, as Safari shows them.",
                            )],
                        ],
                        &[
                            &[Inline::Text("image_src")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "A picture for the page, covering the content area from the top.",
                            )],
                        ],
                        &[
                            &[Inline::Text("video_src")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text("A muted looping video for the page. It wins over "),
                                Inline::Code("image_src"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("alt")],
                            &[Inline::Text("String")],
                            &[],
                            &[
                                Inline::Text(
                                    "The text alternative of the picture or the video. Leave it empty when ",
                                ),
                                Inline::Code("label"),
                                Inline::Text(" already says what the window shows."),
                            ],
                        ],
                        &[
                            &[Inline::Text("mode")],
                            &[Inline::Text("SafariMode")],
                            &[Inline::Text("SafariMode::Full")],
                            &[
                                Inline::Code("full"),
                                Inline::Text(
                                    " draws the sidebar, back, forward, share, new tab and tab overview buttons; ",
                                ),
                                Inline::Code("simple"),
                                Inline::Text(" keeps the address only."),
                            ],
                        ],
                        &[
                            &[Inline::Text("aspect_ratio")],
                            &[Inline::Text("Option<f64>")],
                            &[],
                            &[Inline::Text(
                                "Width over height of the content area. Without it, live UI sets the height of the window.",
                            )],
                        ],
                        &[
                            &[Inline::Text("label")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("The accessible name of the figure.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for the window. Its width sets the size.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Option<Element>")],
                            &[],
                            &[Inline::Text(
                                "Live UI for the page, drawn above the picture or the video when both are given.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Paragraph(&[
                Inline::Text("The window is a "),
                Inline::Code("figure"),
                Inline::Text(" named by "),
                Inline::Code("label"),
                Inline::Text(
                    "; the chrome is decorative and hidden from assistive technologies. The traffic lights, the toolbar glyphs and the address are drawn at their real size, so a window narrower than 36rem hides the sidebar and share buttons, and one narrower than 28rem keeps only back and the address.",
                ),
            ]),
            Block::Paragraph(&[
                Inline::Text("When "),
                Inline::Code("image_src"),
                Inline::Text(" or "),
                Inline::Code("video_src"),
                Inline::Text(
                    " changes, the new page fades in over the old one in 240ms. Under reduced motion the fade stays, the video does not play by itself and shows its controls instead.",
                ),
            ]),
        ],
    },
    DocsPage {
        slug: "scroll-animation",
        title: "Scroll Animation - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "scroll-animation",
                label: "Scroll Animation",
                children: &[Inline::Text("Scroll Animation")],
            },
            Block::Paragraph(&[Inline::Text(
                "Reveals that play once when an element scrolls into view, and a parallax layer that drifts with the scroll.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "presets",
                    label: "Presets",
                    children: &[Inline::Text("Presets")],
                },
                Block::Preview(Example {
                    name: "scroll-animation-presets",
                    title: "Scroll animation presets",
                    file: "docs/scroll_animation/scroll_animation_presets.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "parallax-layer",
                    label: "Parallax layer",
                    children: &[Inline::Text("Parallax layer")],
                },
                Block::Preview(Example {
                    name: "scroll-animation-parallax",
                    title: "Scroll animation parallax",
                    file: "docs/scroll_animation/scroll_animation_parallax.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-scroll-animation",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/scroll_animation.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Paragraph(&[Inline::Text(
                "Wrap one element per reveal and keep them apart, so only one thing moves at a time. With reduced motion, every element is in place from the start and the parallax layer stays still.",
            )]),
            Block::Heading {
                level: 3,
                id: "scrollanimation",
                label: "ScrollAnimation",
                children: &[Inline::Text("ScrollAnimation")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("The element to reveal.")],
                        ],
                        &[
                            &[Inline::Text("preset")],
                            &[Inline::Text("ScrollAnimationPreset")],
                            &[Inline::Text("ScrollAnimationPreset::FadeUp")],
                            &[Inline::Text(
                                "Rise 16px and fade in, grow from 96% and fade in, or uncover from the bottom edge.",
                            )],
                        ],
                        &[
                            &[Inline::Text("delay")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[Inline::Text("Delay before the reveal, in seconds.")],
                        ],
                        &[
                            &[Inline::Text("amount")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.3")],
                            &[Inline::Text(
                                "The share of the element that must be visible before it plays.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the wrapper.")],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<NodeRef<Div>>")],
                            &[],
                            &[Inline::Text(
                                "The scrolling element, when it is not the page.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("preset")],
                            &[Inline::Text("ScrollAnimationPreset")],
                            &[Inline::Text("ScrollAnimationPreset::FadeUp")],
                            &[Inline::Text(
                                "Rise 16px and fade in, grow from 96% and fade in, or uncover from the bottom edge.",
                            )],
                        ],
                        &[
                            &[Inline::Text("delay")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[Inline::Text("Delay before the reveal, in seconds.")],
                        ],
                        &[
                            &[Inline::Text("amount")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.3")],
                            &[Inline::Text(
                                "The share of the element that must be visible before it plays.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the wrapper.")],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<ScrollContainer>")],
                            &[],
                            &[Inline::Text(
                                "The scrolling element, when it is not the page.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The element to reveal.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "scrollparallax",
                label: "ScrollParallax",
                children: &[Inline::Text("ScrollParallax")],
            },
            Block::Paragraph(&[Inline::Text(
                "A frame that clips a layer, which drifts against the scroll while the frame crosses the view.",
            )]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text(
                                "The content of the layer, usually an image that fills it.",
                            )],
                        ],
                        &[
                            &[Inline::Text("strength")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("40.0")],
                            &[Inline::Text(
                                "How far the layer drifts each way, in pixels. A negative value moves it with the scroll instead.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes of the frame. Give it a size, for instance an aspect ratio.",
                            )],
                        ],
                        &[
                            &[Inline::Text("layer_class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes of the moving layer.")],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<NodeRef<Div>>")],
                            &[],
                            &[Inline::Text(
                                "The scrolling element, when it is not the page. It needs a non-static position.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("strength")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("40.0")],
                            &[Inline::Text(
                                "How far the layer drifts each way, in pixels. A negative value moves it with the scroll instead.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes of the frame. Give it a size, for instance an aspect ratio.",
                            )],
                        ],
                        &[
                            &[Inline::Text("layer_class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes of the moving layer.")],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<ScrollContainer>")],
                            &[],
                            &[Inline::Text(
                                "The scrolling element, when it is not the page. It needs a non-static position.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The content of the layer, usually an image that fills it.",
                            )],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "scroll-progress",
        title: "Scroll Progress - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "scroll-progress",
                label: "Scroll Progress",
                children: &[Inline::Text("Scroll Progress")],
            },
            Block::Paragraph(&[Inline::Text("Animated scroll progress for your web pages.")]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "scroll-progress-basic",
                    label: "Scroll Progress Basic",
                    children: &[Inline::Text("Scroll Progress Basic")],
                },
                Block::Preview(Example {
                    name: "scroll-progress-basic-1",
                    title: "Scroll progress basic 1",
                    file: "docs/scroll_progress/scroll_progress_basic_1.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "scroll-progress-navigation",
                    label: "Scroll Progress Navigation",
                    children: &[Inline::Text("Scroll Progress Navigation")],
                },
                Block::Preview(Example {
                    name: "scroll-progress-basic-2",
                    title: "Scroll progress basic 2",
                    file: "docs/scroll_progress/scroll_progress_basic_2.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "scroll-progress-gradient",
                    label: "Scroll Progress Gradient",
                    children: &[Inline::Text("Scroll Progress Gradient")],
                },
                Block::Preview(Example {
                    name: "scroll-progress-basic-3",
                    title: "Scroll progress basic 3",
                    file: "docs/scroll_progress/scroll_progress_basic_3.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-scroll-progress",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/scroll_progress.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "scrollprogress",
                label: "ScrollProgress",
                children: &[Inline::Text("ScrollProgress")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the scroll progress.",
                            )],
                        ],
                        &[
                            &[Inline::Text("spring_options")],
                            &[Inline::Text("SpringOptions")],
                            &[Inline::Text("SpringOptions::NONE")],
                            &[Inline::Text(
                                "Optional spring options for the scroll progress animation.",
                            )],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<NodeRef<Div>>")],
                            &[],
                            &[Inline::Text(
                                "Optional Ref object for the container element.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the scroll progress.",
                            )],
                        ],
                        &[
                            &[Inline::Text("spring_options")],
                            &[Inline::Text("SpringOptions")],
                            &[Inline::Text("SpringOptions::NONE")],
                            &[Inline::Text(
                                "Optional spring options for the scroll progress animation.",
                            )],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<ScrollContainer>")],
                            &[],
                            &[Inline::Text(
                                "Optional Ref object for the container element.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "credit",
                label: "Credit",
                children: &[Inline::Text("Credit")],
            },
            Block::Paragraph(&[
                Inline::Text("Initiated by "),
                Inline::Link {
                    href: "https://github.com/bhataasim1",
                    children: &[Inline::Text("@bhataasim1")],
                },
            ]),
        ],
    },
    DocsPage {
        slug: "scroll-text",
        title: "Scroll Text - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "scroll-text",
                label: "Scroll Text",
                children: &[Inline::Text("Scroll Text")],
            },
            Block::Paragraph(&[Inline::Text(
                "Text that reveals as it scrolls through the viewport, following the scroll position. Scroll the page to play the examples.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "by-word",
                    label: "By word",
                    children: &[Inline::Text("By word")],
                },
                Block::Preview(Example {
                    name: "scroll-text-word",
                    title: "Scroll text word",
                    file: "docs/scroll_text/scroll_text_word.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "by-character",
                    label: "By character",
                    children: &[Inline::Text("By character")],
                },
                Block::Preview(Example {
                    name: "scroll-text-character",
                    title: "Scroll text character",
                    file: "docs/scroll_text/scroll_text_character.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "highlight",
                    label: "Highlight",
                    children: &[Inline::Text("Highlight")],
                },
                Block::Preview(Example {
                    name: "scroll-text-highlight",
                    title: "Scroll text highlight",
                    file: "docs/scroll_text/scroll_text_highlight.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-scroll-text",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/scroll_text.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "scrolltext",
                label: "ScrollText",
                children: &[Inline::Text("ScrollText")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The text.")],
                        ],
                        &[
                            &[Inline::Text("mode")],
                            &[Inline::Text("ScrollTextMode")],
                            &[Inline::Text("ScrollTextMode::Word")],
                            &[Inline::Text(
                                "Reveal word by word, character by character, or fill a highlight behind each line as it is read.",
                            )],
                        ],
                        &[
                            &[Inline::Text("as")],
                            &[Inline::Text("ScrollTextTag")],
                            &[Inline::Text("ScrollTextTag::P")],
                            &[
                                Inline::Text("The element to render. Use "),
                                Inline::Code("span"),
                                Inline::Text(" to reveal one phrase inside a paragraph."),
                            ],
                        ],
                        &[
                            &[Inline::Text("offset")],
                            &[Inline::Text("ScrollOffset")],
                            &[Inline::Text("[\"start 0.85\", \"end 0.5\"]")],
                            &[Inline::Text(
                                "When the reveal starts and ends: here it starts as the top of the text passes 85% of the viewport and ends when its bottom reaches the middle.",
                            )],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<NodeRef<Div>>")],
                            &[],
                            &[Inline::Text(
                                "A scrolling element to follow instead of the page. It needs a position other than static.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the text element.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The text.")],
                        ],
                        &[
                            &[Inline::Text("mode")],
                            &[Inline::Text("ScrollTextMode")],
                            &[Inline::Text("ScrollTextMode::Word")],
                            &[Inline::Text(
                                "Reveal word by word, character by character, or fill a highlight behind each line as it is read.",
                            )],
                        ],
                        &[
                            &[Inline::Text("as")],
                            &[Inline::Text("ScrollTextTag")],
                            &[Inline::Text("ScrollTextTag::P")],
                            &[
                                Inline::Text("The element to render. Use "),
                                Inline::Code("span"),
                                Inline::Text(" to reveal one phrase inside a paragraph."),
                            ],
                        ],
                        &[
                            &[Inline::Text("offset")],
                            &[Inline::Text("ScrollOffset")],
                            &[Inline::Text("[\"start 0.85\", \"end 0.5\"]")],
                            &[Inline::Text(
                                "When the reveal starts and ends: here it starts as the top of the text passes 85% of the viewport and ends when its bottom reaches the middle.",
                            )],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<ScrollContainer>")],
                            &[],
                            &[Inline::Text(
                                "A scrolling element to follow instead of the page. It needs a position other than static.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the text element.")],
                        ],
                    ],
                }],
            }),
            Block::Paragraph(&[Inline::Text(
                "The reveal follows the scroll position, so scrolling back hides the text again. Screen readers get the whole text at once. Under reduced motion the text shows fully and the highlight is already filled.",
            )]),
            Block::Paragraph(&[Inline::Text(
                "Scroll pieces belong on marketing pages. Keep the character mode for short headlines: every character follows the scroll on its own.",
            )]),
        ],
    },
    DocsPage {
        slug: "scroll-text-marquee",
        title: "Scroll Text Marquee - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "scroll-text-marquee",
                label: "Scroll Text Marquee",
                children: &[Inline::Text("Scroll Text Marquee")],
            },
            Block::Paragraph(&[Inline::Text(
                "A large line of text that loops sideways and speeds up with the scroll. Scroll the page to drive the examples.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "unidirectional",
                    label: "Unidirectional",
                    children: &[Inline::Text("Unidirectional")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Each row keeps its own direction and runs faster while the page scrolls, whichever way it scrolls.",
                )]),
                Block::Preview(Example {
                    name: "scroll-text-marquee-unidirectional",
                    title: "Scroll text marquee unidirectional",
                    file: "docs/scroll_text_marquee/scroll_text_marquee_unidirectional.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "bidirectional",
                    label: "Bidirectional",
                    children: &[Inline::Text("Bidirectional")],
                },
                Block::Paragraph(&[Inline::Text(
                    "The row turns around when the page scrolls up and keeps that direction until the page scrolls down again.",
                )]),
                Block::Preview(Example {
                    name: "scroll-text-marquee-bidirectional",
                    title: "Scroll text marquee bidirectional",
                    file: "docs/scroll_text_marquee/scroll_text_marquee_bidirectional.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-scroll-text-marquee",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/scroll_text_marquee.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "scrolltextmarquee",
                label: "ScrollTextMarquee",
                children: &[Inline::Text("ScrollTextMarquee")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("ChildrenFn")],
                            &[],
                            &[Inline::Text(
                                "The line of text. Add a separator at its end to mark where one copy meets the next.",
                            )],
                        ],
                        &[
                            &[Inline::Text("speed")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("60.0")],
                            &[Inline::Text(
                                "The speed at rest, in pixels per second. Scrolling at 1000 pixels per second makes it five times faster.",
                            )],
                        ],
                        &[
                            &[Inline::Text("direction")],
                            &[Inline::Text("ScrollTextMarqueeDirection")],
                            &[Inline::Text("ScrollTextMarqueeDirection::Left")],
                            &[Inline::Text("The direction at rest.")],
                        ],
                        &[
                            &[Inline::Text("bidirectional")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Turns the row around while the page scrolls up.",
                            )],
                        ],
                        &[
                            &[Inline::Text("repeat")],
                            &[Inline::Text("usize")],
                            &[Inline::Text("4")],
                            &[Inline::Text(
                                "How many copies of the text fill the row. Raise it for short text on wide screens.",
                            )],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<NodeRef<Div>>")],
                            &[],
                            &[Inline::Text(
                                "A scrolling element to follow instead of the page.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text(
                                    "Optional CSS class for the row. The default size is ",
                                ),
                                Inline::Code("text-5xl"),
                                Inline::Text(" and "),
                                Inline::Code("sm:text-7xl"),
                                Inline::Text("."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("speed")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("60.0")],
                            &[Inline::Text(
                                "The speed at rest, in pixels per second. Scrolling at 1000 pixels per second makes it five times faster.",
                            )],
                        ],
                        &[
                            &[Inline::Text("direction")],
                            &[Inline::Text("ScrollTextMarqueeDirection")],
                            &[Inline::Text("ScrollTextMarqueeDirection::Left")],
                            &[Inline::Text("The direction at rest.")],
                        ],
                        &[
                            &[Inline::Text("bidirectional")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Turns the row around while the page scrolls up.",
                            )],
                        ],
                        &[
                            &[Inline::Text("repeat")],
                            &[Inline::Text("usize")],
                            &[Inline::Text("4")],
                            &[Inline::Text(
                                "How many copies of the text fill the row. Raise it for short text on wide screens.",
                            )],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<ScrollContainer>")],
                            &[],
                            &[Inline::Text(
                                "A scrolling element to follow instead of the page.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text(
                                    "Optional CSS class for the row. The default size is ",
                                ),
                                Inline::Code("text-5xl"),
                                Inline::Text(" and "),
                                Inline::Code("sm:text-7xl"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The line of text. Add a separator at its end to mark where one copy meets the next.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Paragraph(&[Inline::Text(
                "The row only moves while it is on screen, and it stays still under reduced motion. The first copy is read by screen readers; the others are hidden from them.",
            )]),
            Block::Paragraph(&[Inline::Text(
                "Scroll pieces belong on marketing pages. A line that keeps moving needs a way to stop for people who find it distracting: reduced motion stops it here, and a page that relies on it can offer a pause control as well.",
            )]),
        ],
    },
    DocsPage {
        slug: "scroll-velocity",
        title: "Scroll Velocity - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "scroll-velocity",
                label: "Scroll Velocity",
                children: &[Inline::Text("Scroll Velocity")],
            },
            Block::Paragraph(&[Inline::Text(
                "Rows that loop sideways at a calm speed and run faster while the page scrolls. All the rows of a group read one shared scroll speed, turn around when the page scrolls up and lean slightly into their speed. Scroll the page to drive the examples.",
            )]),
            Block::Paragraph(&[
                Inline::Text("For one large line of text, "),
                Inline::Link {
                    href: "/docs/scroll-text-marquee",
                    children: &[Inline::Text("Scroll Text Marquee")],
                },
                Inline::Text(
                    " is lighter. Scroll Velocity is for a stack of rows, with text, chips or pictures, that should move as one group.",
                ),
            ]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "two-rows-of-text",
                    label: "Two rows of text",
                    children: &[Inline::Text("Two rows of text")],
                },
                Block::Paragraph(&[Inline::Text(
                    "The second row runs the other way. Both lean into their speed while the page scrolls and stand up again when it stops.",
                )]),
                Block::Preview(Example {
                    name: "scroll-velocity-text",
                    title: "Scroll velocity text",
                    file: "docs/scroll_velocity/scroll_velocity_text.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "rows-of-pictures",
                    label: "Rows of pictures",
                    children: &[Inline::Text("Rows of pictures")],
                },
                Block::ByFlavour(ByFlavour {
                    leptos: &[Block::Paragraph(&[
                        Inline::Text("Any content can loop. Pictures keep straight with "),
                        Inline::Code("lean=false"),
                        Inline::Text("."),
                    ])],
                    dioxus: &[Block::Paragraph(&[
                        Inline::Text("Any content can loop. Pictures keep straight with "),
                        Inline::Code("lean: false"),
                        Inline::Text("."),
                    ])],
                }),
                Block::Preview(Example {
                    name: "scroll-velocity-scenes",
                    title: "Scroll velocity scenes",
                    file: "docs/scroll_velocity/scroll_velocity_scenes.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-scroll-velocity",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/scroll_velocity.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "scrollvelocity",
                label: "ScrollVelocity",
                children: &[Inline::Text("ScrollVelocity")],
            },
            Block::Paragraph(&[Inline::Text(
                "Reads the scroll speed once for every row inside it.",
            )]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[
                                Inline::Text("One or more "),
                                Inline::Code("ScrollVelocityRow"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<NodeRef<Div>>")],
                            &[],
                            &[Inline::Text(
                                "A scrolling element to follow instead of the page.",
                            )],
                        ],
                        &[
                            &[Inline::Text("reverse_on_scroll_up")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Turns every row around while the page scrolls up, until it scrolls down again.",
                            )],
                        ],
                        &[
                            &[Inline::Text("lean")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Slants the rows into their speed, up to 6 degrees.",
                            )],
                        ],
                        &[
                            &[Inline::Text("fade")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text("Fades both ends of the rows.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes for the group, a vertical flex column.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<ScrollContainer>")],
                            &[],
                            &[Inline::Text(
                                "A scrolling element to follow instead of the page.",
                            )],
                        ],
                        &[
                            &[Inline::Text("reverse_on_scroll_up")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Turns every row around while the page scrolls up, until it scrolls down again.",
                            )],
                        ],
                        &[
                            &[Inline::Text("lean")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Slants the rows into their speed, up to 6 degrees.",
                            )],
                        ],
                        &[
                            &[Inline::Text("fade")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text("Fades both ends of the rows.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes for the group, a vertical flex column.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[
                                Inline::Text("One or more "),
                                Inline::Code("ScrollVelocityRow"),
                                Inline::Text("."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "scrollvelocityrow",
                label: "ScrollVelocityRow",
                children: &[Inline::Text("ScrollVelocityRow")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("ChildrenFn")],
                            &[],
                            &[Inline::Text(
                                "One copy of the row's content. It is repeated as many times as the row needs to stay filled.",
                            )],
                        ],
                        &[
                            &[Inline::Text("speed")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("40.0")],
                            &[Inline::Text(
                                "Speed at rest, in pixels per second. Scrolling at 1000 pixels per second makes it five times faster.",
                            )],
                        ],
                        &[
                            &[Inline::Text("direction")],
                            &[Inline::Text("ScrollVelocityDirection")],
                            &[Inline::Text("ScrollVelocityDirection::Left")],
                            &[Inline::Text("The direction at rest.")],
                        ],
                        &[
                            &[Inline::Text("gap")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("32.0")],
                            &[Inline::Text("Space between two copies, in pixels.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes for the row, for example its text size.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("speed")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("40.0")],
                            &[Inline::Text(
                                "Speed at rest, in pixels per second. Scrolling at 1000 pixels per second makes it five times faster.",
                            )],
                        ],
                        &[
                            &[Inline::Text("direction")],
                            &[Inline::Text("ScrollVelocityDirection")],
                            &[Inline::Text("ScrollVelocityDirection::Left")],
                            &[Inline::Text("The direction at rest.")],
                        ],
                        &[
                            &[Inline::Text("gap")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("32.0")],
                            &[Inline::Text("Space between two copies, in pixels.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes for the row, for example its text size.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "One copy of the row's content. It is repeated as many times as the row needs to stay filled.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::List(&[
                &[Inline::Text(
                    "Rows move only while the group is on screen and the tab is visible, and a frame after a long pause never throws them forward.",
                )],
                &[Inline::Text(
                    "One copy of each row is read by screen readers and reached by the keyboard; the repeats are hidden from both.",
                )],
                &[Inline::Text(
                    "With reduced motion, the rows stand still and show their content from the start.",
                )],
                &[Inline::Text(
                    "Scroll pieces belong on marketing pages. A row that keeps moving needs a way to stop for people who find it distracting: reduced motion stops it here, and a page that relies on it can offer a pause control as well.",
                )],
            ]),
        ],
    },
    DocsPage {
        slug: "shine-border",
        title: "Shine Border - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "shine-border",
                label: "Shine Border",
                children: &[Inline::Text("Shine Border")],
            },
            Block::Paragraph(&[Inline::Text(
                "A slanted glint that sweeps across a card from left to right and catches its border on the way, the way light crosses a metal frame. It runs on a slow loop to draw the eye to one card, or once when a card that is a link is hovered or focused.",
            )]),
            Block::Paragraph(&[
                Inline::Text("Where "),
                Inline::Link {
                    href: "/docs/border-beam",
                    children: &[Inline::Text("Border Beam")],
                },
                Inline::Text(
                    " travels around the edge to say that something is running, the shine crosses the whole frame at once and then rests.",
                ),
            ]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "on-a-loop",
                    label: "On a loop",
                    children: &[Inline::Text("On a loop")],
                },
                Block::Paragraph(&[Inline::Text(
                    "One sweep every few seconds on the card that needs attention.",
                )]),
                Block::Preview(Example {
                    name: "shine-border-update",
                    title: "Shine border update",
                    file: "docs/shine_border/shine_border_update.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "on-hover-and-focus",
                    label: "On hover and focus",
                    children: &[Inline::Text("On hover and focus")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Each link card sweeps once when the pointer enters it or when it gets keyboard focus.",
                )]),
                Block::Preview(Example {
                    name: "shine-border-hover",
                    title: "Shine border hover",
                    file: "docs/shine_border/shine_border_hover.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-shine-border",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/shine_border.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "shineborder",
                label: "ShineBorder",
                children: &[Inline::Text("ShineBorder")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Paragraph(&[
                    Inline::Text("Place it inside a card with "),
                    Inline::Code("position: relative"),
                    Inline::Text(
                        ". It takes the card's corner radius and draws over its hairline. With ",
                    ),
                    Inline::Code("trigger=ShineTrigger::Hover"),
                    Inline::Text(", it listens to the card it sits in."),
                ])],
                dioxus: &[Block::Paragraph(&[
                    Inline::Text("Place it inside a card with "),
                    Inline::Code("position: relative"),
                    Inline::Text(
                        ". It takes the card's corner radius and draws over its hairline. With ",
                    ),
                    Inline::Code("trigger: ShineTrigger::Hover"),
                    Inline::Text(", it listens to the card it sits in."),
                ])],
            }),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("trigger")],
                            &[Inline::Text("ShineTrigger")],
                            &[Inline::Text("ShineTrigger::Loop")],
                            &[Inline::Text(
                                "Sweep on a loop, or once when the card is hovered or gets keyboard focus.",
                            )],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.4")],
                            &[Inline::Text("Seconds for one sweep across the card.")],
                        ],
                        &[
                            &[Inline::Text("interval")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("4.0")],
                            &[Inline::Text(
                                "Seconds of rest between two sweeps on a loop.",
                            )],
                        ],
                        &[
                            &[Inline::Text("width")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text("The thickness of the shining border, in px.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text(
                                    "Classes for the border layer. The colour comes from ",
                                ),
                                Inline::Code("text-primary"),
                                Inline::Text("."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("trigger")],
                            &[Inline::Text("ShineTrigger")],
                            &[Inline::Text("ShineTrigger::Loop")],
                            &[Inline::Text(
                                "Sweep on a loop, or once when the card is hovered or gets keyboard focus.",
                            )],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.4")],
                            &[Inline::Text("Seconds for one sweep across the card.")],
                        ],
                        &[
                            &[Inline::Text("interval")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("4.0")],
                            &[Inline::Text(
                                "Seconds of rest between two sweeps on a loop.",
                            )],
                        ],
                        &[
                            &[Inline::Text("width")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text("The thickness of the shining border, in px.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text(
                                    "Classes for the border layer. The colour comes from ",
                                ),
                                Inline::Code("text-primary"),
                                Inline::Text("."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::List(&[
                &[Inline::Text(
                    "The shine is decorative and hidden from assistive technology.",
                )],
                &[Inline::Text(
                    "The sweep moves with a transform, so it stays smooth while the page is busy. A hover sweep that is already running finishes before another can start.",
                )],
                &[Inline::Text(
                    "Use the hover trigger only on cards that can be clicked.",
                )],
                &[Inline::Text(
                    "With reduced motion there is no sweep: the card keeps its usual border.",
                )],
            ]),
        ],
    },
    DocsPage {
        slug: "sliding-number",
        title: "Sliding Number - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "sliding-number",
                label: "Sliding Number",
                children: &[Inline::Text("Sliding Number")],
            },
            Block::Paragraph(&[Inline::Text("A component that slides numbers.")]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "clock",
                    label: "Clock",
                    children: &[Inline::Text("Clock")],
                },
                Block::Preview(Example {
                    name: "clock",
                    title: "Clock",
                    file: "docs/sliding_number/clock.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "sliding-number-with-slider",
                    label: "Sliding number with slider",
                    children: &[Inline::Text("Sliding number with slider")],
                },
                Block::Preview(Example {
                    name: "sliding-slider",
                    title: "Sliding slider",
                    file: "docs/sliding_number/sliding_slider.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "sliding-number-basic",
                    label: "Sliding number basic",
                    children: &[Inline::Text("Sliding number basic")],
                },
                Block::Preview(Example {
                    name: "sliding-basic",
                    title: "Sliding basic",
                    file: "docs/sliding_number/sliding_basic.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-sliding-number",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/sliding_number.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "slidingnumber",
                label: "SlidingNumber",
                children: &[Inline::Text("SlidingNumber")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("Signal<f64>")],
                            &[],
                            &[Inline::Text("The numerical value to be displayed.")],
                        ],
                        &[
                            &[Inline::Text("pad_start")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Whether to pad the integer part with a leading zero if it is less than 10.",
                            )],
                        ],
                        &[
                            &[Inline::Text("decimal_separator")],
                            &[Inline::Text("String")],
                            &[Inline::Text("\".\"")],
                            &[Inline::Text(
                                "The character to use as the decimal separator.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("f64")],
                            &[],
                            &[Inline::Text("The numerical value to be displayed.")],
                        ],
                        &[
                            &[Inline::Text("pad_start")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Whether to pad the integer part with a leading zero if it is less than 10.",
                            )],
                        ],
                        &[
                            &[Inline::Text("decimal_separator")],
                            &[Inline::Text("String")],
                            &[Inline::Text("\".\"")],
                            &[Inline::Text(
                                "The character to use as the decimal separator.",
                            )],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "smooth-scroll",
        title: "Smooth Scroll - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "smooth-scroll",
                label: "Smooth Scroll",
                children: &[Inline::Text("Smooth Scroll")],
            },
            Block::Paragraph(&[Inline::Text(
                "An opt-in wrapper that eases mouse wheel scrolling and leaves every other way of scrolling native.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "smooth-and-native-side-by-side",
                    label: "Smooth and native side by side",
                    children: &[Inline::Text("Smooth and native side by side")],
                },
                Block::Preview(Example {
                    name: "smooth-scroll-compare",
                    title: "Smooth scroll compare",
                    file: "docs/smooth_scroll/smooth_scroll_compare.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "nested-scrolling-areas",
                    label: "Nested scrolling areas",
                    children: &[Inline::Text("Nested scrolling areas")],
                },
                Block::Preview(Example {
                    name: "smooth-scroll-nested",
                    title: "Smooth scroll nested",
                    file: "docs/smooth_scroll/smooth_scroll_nested.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-smooth-scroll",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/smooth_scroll.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "smoothscroll",
                label: "SmoothScroll",
                children: &[Inline::Text("SmoothScroll")],
            },
            Block::Paragraph(&[Inline::Text(
                "Only the mouse wheel is eased. The page keeps its real scroll position at every frame, so sticky elements, scroll-linked animations, anchors, the keyboard, the scrollbar, touch and screen readers behave as they do without it. When something else moves the page, the easing stops and starts again from there. With reduced motion, nothing is attached at all.",
            )]),
            Block::Paragraph(&[
                Inline::Text(
                    "The wheel stays native when it is pinched to zoom, sideways or held with Shift, inside an inner area that can still scroll that way, inside an element marked ",
                ),
                Inline::Code("data-smooth-scroll-ignore"),
                Inline::Text(", and while the page is locked by a dialog."),
            ]),
            Block::Paragraph(&[
                Inline::Text("Use "),
                Inline::Code("root"),
                Inline::Text(
                    " on a marketing page to ease the window; without it, the wrapper is the scrolling area and needs a height.",
                ),
            ]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("The content.")],
                        ],
                        &[
                            &[Inline::Text("root")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Eases the scrolling of the window instead of the wrapper.",
                            )],
                        ],
                        &[
                            &[Inline::Text("lerp")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.12")],
                            &[Inline::Text(
                                "The share of the remaining distance covered in each frame at 60 fps, between 0.01 and 1.",
                            )],
                        ],
                        &[
                            &[Inline::Text("enabled")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Turns the easing on or off without unmounting.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text("Classes of the wrapper, merged over "),
                                Inline::Code("relative overflow-y-auto"),
                                Inline::Text(" when it scrolls itself."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("root")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Eases the scrolling of the window instead of the wrapper.",
                            )],
                        ],
                        &[
                            &[Inline::Text("lerp")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.12")],
                            &[Inline::Text(
                                "The share of the remaining distance covered in each frame at 60 fps, between 0.01 and 1.",
                            )],
                        ],
                        &[
                            &[Inline::Text("enabled")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Turns the easing on or off without unmounting.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text("Classes of the wrapper, merged over "),
                                Inline::Code("relative overflow-y-auto"),
                                Inline::Text(" when it scrolls itself."),
                            ],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The content.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "usesmoothscroll",
                label: "use_smooth_scroll",
                children: &[Inline::Text("use_smooth_scroll")],
            },
            Block::Paragraph(&[Inline::Text(
                "The same behaviour as a hook, for a scrolling element you already have.",
            )]),
            Block::Table {
                titles: &["Option", "Type", "Default", "Description"],
                rows: &[&[
                    &[Inline::Text("options")],
                    &[Inline::Text("SmoothScrollOptions")],
                    &[],
                    &[],
                ]],
            },
        ],
    },
    DocsPage {
        slug: "spinning-text",
        title: "Spinning Text - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "spinning-text",
                label: "Spinning Text",
                children: &[Inline::Text("Spinning Text")],
            },
            Block::Paragraph(&[Inline::Text(
                "Easily animate text circularly. Customize the animation with variants and transitions.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "basic-usage",
                    label: "Basic Usage",
                    children: &[Inline::Text("Basic Usage")],
                },
                Block::Preview(Example {
                    name: "spinning-text-basic",
                    title: "Spinning text basic",
                    file: "docs/spinning_text/spinning_text_basic.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "reverse-around-a-badge",
                    label: "Reverse, around a badge",
                    children: &[Inline::Text("Reverse, around a badge")],
                },
                Block::Paragraph(&[
                    Inline::Code("reverse"),
                    Inline::Text(" turns the ring the other way."),
                ]),
                Block::Preview(Example {
                    name: "spinning-text-reverse",
                    title: "Spinning text reverse",
                    file: "docs/spinning_text/spinning_text_reverse.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "custom-transition",
                    label: "Custom Transition",
                    children: &[Inline::Text("Custom Transition")],
                },
                Block::Preview(Example {
                    name: "spinning-text-custom-transition",
                    title: "Spinning text custom transition",
                    file: "docs/spinning_text/spinning_text_custom_transition.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "custom-variants",
                    label: "Custom Variants",
                    children: &[Inline::Text("Custom Variants")],
                },
                Block::Preview(Example {
                    name: "spinning-text-custom-variants",
                    title: "Spinning text custom variants",
                    file: "docs/spinning_text/spinning_text_custom_variants.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-spinning-text",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/spinning_text.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "spinningtext",
                label: "SpinningText",
                children: &[Inline::Text("SpinningText")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("Signal<String>")],
                            &[],
                            &[Inline::Text(
                                "The text on the circle. End it with a space, so its end and its start stay apart.",
                            )],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Custom styles for the text container.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("10.0")],
                            &[Inline::Text(
                                "The duration of the full circular rotation animation.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("A custom class name for the text container.")],
                        ],
                        &[
                            &[Inline::Text("reverse")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Determines if the animation should rotate in reverse.",
                            )],
                        ],
                        &[
                            &[Inline::Text("font_size")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text(
                                "The font size of the text being animated in rem.",
                            )],
                        ],
                        &[
                            &[Inline::Text("radius")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("5.0")],
                            &[Inline::Text(
                                "The radius of the circular path for the text animation.",
                            )],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Option<Transition>")],
                            &[],
                            &[Inline::Text("Custom transition effects for the animation.")],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("SpinningTextVariants")],
                            &[Inline::Text(
                                "SpinningTextVariants { hidden: SHOWN, visible: SHOWN, stagger: 0.0, }",
                            )],
                            &[Inline::Text("Variants for container and item animations.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text(
                                "The text on the circle. End it with a space, so its end and its start stay apart.",
                            )],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Custom styles for the text container.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("10.0")],
                            &[Inline::Text(
                                "The duration of the full circular rotation animation.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("A custom class name for the text container.")],
                        ],
                        &[
                            &[Inline::Text("reverse")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Determines if the animation should rotate in reverse.",
                            )],
                        ],
                        &[
                            &[Inline::Text("font_size")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text(
                                "The font size of the text being animated in rem.",
                            )],
                        ],
                        &[
                            &[Inline::Text("radius")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("5.0")],
                            &[Inline::Text(
                                "The radius of the circular path for the text animation.",
                            )],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Option<Transition>")],
                            &[],
                            &[Inline::Text("Custom transition effects for the animation.")],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("SpinningTextVariants")],
                            &[Inline::Text(
                                "SpinningTextVariants { hidden: SHOWN, visible: SHOWN, stagger: 0.0, }",
                            )],
                            &[Inline::Text("Variants for container and item animations.")],
                        ],
                    ],
                }],
            }),
            Block::Paragraph(&[Inline::Text(
                "Screen readers hear the text once; the letters around the circle are hidden from them. With reduced motion, the ring stands still.",
            )]),
            Block::Heading {
                level: 2,
                id: "credit",
                label: "Credit",
                children: &[Inline::Text("Credit")],
            },
            Block::Paragraph(&[
                Inline::Text("Initiated by "),
                Inline::Link {
                    href: "https://github.com/ibtihelbs",
                    children: &[Inline::Text("@ibtihelbs")],
                },
            ]),
        ],
    },
    DocsPage {
        slug: "spotlight",
        title: "Spotlight - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "spotlight",
                label: "Spotlight",
                children: &[Inline::Text("Spotlight")],
            },
            Block::Paragraph(&[Inline::Text(
                "A dynamic spotlight effect component that follows cursor movement.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "spotlight-basic-1",
                    label: "Spotlight Basic 1",
                    children: &[Inline::Text("Spotlight Basic 1")],
                },
                Block::Preview(Example {
                    name: "spotlight-basic",
                    title: "Spotlight basic",
                    file: "docs/spotlight/spotlight_basic.rs",
                    class: "px-4",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "spotlight-custom-color",
                    label: "Spotlight Custom Color",
                    children: &[Inline::Text("Spotlight Custom Color")],
                },
                Block::Paragraph(&[
                    Inline::Text(
                        "The light is a radial fill made from gradient stops of one colour. Change it with ",
                    ),
                    Inline::Code("from-*"),
                    Inline::Text(", "),
                    Inline::Code("via-*"),
                    Inline::Text(" and "),
                    Inline::Code("to-*"),
                    Inline::Text(" classes of the same token, for example "),
                    Inline::Code("from-info via-info/60 to-info/20"),
                    Inline::Text("."),
                ]),
                Block::Preview(Example {
                    name: "spotlight-custom-color",
                    title: "Spotlight custom color",
                    file: "docs/spotlight/spotlight_custom_color.rs",
                    class: "px-4",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "spotlight-border",
                    label: "Spotlight Border",
                    children: &[Inline::Text("Spotlight Border")],
                },
                Block::Paragraph(&[Inline::Text(
                    "You can create a spotlight border by creating a container with a padding that will be used as a border.",
                )]),
                Block::Preview(Example {
                    name: "spotlight-border",
                    title: "Spotlight border",
                    file: "docs/spotlight/spotlight_border.rs",
                    class: "px-4",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-spotlight",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/spotlight.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "spotlight",
                label: "Spotlight",
                children: &[Inline::Text("Spotlight")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Additional CSS classes for styling")],
                        ],
                        &[
                            &[Inline::Text("size")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("200.0")],
                            &[Inline::Text("Size of the spotlight effect in pixels")],
                        ],
                        &[
                            &[Inline::Text("spring_options")],
                            &[Inline::Text("SpringOptions")],
                            &[Inline::Text(
                                "SpringOptions { bounce: Some(0.0), ..SpringOptions::NONE }",
                            )],
                            &[Inline::Text("Animation spring configuration")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Additional CSS classes for styling")],
                        ],
                        &[
                            &[Inline::Text("size")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("200.0")],
                            &[Inline::Text("Size of the spotlight effect in pixels")],
                        ],
                        &[
                            &[Inline::Text("spring_options")],
                            &[Inline::Text("SpringOptions")],
                            &[Inline::Text(
                                "SpringOptions { bounce: Some(0.0), ..SpringOptions::NONE }",
                            )],
                            &[Inline::Text("Animation spring configuration")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "credit",
                label: "Credit",
                children: &[Inline::Text("Credit")],
            },
            Block::Paragraph(&[
                Inline::Text("Initiated by "),
                Inline::Link {
                    href: "https://github.com/divyanshu-vashishth",
                    children: &[Inline::Text("@divyanshu-vashishth")],
                },
            ]),
        ],
    },
    DocsPage {
        slug: "spotlight-cards",
        title: "Spotlight Cards - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "spotlight-cards",
                label: "Spotlight Cards",
                children: &[Inline::Text("Spotlight Cards")],
            },
            Block::Paragraph(&[Inline::Text(
                "A grid of link cards where one soft light follows the mouse across the whole grid and catches the borders nearby.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "primary-tint",
                    label: "Primary tint",
                    children: &[Inline::Text("Primary tint")],
                },
                Block::Paragraph(&[Inline::Text(
                    "The light uses the primary colour. Move the mouse between two cards: both edges catch it.",
                )]),
                Block::Preview(Example {
                    name: "spotlight-cards-templates",
                    title: "Spotlight cards templates",
                    file: "docs/spotlight_cards/spotlight_cards_templates.rs",
                    class: "p-4 sm:p-6",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "neutral-tint",
                    label: "Neutral tint",
                    children: &[Inline::Text("Neutral tint")],
                },
                Block::Paragraph(&[Inline::Text(
                    "The same light in the foreground colour, for settings and quieter pages.",
                )]),
                Block::Preview(Example {
                    name: "spotlight-cards-settings",
                    title: "Spotlight cards settings",
                    file: "docs/spotlight_cards/spotlight_cards_settings.rs",
                    class: "p-4 sm:p-6",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-spotlight-cards",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/spotlight_cards.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "spotlightcards",
                label: "SpotlightCards",
                children: &[Inline::Text("SpotlightCards")],
            },
            Block::Paragraph(&[
                Inline::Text("The grid that tracks the mouse. Renders a "),
                Inline::Code("<div>"),
                Inline::Text(" with "),
                Inline::Code("grid gap-3"),
                Inline::Text("; set the columns with "),
                Inline::Code("class"),
                Inline::Text("."),
            ]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("tint")],
                            &[Inline::Text("SpotlightTint")],
                            &[Inline::Text("SpotlightTint::Primary")],
                            &[Inline::Text("The colour of the light.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes for the grid.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[
                                Inline::Text("The "),
                                Inline::Code("SpotlightCard"),
                                Inline::Text(" items."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("tint")],
                            &[Inline::Text("SpotlightTint")],
                            &[Inline::Text("SpotlightTint::Primary")],
                            &[Inline::Text("The colour of the light.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes for the grid.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[
                                Inline::Text("The "),
                                Inline::Code("SpotlightCard"),
                                Inline::Text(" items."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "spotlightcard",
                label: "SpotlightCard",
                children: &[Inline::Text("SpotlightCard")],
            },
            Block::Paragraph(&[
                Inline::Text("A card that is a link. Renders an "),
                Inline::Code("<a>"),
                Inline::Text(": "),
                Inline::Code("href"),
                Inline::Text(
                    " and every other anchor attribute pass through. Its children stack in a column.",
                ),
            ]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("href")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Where the card leads.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes for the card.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text("The card content.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("href")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Where the card leads.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes for the card.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text("The card content.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::List(&[
                &[Inline::Text(
                    "The light follows a mouse only. Touch and pen leave the cards as they are.",
                )],
                &[Inline::Text(
                    "The light trails the pointer on a spring with no bounce. With reduced motion it sits exactly under the pointer, and it fades in and out the same way.",
                )],
                &[Inline::Text(
                    "The light layers are decorative and hidden from assistive technology.",
                )],
            ]),
        ],
    },
    DocsPage {
        slug: "stacking-cards",
        title: "Stacking Cards - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "stacking-cards",
                label: "Stacking Cards",
                children: &[Inline::Text("Stacking Cards")],
            },
            Block::Paragraph(&[Inline::Text(
                "Cards that pin and pile up as the page scrolls, each one behind shrinking and fading back a little.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "project-cards-with-scenes",
                    label: "Project cards with scenes",
                    children: &[Inline::Text("Project cards with scenes")],
                },
                Block::Preview(Example {
                    name: "stacking-cards-projects",
                    title: "Stacking cards projects",
                    file: "docs/stacking_cards/stacking_cards_projects.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "principles",
                    label: "Principles",
                    children: &[Inline::Text("Principles")],
                },
                Block::Preview(Example {
                    name: "stacking-cards-principles",
                    title: "Stacking cards principles",
                    file: "docs/stacking_cards/stacking_cards_principles.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-stacking-cards",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/stacking_cards.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "stackingcards",
                label: "StackingCards",
                children: &[Inline::Text("StackingCards")],
            },
            Block::Paragraph(&[Inline::Text(
                "Each card gets a pinned frame as tall as the scrolling area. The deepest card ends at 90% of its size and the one on top stays at full size; the scale and the fade follow the scroll position directly. With reduced motion, the cards are a plain list at full size.",
            )]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[
                                Inline::Text("The "),
                                Inline::Code("StackingCard"),
                                Inline::Text(" elements."),
                            ],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the stack.")],
                        ],
                        &[
                            &[Inline::Text("frame_class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes of each pinned frame. Its height should match the scrolling area.",
                            )],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<NodeRef<Div>>")],
                            &[],
                            &[Inline::Text(
                                "The scrolling element, when it is not the page. It needs a non-static position.",
                            )],
                        ],
                        &[
                            &[Inline::Text("peek")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("16.0")],
                            &[Inline::Text(
                                "How many pixels of each card stay visible above the next one.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the stack.")],
                        ],
                        &[
                            &[Inline::Text("frame_class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes of each pinned frame. Its height should match the scrolling area.",
                            )],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<ScrollContainer>")],
                            &[],
                            &[Inline::Text(
                                "The scrolling element, when it is not the page. It needs a non-static position.",
                            )],
                        ],
                        &[
                            &[Inline::Text("peek")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("16.0")],
                            &[Inline::Text(
                                "How many pixels of each card stay visible above the next one.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[
                                Inline::Text("The "),
                                Inline::Code("StackingCard"),
                                Inline::Text(" elements."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "stackingcard",
                label: "StackingCard",
                children: &[Inline::Text("StackingCard")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text(
                                "The content of the card. Give every card the same height so the edges line up.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes of the card surface: background, ring, radius and width.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes of the card surface: background, ring, radius and width.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The content of the card. Give every card the same height so the edges line up.",
                            )],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "sticky-scroll",
        title: "Sticky Scroll - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "sticky-scroll",
                label: "Sticky Scroll",
                children: &[Inline::Text("Sticky Scroll")],
            },
            Block::Paragraph(&[Inline::Text(
                "Steps that scroll past a pinned picture, which changes in place to match the step being read.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "steps-with-a-pinned-picture",
                    label: "Steps with a pinned picture",
                    children: &[Inline::Text("Steps with a pinned picture")],
                },
                Block::Preview(Example {
                    name: "sticky-scroll-tour",
                    title: "Sticky scroll tour",
                    file: "docs/sticky_scroll/sticky_scroll_tour.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "stacked-sections",
                    label: "Stacked sections",
                    children: &[Inline::Text("Stacked sections")],
                },
                Block::Preview(Example {
                    name: "sticky-scroll-sections",
                    title: "Sticky scroll sections",
                    file: "docs/sticky_scroll/sticky_scroll_sections.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-sticky-scroll",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/sticky_scroll.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "stickyscroll",
                label: "StickyScroll",
                children: &[Inline::Text("StickyScroll")],
            },
            Block::Paragraph(&[Inline::Text(
                "The step that crosses the middle of the scrolling area is the active one. The picture of the active step fades in over the previous one, without sliding. The pinned panel repeats the pictures of the steps for sighted readers, so it is hidden from screen readers; below 36rem of width, each step shows its own picture above its text instead.",
            )]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("steps")],
                            &[Inline::Text("Vec<StickyScrollStep>")],
                            &[],
                            &[
                                Inline::Text("The steps, each with an "),
                                Inline::Code("id"),
                                Inline::Text(", a "),
                                Inline::Code("title"),
                                Inline::Text(", a "),
                                Inline::Code("description"),
                                Inline::Text(" and its "),
                                Inline::Code("media"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<NodeRef<Div>>")],
                            &[],
                            &[Inline::Text(
                                "The scrolling element, when it is not the page.",
                            )],
                        ],
                        &[
                            &[Inline::Text("media_side")],
                            &[Inline::Text("StickyScrollSide")],
                            &[Inline::Text("StickyScrollSide::End")],
                            &[Inline::Text(
                                "The side of the pinned picture on wide layouts.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the root element.")],
                        ],
                        &[
                            &[Inline::Text("frame_class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes of the pinned panel. Its height should match the height of the scrolling area.",
                            )],
                        ],
                        &[
                            &[Inline::Text("step_class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes of each step. Taller steps keep each picture on screen for longer.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("steps")],
                            &[Inline::Text("Vec<StickyScrollStep>")],
                            &[],
                            &[
                                Inline::Text("The steps, each with an "),
                                Inline::Code("id"),
                                Inline::Text(", a "),
                                Inline::Code("title"),
                                Inline::Text(", a "),
                                Inline::Code("description"),
                                Inline::Text(" and its "),
                                Inline::Code("media"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<ScrollContainer>")],
                            &[],
                            &[Inline::Text(
                                "The scrolling element, when it is not the page.",
                            )],
                        ],
                        &[
                            &[Inline::Text("media_side")],
                            &[Inline::Text("StickyScrollSide")],
                            &[Inline::Text("StickyScrollSide::End")],
                            &[Inline::Text(
                                "The side of the pinned picture on wide layouts.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the root element.")],
                        ],
                        &[
                            &[Inline::Text("frame_class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes of the pinned panel. Its height should match the height of the scrolling area.",
                            )],
                        ],
                        &[
                            &[Inline::Text("step_class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes of each step. Taller steps keep each picture on screen for longer.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "stickysections",
                label: "StickySections",
                children: &[Inline::Text("StickySections")],
            },
            Block::Paragraph(&[Inline::Text(
                "A wrapper for stacked sections. The sections stay pinned until the end of the wrapper, then leave together.",
            )]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the wrapper.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the wrapper.")],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "stickysection",
                label: "StickySection",
                children: &[Inline::Text("StickySection")],
            },
            Block::Paragraph(&[Inline::Text(
                "A section pinned to the top of the scrolling area. Each section covers the one before it as it arrives; the scroll itself is the only movement.",
            )]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text("Classes of the section, merged over "),
                                Inline::Code("sticky top-0 flex flex-col"),
                                Inline::Text("."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text("Classes of the section, merged over "),
                                Inline::Code("sticky top-0 flex flex-col"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "swap-grid",
        title: "Swap Grid - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "swap-grid",
                label: "Swap Grid",
                children: &[Inline::Text("Swap Grid")],
            },
            Block::Paragraph(&[Inline::Text(
                "A grid of slots: drop an item on another and the two trade places, drop it on an empty slot and it moves there.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "dashboard-widgets",
                    label: "Dashboard widgets",
                    children: &[Inline::Text("Dashboard widgets")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Drag a widget onto another one. Both glide to their new slots from where they were.",
                )]),
                Block::Preview(Example {
                    name: "swap-grid-dashboard",
                    title: "Swap grid dashboard",
                    file: "docs/swap_grid/swap_grid_dashboard.rs",
                    class: "p-4 sm:p-6",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "shortcuts-with-empty-slots",
                    label: "Shortcuts with empty slots",
                    children: &[Inline::Text("Shortcuts with empty slots")],
                },
                Block::Paragraph(&[
                    Inline::Code("default_slots"),
                    Inline::Text(" sets the starting layout, with "),
                    Inline::Code("None"),
                    Inline::Text(" for an empty slot. Empty slots show a dashed outline."),
                ]),
                Block::Preview(Example {
                    name: "swap-grid-shortcuts",
                    title: "Swap grid shortcuts",
                    file: "docs/swap_grid/swap_grid_shortcuts.rs",
                    class: "p-4 sm:p-6",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "moodboard",
                    label: "Moodboard",
                    children: &[Inline::Text("Moodboard")],
                },
                Block::Paragraph(&[
                    Inline::Code("on_slots_change"),
                    Inline::Text(
                        " reports the layout after each move: here the first slot is the cover image.",
                    ),
                ]),
                Block::Preview(Example {
                    name: "swap-grid-moodboard",
                    title: "Swap grid moodboard",
                    file: "docs/swap_grid/swap_grid_moodboard.rs",
                    class: "p-4 sm:p-6",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-swap-grid",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/swap_grid.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "swapgrid",
                label: "SwapGrid",
                children: &[Inline::Text("SwapGrid")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("items")],
                            &[Inline::Text("Signal<Vec<SwapGridItem>>")],
                            &[],
                            &[Inline::Text("The items that can be placed in the grid.")],
                        ],
                        &[
                            &[Inline::Text("columns")],
                            &[Inline::Text("usize")],
                            &[Inline::Text("3")],
                            &[Inline::Text(
                                "The number of columns. Rows follow from the number of slots.",
                            )],
                        ],
                        &[
                            &[Inline::Text("default_slots")],
                            &[Inline::Text("Option<SwapGridSlots>")],
                            &[],
                            &[
                                Inline::Text(
                                    "The starting layout: one entry per slot, an item id or ",
                                ),
                                Inline::Code("None"),
                                Inline::Text(" when empty."),
                            ],
                        ],
                        &[
                            &[Inline::Text("on_slots_change")],
                            &[Inline::Text("Option<Callback<SwapGridSlots>>")],
                            &[],
                            &[Inline::Text(
                                "Called with the new layout after each swap or move.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text("Classes for the grid, such as the row height ("),
                                Inline::Code("auto-rows-[104px]"),
                                Inline::Text(")."),
                            ],
                        ],
                        &[
                            &[Inline::Text("item_class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes for the surface of each item.")],
                        ],
                        &[
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("The name of the grid.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("items")],
                            &[Inline::Text("Vec<SwapGridItem>")],
                            &[],
                            &[Inline::Text("The items that can be placed in the grid.")],
                        ],
                        &[
                            &[Inline::Text("columns")],
                            &[Inline::Text("usize")],
                            &[Inline::Text("3")],
                            &[Inline::Text(
                                "The number of columns. Rows follow from the number of slots.",
                            )],
                        ],
                        &[
                            &[Inline::Text("default_slots")],
                            &[Inline::Text("Option<SwapGridSlots>")],
                            &[],
                            &[
                                Inline::Text(
                                    "The starting layout: one entry per slot, an item id or ",
                                ),
                                Inline::Code("None"),
                                Inline::Text(" when empty."),
                            ],
                        ],
                        &[
                            &[Inline::Text("on_slots_change")],
                            &[Inline::Text("Option<EventHandler<SwapGridSlots>>")],
                            &[],
                            &[Inline::Text(
                                "Called with the new layout after each swap or move.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text("Classes for the grid, such as the row height ("),
                                Inline::Code("auto-rows-[104px]"),
                                Inline::Text(")."),
                            ],
                        ],
                        &[
                            &[Inline::Text("item_class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes for the surface of each item.")],
                        ],
                        &[
                            &[Inline::Text("aria_label")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("The name of the grid.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "swapgriditem",
                label: "SwapGridItem",
                children: &[Inline::Text("SwapGridItem")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Field", "Type", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("id")],
                            &[Inline::Text("String")],
                            &[
                                Inline::Text("A stable id, used in "),
                                Inline::Code("default_slots"),
                                Inline::Text(" and "),
                                Inline::Code("on_slots_change"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("label")],
                            &[Inline::Text("String")],
                            &[Inline::Text(
                                "The name read to screen readers and in the announcements.",
                            )],
                        ],
                        &[
                            &[Inline::Text("content")],
                            &[Inline::Text("ViewFn")],
                            &[Inline::Text(
                                "What the item shows. Keep controls out: the item is a button.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Field", "Type", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("id")],
                            &[Inline::Text("String")],
                            &[
                                Inline::Text("A stable id, used in "),
                                Inline::Code("default_slots"),
                                Inline::Text(" and "),
                                Inline::Code("on_slots_change"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("label")],
                            &[Inline::Text("String")],
                            &[Inline::Text(
                                "The name read to screen readers and in the announcements.",
                            )],
                        ],
                        &[
                            &[Inline::Text("content")],
                            &[Inline::Text("Element")],
                            &[Inline::Text(
                                "What the item shows. Keep controls out: the item is a button.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::List(&[
                    &[Inline::Text(
                        "Every item is a button. Press Enter or Space to pick it up, the arrow keys to swap it with its neighbour, Enter to drop it and Escape to put everything back. Each step is announced.",
                    )],
                    &[Inline::Text(
                        "Tab follows the visual order of the grid, which changes as items move.",
                    )],
                    &[Inline::Text(
                        "A drag starts after the pointer moves 4px, follows the pointer captured by the item, and ignores a second finger. Dropping between slots sends the item home.",
                    )],
                    &[Inline::Text(
                        "Items glide to their new places on a spring with no bounce, keeping the speed of the throw. With reduced motion they change place at once and the picked-up item does not grow.",
                    )],
                    &[
                        Inline::Text("Images inside items need "),
                        Inline::Code("draggable=\"false\""),
                        Inline::Text(" so the browser does not start its own image drag."),
                    ],
                ])],
                dioxus: &[Block::List(&[
                    &[Inline::Text(
                        "Every item is a button. Press Enter or Space to pick it up, the arrow keys to swap it with its neighbour, Enter to drop it and Escape to put everything back. Each step is announced.",
                    )],
                    &[Inline::Text(
                        "Tab follows the visual order of the grid, which changes as items move.",
                    )],
                    &[Inline::Text(
                        "A drag starts after the pointer moves 4px, follows the pointer captured by the item, and ignores a second finger. Dropping between slots sends the item home.",
                    )],
                    &[Inline::Text(
                        "Items glide to their new places on a spring with no bounce, keeping the speed of the throw. With reduced motion they change place at once and the picked-up item does not grow.",
                    )],
                    &[
                        Inline::Text("Images inside items need "),
                        Inline::Code("draggable: false"),
                        Inline::Text(" so the browser does not start its own image drag."),
                    ],
                ])],
            }),
        ],
    },
    DocsPage {
        slug: "terminal",
        title: "Terminal - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "terminal",
                label: "Terminal",
                children: &[Inline::Text("Terminal")],
            },
            Block::Paragraph(&[Inline::Text(
                "A command line for developer docs that types its commands, prints their output line by line, and copies the commands in one press.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "install-a-component",
                    label: "Install a component",
                    children: &[Inline::Text("Install a component")],
                },
                Block::Preview(Example {
                    name: "terminal-install",
                    title: "Terminal install",
                    file: "docs/terminal/terminal_install.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "deploy-log",
                    label: "Deploy log",
                    children: &[Inline::Text("Deploy log")],
                },
                Block::Preview(Example {
                    name: "terminal-deploy",
                    title: "Terminal deploy",
                    file: "docs/terminal/terminal_deploy.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-terminal",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/terminal.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "terminal",
                label: "Terminal",
                children: &[Inline::Text("Terminal")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("lines")],
                            &[Inline::Text("Signal<Vec<TerminalLine>>")],
                            &[],
                            &[Inline::Text(
                                "The session, in order: commands are typed, output lines are printed.",
                            )],
                        ],
                        &[
                            &[Inline::Text("title")],
                            &[Inline::Text("Signal<String>")],
                            &[Inline::Text("\"Terminal\"")],
                            &[Inline::Text("The label at the top left.")],
                        ],
                        &[
                            &[Inline::Text("prompt")],
                            &[Inline::Text("Signal<String>")],
                            &[Inline::Text("\"$\"")],
                            &[Inline::Text(
                                "The prompt shown before each command, in the muted colour.",
                            )],
                        ],
                        &[
                            &[Inline::Text("typing_speed")],
                            &[Inline::Text("Signal<u64>")],
                            &[Inline::Text("32")],
                            &[Inline::Text("Milliseconds per typed character.")],
                        ],
                        &[
                            &[Inline::Text("output_delay")],
                            &[Inline::Text("Signal<u64>")],
                            &[Inline::Text("120")],
                            &[
                                Inline::Text(
                                    "Milliseconds before the next line when an output line has no ",
                                ),
                                Inline::Code("delay"),
                                Inline::Text(" of its own."),
                            ],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the card.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("lines")],
                            &[Inline::Text("Vec<TerminalLine>")],
                            &[],
                            &[Inline::Text(
                                "The session, in order: commands are typed, output lines are printed.",
                            )],
                        ],
                        &[
                            &[Inline::Text("title")],
                            &[Inline::Text("String")],
                            &[Inline::Text("\"Terminal\"")],
                            &[Inline::Text("The label at the top left.")],
                        ],
                        &[
                            &[Inline::Text("prompt")],
                            &[Inline::Text("String")],
                            &[Inline::Text("\"$\"")],
                            &[Inline::Text(
                                "The prompt shown before each command, in the muted colour.",
                            )],
                        ],
                        &[
                            &[Inline::Text("typing_speed")],
                            &[Inline::Text("u64")],
                            &[Inline::Text("32")],
                            &[Inline::Text("Milliseconds per typed character.")],
                        ],
                        &[
                            &[Inline::Text("output_delay")],
                            &[Inline::Text("u64")],
                            &[Inline::Text("120")],
                            &[
                                Inline::Text(
                                    "Milliseconds before the next line when an output line has no ",
                                ),
                                Inline::Code("delay"),
                                Inline::Text(" of its own."),
                            ],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the card.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "terminalline",
                label: "TerminalLine",
                children: &[Inline::Text("TerminalLine")],
            },
            Block::Paragraph(&[
                Inline::Text("A "),
                Inline::Code("TerminalLine::Command"),
                Inline::Text(" is typed after the prompt; a "),
                Inline::Code("TerminalLine::Output"),
                Inline::Text(" prints at once."),
            ]),
            Block::Table {
                titles: &["Field", "Type", "Description"],
                rows: &[
                    &[
                        &[Inline::Text("text")],
                        &[Inline::Text("String")],
                        &[Inline::Text("The line. A long line scrolls sideways.")],
                    ],
                    &[
                        &[Inline::Text("tone")],
                        &[Inline::Text("TerminalTone")],
                        &[Inline::Text("Output only: the status colour of the line.")],
                    ],
                    &[
                        &[Inline::Text("delay")],
                        &[Inline::Text("Option<u64>")],
                        &[Inline::Text(
                            "Output only: milliseconds before the next line, for a slow step.",
                        )],
                    ],
                ],
            },
            Block::Paragraph(&[Inline::Text(
                "The session plays once when half of it is on screen, and the replay button plays it again. Every line keeps its place from the start, so the card never grows while it types. The whole session is in the page from the first render, so screen readers and text selection get every line. Under reduced motion the session shows complete, the caret stops blinking and the replay button is hidden.",
            )]),
            Block::Paragraph(&[
                Inline::Text("The typing relies on a monospaced font, which the card sets with "),
                Inline::Code("font-mono"),
                Inline::Text("."),
            ]),
        ],
    },
    DocsPage {
        slug: "text-3d-flip",
        title: "Text 3D Flip - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "text-3d-flip",
                label: "Text 3D Flip",
                children: &[Inline::Text("Text 3D Flip")],
            },
            Block::Paragraph(&[Inline::Text(
                "Each letter is the front of a small block. When the link or button it sits in is hovered or focused from the keyboard, the blocks turn one after another and show their other face, then turn back when the pointer leaves.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "navigation-links",
                    label: "Navigation links",
                    children: &[Inline::Text("Navigation links")],
                },
                Block::Paragraph(&[Inline::Text(
                    "The back face takes the brand ink, so the link under the pointer reads as the chosen one. Tab through the links: keyboard focus flips them too.",
                )]),
                Block::Preview(Example {
                    name: "text-3d-flip-nav",
                    title: "Text 3d flip nav",
                    file: "docs/text_3d_flip/text_3d_flip_nav.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "buttons",
                    label: "Buttons",
                    children: &[Inline::Text("Buttons")],
                },
                Block::Paragraph(&[Inline::Text(
                    "The wave can start from the middle of the label, from either end, from a letter of your choice or in a fixed shuffled order. The turn can go up, down, left or right.",
                )]),
                Block::Preview(Example {
                    name: "text-3d-flip-button",
                    title: "Text 3d flip button",
                    file: "docs/text_3d_flip/text_3d_flip_button.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "driven-by-state",
                    label: "Driven by state",
                    children: &[Inline::Text("Driven by state")],
                },
                Block::Paragraph(&[
                    Inline::Text("With "),
                    Inline::Code("flipped"),
                    Inline::Text(
                        ", the text turns when your state changes instead of on hover. Here a finished task turns to its muted face. A task that is already done when the list loads shows its muted face without turning.",
                    ),
                ]),
                Block::Preview(Example {
                    name: "text-3d-flip-checklist",
                    title: "Text 3d flip checklist",
                    file: "docs/text_3d_flip/text_3d_flip_checklist.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-text-3d-flip",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/text_3d_flip.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "text3dflip",
                label: "Text3DFlip",
                children: &[Inline::Text("Text3DFlip")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("Signal<String>")],
                            &[],
                            &[Inline::Text("The text to show.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes for the element.")],
                        ],
                        &[
                            &[Inline::Text("text_class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Classes for the front face of every letter.")],
                        ],
                        &[
                            &[Inline::Text("back_class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes for the back face of every letter, for example another colour.",
                            )],
                        ],
                        &[
                            &[Inline::Text("direction")],
                            &[Inline::Text("Text3DFlipDirection")],
                            &[Inline::Text("Text3DFlipDirection::Up")],
                            &[Inline::Text("Which way the letters turn.")],
                        ],
                        &[
                            &[Inline::Text("stagger_from")],
                            &[Inline::Text("Text3DFlipStaggerFrom")],
                            &[Inline::Text("Text3DFlipStaggerFrom::First")],
                            &[Inline::Text(
                                "Where the wave starts. A number starts at that letter. Random is a fixed shuffle.",
                            )],
                        ],
                        &[
                            &[Inline::Text("stagger")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.03")],
                            &[Inline::Text("Seconds between two letters.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.5")],
                            &[Inline::Text(
                                "Seconds for one letter to turn. Turning back takes 70% of it, with a shorter stagger.",
                            )],
                        ],
                        &[
                            &[Inline::Text("flipped")],
                            &[Inline::Text("MaybeProp<bool>")],
                            &[],
                            &[Inline::Text(
                                "Controls the face shown. When it is set, hover and focus are ignored.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The text to show.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes for the element.")],
                        ],
                        &[
                            &[Inline::Text("text_class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Classes for the front face of every letter.")],
                        ],
                        &[
                            &[Inline::Text("back_class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Classes for the back face of every letter, for example another colour.",
                            )],
                        ],
                        &[
                            &[Inline::Text("direction")],
                            &[Inline::Text("Text3DFlipDirection")],
                            &[Inline::Text("Text3DFlipDirection::Up")],
                            &[Inline::Text("Which way the letters turn.")],
                        ],
                        &[
                            &[Inline::Text("stagger_from")],
                            &[Inline::Text("Text3DFlipStaggerFrom")],
                            &[Inline::Text("Text3DFlipStaggerFrom::First")],
                            &[Inline::Text(
                                "Where the wave starts. A number starts at that letter. Random is a fixed shuffle.",
                            )],
                        ],
                        &[
                            &[Inline::Text("stagger")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.03")],
                            &[Inline::Text("Seconds between two letters.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.5")],
                            &[Inline::Text(
                                "Seconds for one letter to turn. Turning back takes 70% of it, with a shorter stagger.",
                            )],
                        ],
                        &[
                            &[Inline::Text("flipped")],
                            &[Inline::Text("Option<bool>")],
                            &[],
                            &[Inline::Text(
                                "Controls the face shown. When it is set, hover and focus are ignored.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::List(&[
                &[
                    Inline::Text(
                        "The text listens to the nearest link, button, tab, menu item or label it sits in. Plain text that is not inside one does not react to the pointer, because text that moves on hover reads as something to click. Drive it with ",
                    ),
                    Inline::Code("flipped"),
                    Inline::Text(" there."),
                ],
                &[Inline::Text(
                    "Touch does not flip the letters, so a tap goes straight to the link.",
                )],
                &[Inline::Text(
                    "Screen readers hear the text once. The letter faces are hidden from them.",
                )],
                &[
                    Inline::Text("The turn uses CSS transitions on "),
                    Inline::Code("transform"),
                    Inline::Text(
                        ", so a pointer that leaves halfway turns the letters back from where they are.",
                    ),
                ],
                &[Inline::Text(
                    "With reduced motion, the faces cross-fade in 150ms and nothing turns.",
                )],
            ]),
        ],
    },
    DocsPage {
        slug: "text-effect",
        title: "Text Effect - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "text-effect",
                label: "Text Effect",
                children: &[Inline::Text("Text Effect")],
            },
            Block::Paragraph(&[Inline::Text(
                "Easily animate text content with various effects. You can apply animations per character or per word, and customize the animation effects using custom variants or preset animations.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-effect-per-character",
                    label: "Text Effect per character",
                    children: &[Inline::Text("Text Effect per character")],
                },
                Block::Preview(Example {
                    name: "text-effect-per-char",
                    title: "Text effect per char",
                    file: "docs/text_effect/text_effect_per_char.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-effect-per-word",
                    label: "Text Effect per word",
                    children: &[Inline::Text("Text Effect per word")],
                },
                Block::Preview(Example {
                    name: "text-effect-per-word",
                    title: "Text effect per word",
                    file: "docs/text_effect/text_effect_per_word.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-effect-with-preset",
                    label: "Text Effect with preset",
                    children: &[Inline::Text("Text Effect with preset")],
                },
                Block::Preview(Example {
                    name: "text-effect-preset",
                    title: "Text effect preset",
                    file: "docs/text_effect/text_effect_preset.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-effect-with-custom-variants",
                    label: "Text Effect with custom variants",
                    children: &[Inline::Text("Text Effect with custom variants")],
                },
                Block::Preview(Example {
                    name: "text-effect-variants",
                    title: "Text effect variants",
                    file: "docs/text_effect/text_effect_variants.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-effect-with-custom-delay",
                    label: "Text Effect with custom delay",
                    children: &[Inline::Text("Text Effect with custom delay")],
                },
                Block::Preview(Example {
                    name: "text-effect-custom-delay",
                    title: "Text effect custom delay",
                    file: "docs/text_effect/text_effect_custom_delay.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-effect-per-line",
                    label: "Text Effect per line",
                    children: &[Inline::Text("Text Effect per line")],
                },
                Block::Preview(Example {
                    name: "text-effect-line",
                    title: "Text effect line",
                    file: "docs/text_effect/text_effect_line.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-effect-with-exit-animation",
                    label: "Text Effect with exit animation",
                    children: &[Inline::Text("Text Effect with exit animation")],
                },
                Block::Preview(Example {
                    name: "text-effect-exit",
                    title: "Text effect exit",
                    file: "docs/text_effect/text_effect_exit.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-effect-with-speed",
                    label: "Text Effect with speed",
                    children: &[Inline::Text("Text Effect with speed")],
                },
                Block::Paragraph(&[
                    Inline::Text("You can control the speed of the animation by using the "),
                    Inline::Code("speed_reveal"),
                    Inline::Text(" and "),
                    Inline::Code("speed_segment"),
                    Inline::Text(" props."),
                ]),
                Block::Preview(Example {
                    name: "text-effect-speed",
                    title: "Text effect speed",
                    file: "docs/text_effect/text_effect_speed.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-text-effect",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/text_effect.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "texteffect",
                label: "TextEffect",
                children: &[Inline::Text("TextEffect")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("Signal<String>")],
                            &[],
                            &[Inline::Text("The text to show.")],
                        ],
                        &[
                            &[Inline::Text("per")],
                            &[Inline::Text("TextEffectPer")],
                            &[Inline::Text("TextEffectPer::Word")],
                            &[Inline::Text(
                                "Defines whether animation applies per word, character, or line.",
                            )],
                        ],
                        &[
                            &[Inline::Text("as")],
                            &[Inline::Text("TextEffectAs")],
                            &[Inline::Text("TextEffectAs::P")],
                            &[Inline::Text(
                                "The HTML tag to render, defaults to paragraph.",
                            )],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("Option<TextEffectVariants>")],
                            &[],
                            &[Inline::Text(
                                "Custom variants for container and item animations.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("preset")],
                            &[Inline::Text("TextEffectPreset")],
                            &[Inline::Text("TextEffectPreset::Fade")],
                            &[Inline::Text("Preset animations to apply to the text.")],
                        ],
                        &[
                            &[Inline::Text("delay")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[Inline::Text("Delay before the animation starts.")],
                        ],
                        &[
                            &[Inline::Text("speed_reveal")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text("Controls the speed of the reveal animation.")],
                        ],
                        &[
                            &[Inline::Text("speed_segment")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text("Controls the speed of the animation.")],
                        ],
                        &[
                            &[Inline::Text("trigger")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Controls whether the animation should be triggered.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_animation_complete")],
                            &[Inline::Text("Option<Callback<()>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function when the animation completes.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_animation_start")],
                            &[Inline::Text("Option<Callback<()>>")],
                            &[],
                            &[Inline::Text("Callback function when the animation starts.")],
                        ],
                        &[
                            &[Inline::Text("segment_wrapper_class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling segment wrappers.",
                            )],
                        ],
                        &[
                            &[Inline::Text("container_transition")],
                            &[Inline::Text("Transition")],
                            &[Inline::Text(
                                "Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0))",
                            )],
                            &[Inline::Text("Optional transition for the container.")],
                        ],
                        &[
                            &[Inline::Text("segment_transition")],
                            &[Inline::Text("Option<Transition>")],
                            &[],
                            &[Inline::Text("Optional transition for the segments.")],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional inline styles for the component.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The text to show.")],
                        ],
                        &[
                            &[Inline::Text("per")],
                            &[Inline::Text("TextEffectPer")],
                            &[Inline::Text("TextEffectPer::Word")],
                            &[Inline::Text(
                                "Defines whether animation applies per word, character, or line.",
                            )],
                        ],
                        &[
                            &[Inline::Text("as")],
                            &[Inline::Text("TextEffectAs")],
                            &[Inline::Text("TextEffectAs::P")],
                            &[Inline::Text(
                                "The HTML tag to render, defaults to paragraph.",
                            )],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("Option<TextEffectVariants>")],
                            &[],
                            &[Inline::Text(
                                "Custom variants for container and item animations.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("preset")],
                            &[Inline::Text("TextEffectPreset")],
                            &[Inline::Text("TextEffectPreset::Fade")],
                            &[Inline::Text("Preset animations to apply to the text.")],
                        ],
                        &[
                            &[Inline::Text("delay")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[Inline::Text("Delay before the animation starts.")],
                        ],
                        &[
                            &[Inline::Text("speed_reveal")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text("Controls the speed of the reveal animation.")],
                        ],
                        &[
                            &[Inline::Text("speed_segment")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text("Controls the speed of the animation.")],
                        ],
                        &[
                            &[Inline::Text("trigger")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Controls whether the animation should be triggered.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_animation_complete")],
                            &[Inline::Text("Option<EventHandler<()>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function when the animation completes.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_animation_start")],
                            &[Inline::Text("Option<EventHandler<()>>")],
                            &[],
                            &[Inline::Text("Callback function when the animation starts.")],
                        ],
                        &[
                            &[Inline::Text("segment_wrapper_class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling segment wrappers.",
                            )],
                        ],
                        &[
                            &[Inline::Text("container_transition")],
                            &[Inline::Text("Transition")],
                            &[Inline::Text(
                                "Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0))",
                            )],
                            &[Inline::Text("Optional transition for the container.")],
                        ],
                        &[
                            &[Inline::Text("segment_transition")],
                            &[Inline::Text("Option<Transition>")],
                            &[],
                            &[Inline::Text("Optional transition for the segments.")],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional inline styles for the component.")],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "text-loop",
        title: "Text Loop - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "text-loop",
                label: "Text Loop",
                children: &[Inline::Text("Text Loop")],
            },
            Block::Paragraph(&[Inline::Text(
                "Text animation that transitions between multiple items, creating an engaging looping effect",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-loop-basic",
                    label: "Text Loop Basic",
                    children: &[Inline::Text("Text Loop Basic")],
                },
                Block::Preview(Example {
                    name: "text-loop-basic",
                    title: "Text loop basic",
                    file: "docs/text_loop/text_loop_basic.rs",
                    class: "min-h-0 py-12 px-12 justify-start items-start",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-loop-with-custom-variants-and-transition",
                    label: "Text Loop with custom variants and transition",
                    children: &[Inline::Text(
                        "Text Loop with custom variants and transition",
                    )],
                },
                Block::Preview(Example {
                    name: "text-loop-custom-variants-transition",
                    title: "Text loop custom variants transition",
                    file: "docs/text_loop/text_loop_custom_variants_transition.rs",
                    class: "min-h-0 py-12 px-12 justify-start items-start",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-loop-with-onindexchange",
                    label: "Text Loop with on_index_change",
                    children: &[Inline::Text("Text Loop with on_index_change")],
                },
                Block::Paragraph(&[
                    Inline::Text("You can use the "),
                    Inline::Code("on_index_change"),
                    Inline::Text(
                        " prop to trigger a callback function when the index changes. In this example, we use it to create alternating animation directions.",
                    ),
                ]),
                Block::Preview(Example {
                    name: "text-loop-on-index",
                    title: "Text loop on index",
                    file: "docs/text_loop/text_loop_on_index.rs",
                    class: "min-h-[124px] py-12 px-12 justify-start items-start",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-text-loop",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/text_loop.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "text-loop",
                label: "Text Loop",
                children: &[Inline::Text("Text Loop")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("items")],
                            &[Inline::Text("Vec<ViewFn>")],
                            &[],
                            &[Inline::Text("The items, in the order the loop shows them.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Additional CSS classes for styling.")],
                        ],
                        &[
                            &[Inline::Text("interval")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("2.0")],
                            &[Inline::Text(
                                "Time interval between text changes in seconds.",
                            )],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Transition")],
                            &[Inline::Text("Transition::tween(0.3, EASE_OUT)")],
                            &[Inline::Text(
                                "Animation transition settings. Can't be more than the interval.",
                            )],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("Signal<TextLoopVariants>")],
                            &[Inline::Text(
                                "TextLoopVariants { initial: Target { opacity: Some(0.0), y: Some(20.0), ..Target::NONE }, animate: Target { opacity: Some(1.0), y: Some(0.0), ..Target::NONE }, exit: Target { opacity: Some(0.0), y: Some(-20.0), ..Target::NONE }, }",
                            )],
                            &[Inline::Text("Custom animation variants.")],
                        ],
                        &[
                            &[Inline::Text("on_index_change")],
                            &[Inline::Text("Option<Callback<usize>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function that triggers when the index changes.",
                            )],
                        ],
                        &[
                            &[Inline::Text("trigger")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("true")],
                            &[Inline::Text("Whether to trigger the animation.")],
                        ],
                        &[
                            &[Inline::Text("mode")],
                            &[Inline::Text("PresenceMode")],
                            &[Inline::Text("PresenceMode::PopLayout")],
                            &[Inline::Text(
                                "How the next item enters while the last one leaves.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("items")],
                            &[Inline::Text("Vec<Element>")],
                            &[],
                            &[Inline::Text("The items, in the order the loop shows them.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Additional CSS classes for styling.")],
                        ],
                        &[
                            &[Inline::Text("interval")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("2.0")],
                            &[Inline::Text(
                                "Time interval between text changes in seconds.",
                            )],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Transition")],
                            &[Inline::Text("Transition::tween(0.3, EASE_OUT)")],
                            &[Inline::Text(
                                "Animation transition settings. Can't be more than the interval.",
                            )],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("TextLoopVariants")],
                            &[Inline::Text(
                                "TextLoopVariants { initial: Target { opacity: Some(0.0), y: Some(20.0), ..Target::NONE }, animate: Target { opacity: Some(1.0), y: Some(0.0), ..Target::NONE }, exit: Target { opacity: Some(0.0), y: Some(-20.0), ..Target::NONE }, }",
                            )],
                            &[Inline::Text("Custom animation variants.")],
                        ],
                        &[
                            &[Inline::Text("on_index_change")],
                            &[Inline::Text("Option<EventHandler<usize>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function that triggers when the index changes.",
                            )],
                        ],
                        &[
                            &[Inline::Text("trigger")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text("Whether to trigger the animation.")],
                        ],
                        &[
                            &[Inline::Text("mode")],
                            &[Inline::Text("PresenceMode")],
                            &[Inline::Text("PresenceMode::PopLayout")],
                            &[Inline::Text(
                                "How the next item enters while the last one leaves.",
                            )],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "text-morph",
        title: "Text Morph - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "text-morph",
                label: "Text Morph",
                children: &[Inline::Text("Text Morph")],
            },
            Block::Paragraph(&[Inline::Text(
                "Animates text by morphing shared letters between words, creating fluid transitions",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-morph-button",
                    label: "Text Morph Button",
                    children: &[Inline::Text("Text Morph Button")],
                },
                Block::Preview(Example {
                    name: "text-morph-button",
                    title: "Text morph button",
                    file: "docs/text_morph/text_morph_button.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-morph-input",
                    label: "Text Morph Input",
                    children: &[Inline::Text("Text Morph Input")],
                },
                Block::Preview(Example {
                    name: "text-morph-input",
                    title: "Text morph input",
                    file: "docs/text_morph/text_morph_input.rs",
                    class: "min-h-[300px] py-24 lg:px-32 px-8 items-end",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-text-morph",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/text_morph.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "textmorph",
                label: "TextMorph",
                children: &[Inline::Text("TextMorph")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("Signal<String>")],
                            &[],
                            &[Inline::Text("The text to show.")],
                        ],
                        &[
                            &[Inline::Text("as")],
                            &[Inline::Text("TextMorphAs")],
                            &[Inline::Text("TextMorphAs::P")],
                            &[Inline::Text(
                                "The HTML tag to render, defaults to paragraph.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional inline styles for the component.")],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("TextMorphVariants")],
                            &[Inline::Text(
                                "TextMorphVariants { initial: FADED, animate: OPAQUE, exit: FADED, }",
                            )],
                            &[Inline::Text(
                                "How a letter looks before it enters, while it shows, and once it has left.",
                            )],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Transition")],
                            &[Inline::Text(
                                "Transition::Spring(SpringOptions::physical(280.0, 18.0, 0.3))",
                            )],
                            &[Inline::Text(
                                "How a letter enters, leaves and slides to its new place.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The text to show.")],
                        ],
                        &[
                            &[Inline::Text("as")],
                            &[Inline::Text("TextMorphAs")],
                            &[Inline::Text("TextMorphAs::P")],
                            &[Inline::Text(
                                "The HTML tag to render, defaults to paragraph.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional inline styles for the component.")],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("TextMorphVariants")],
                            &[Inline::Text(
                                "TextMorphVariants { initial: FADED, animate: OPAQUE, exit: FADED, }",
                            )],
                            &[Inline::Text(
                                "How a letter looks before it enters, while it shows, and once it has left.",
                            )],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Transition")],
                            &[Inline::Text(
                                "Transition::Spring(SpringOptions::physical(280.0, 18.0, 0.3))",
                            )],
                            &[Inline::Text(
                                "How a letter enters, leaves and slides to its new place.",
                            )],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "text-roll",
        title: "Text Roll - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "text-roll",
                label: "Text Roll",
                children: &[Inline::Text("Text Roll")],
            },
            Block::Paragraph(&[Inline::Text(
                "A text roll component that rotates each character, fully customizable for nice text animations.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-roll-basic",
                    label: "Text Roll basic",
                    children: &[Inline::Text("Text Roll basic")],
                },
                Block::Preview(Example {
                    name: "text-roll-basic",
                    title: "Text roll basic",
                    file: "docs/text_roll/text_roll_basic.rs",
                    class: "px-4",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-roll-custom-variants",
                    label: "Text Roll custom variants",
                    children: &[Inline::Text("Text Roll custom variants")],
                },
                Block::Preview(Example {
                    name: "text-roll-custom-variants",
                    title: "Text roll custom variants",
                    file: "docs/text_roll/text_roll_custom_variants.rs",
                    class: "px-4",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-roll-custom-transition-delay",
                    label: "Text Roll custom transition delay",
                    children: &[Inline::Text("Text Roll custom transition delay")],
                },
                Block::Preview(Example {
                    name: "text-roll-custom-transition-delay",
                    title: "Text roll custom transition delay",
                    file: "docs/text_roll/text_roll_custom_transition_delay.rs",
                    class: "px-4",
                    is_replayable: true,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-text-roll",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/text_roll.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "text-roll",
                label: "Text Roll",
                children: &[Inline::Text("Text Roll")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("Signal<String>")],
                            &[],
                            &[Inline::Text("The text to show.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.5")],
                            &[Inline::Text("The duration of the animation.")],
                        ],
                        &[
                            &[Inline::Text("get_enter_delay")],
                            &[Inline::Text("Option<Callback<usize, f64>>")],
                            &[],
                            &[Inline::Text(
                                "The delay of the animation for each character.",
                            )],
                        ],
                        &[
                            &[Inline::Text("get_exit_delay")],
                            &[Inline::Text("Option<Callback<usize, f64>>")],
                            &[],
                            &[Inline::Text(
                                "The delay of the animation for each character.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("The class name to apply to the component.")],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Transition")],
                            &[Inline::Text("Transition::tween(0.5, EASE_IN)")],
                            &[Inline::Text("The transition of the animation.")],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("TextRollVariants")],
                            &[Inline::Text(
                                "TextRollVariants { enter: TextRollFace { initial: FACING, animate: TURNED_AWAY, }, exit: TextRollFace { initial: TURNED_AWAY, animate: FACING, }, }",
                            )],
                            &[Inline::Text("The variants of the animation.")],
                        ],
                        &[
                            &[Inline::Text("on_animation_complete")],
                            &[Inline::Text("Option<Callback<()>>")],
                            &[],
                            &[Inline::Text(
                                "The callback function to call when the animation is complete.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The text to show.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.5")],
                            &[Inline::Text("The duration of the animation.")],
                        ],
                        &[
                            &[Inline::Text("get_enter_delay")],
                            &[Inline::Text("Option<Callback<usize, f64>>")],
                            &[],
                            &[Inline::Text(
                                "The delay of the animation for each character.",
                            )],
                        ],
                        &[
                            &[Inline::Text("get_exit_delay")],
                            &[Inline::Text("Option<Callback<usize, f64>>")],
                            &[],
                            &[Inline::Text(
                                "The delay of the animation for each character.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("The class name to apply to the component.")],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Transition")],
                            &[Inline::Text("Transition::tween(0.5, EASE_IN)")],
                            &[Inline::Text("The transition of the animation.")],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("TextRollVariants")],
                            &[Inline::Text(
                                "TextRollVariants { enter: TextRollFace { initial: FACING, animate: TURNED_AWAY, }, exit: TextRollFace { initial: TURNED_AWAY, animate: FACING, }, }",
                            )],
                            &[Inline::Text("The variants of the animation.")],
                        ],
                        &[
                            &[Inline::Text("on_animation_complete")],
                            &[Inline::Text("Option<EventHandler<()>>")],
                            &[],
                            &[Inline::Text(
                                "The callback function to call when the animation is complete.",
                            )],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "text-scramble",
        title: "Text Scramble - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "text-scramble",
                label: "Text Scramble",
                children: &[Inline::Text("Text Scramble")],
            },
            Block::Paragraph(&[Inline::Text(
                "Text animation that transforms text by randomly cycling through characters before settling on the final content, creating an engaging cryptographic effect.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-scramble-basic",
                    label: "Text Scramble Basic",
                    children: &[Inline::Text("Text Scramble Basic")],
                },
                Block::Preview(Example {
                    name: "text-scramble-basic",
                    title: "Text scramble basic",
                    file: "docs/text_scramble/text_scramble_basic.rs",
                    class: "min-h-0 py-12 px-12 justify-start items-start",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-scramble-with-custom-trigger",
                    label: "Text Scramble with custom trigger",
                    children: &[Inline::Text("Text Scramble with custom trigger")],
                },
                Block::Preview(Example {
                    name: "text-scramble-custom-trigger",
                    title: "Text scramble custom trigger",
                    file: "docs/text_scramble/text_scramble_custom_trigger.rs",
                    class: "min-h-0 py-12 px-12 justify-start items-start",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-scramble-on-hover",
                    label: "Text Scramble on hover",
                    children: &[Inline::Text("Text Scramble on hover")],
                },
                Block::ByFlavour(ByFlavour {
                    leptos: &[Block::Paragraph(&[
                        Inline::Code("replay_on_hover"),
                        Inline::Text(
                            " scrambles the text again whenever the link or button it sits in is hovered or focused from the keyboard. With ",
                        ),
                        Inline::Code("trigger=false"),
                        Inline::Text(", it does not scramble on mount. "),
                        Inline::Code("stable_width"),
                        Inline::Text(
                            " keeps every character at the width of its final letter, so the link does not change size while it scrambles.",
                        ),
                    ])],
                    dioxus: &[Block::Paragraph(&[
                        Inline::Code("replay_on_hover"),
                        Inline::Text(
                            " scrambles the text again whenever the link or button it sits in is hovered or focused from the keyboard. With ",
                        ),
                        Inline::Code("trigger: false"),
                        Inline::Text(", it does not scramble on mount. "),
                        Inline::Code("stable_width"),
                        Inline::Text(
                            " keeps every character at the width of its final letter, so the link does not change size while it scrambles.",
                        ),
                    ])],
                }),
                Block::Preview(Example {
                    name: "text-scramble-hover",
                    title: "Text scramble hover",
                    file: "docs/text_scramble/text_scramble_hover.rs",
                    class: "min-h-0 py-12 px-12 justify-start items-start",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-scramble-in-view",
                    label: "Text Scramble in view",
                    children: &[Inline::Text("Text Scramble in view")],
                },
                Block::Paragraph(&[
                    Inline::Code("start_on_view"),
                    Inline::Text(" waits until the text scrolls into view, and "),
                    Inline::Code("delay"),
                    Inline::Text(" lines up several of them."),
                ]),
                Block::Preview(Example {
                    name: "text-scramble-in-view",
                    title: "Text scramble in view",
                    file: "docs/text_scramble/text_scramble_in_view.rs",
                    class: "min-h-0 py-12 px-12 justify-start items-start",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-scramble-with-custom-character-and-duration",
                    label: "Text Scramble with custom character and duration",
                    children: &[Inline::Text(
                        "Text Scramble with custom character and duration",
                    )],
                },
                Block::Preview(Example {
                    name: "text-scramble-custom-char-duration",
                    title: "Text scramble custom char duration",
                    file: "docs/text_scramble/text_scramble_custom_char_duration.rs",
                    class: "min-h-0 py-12 px-12 justify-start items-start",
                    is_replayable: true,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-text-scramble",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/text_scramble.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "textscramble",
                label: "TextScramble",
                children: &[Inline::Text("TextScramble")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("Signal<String>")],
                            &[],
                            &[Inline::Text("The text to show.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.8")],
                            &[Inline::Text("Duration of the effect.")],
                        ],
                        &[
                            &[Inline::Text("speed")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.04")],
                            &[Inline::Text("Speed of the effect.")],
                        ],
                        &[
                            &[Inline::Text("character_set")],
                            &[Inline::Text("String")],
                            &[Inline::Text(
                                "\"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789\"",
                            )],
                            &[Inline::Text("Set of characters for the scramble effect")],
                        ],
                        &[
                            &[Inline::Text("as")],
                            &[Inline::Text("TextScrambleAs")],
                            &[Inline::Text("TextScrambleAs::P")],
                            &[Inline::Text(
                                "The HTML tag to render, defaults to paragraph.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("trigger")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Controls whether the animation should be triggered.",
                            )],
                        ],
                        &[
                            &[Inline::Text("start_on_view")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Waits until the text is in view before the first scramble.",
                            )],
                        ],
                        &[
                            &[Inline::Text("replay_on_hover")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Scrambles again on hover or keyboard focus of the link or button the text sits in.",
                            )],
                        ],
                        &[
                            &[Inline::Text("delay")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[Inline::Text("Seconds before the scramble starts.")],
                        ],
                        &[
                            &[Inline::Text("stable_width")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Keeps each character at the width of its final letter.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_scramble_complete")],
                            &[Inline::Text("Option<Callback<()>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function when the animation completes.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_hover_start")],
                            &[Inline::Text("Option<Callback<()>>")],
                            &[],
                            &[Inline::Text(
                                "Called when a mouse or a pen comes over the text.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The text to show.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.8")],
                            &[Inline::Text("Duration of the effect.")],
                        ],
                        &[
                            &[Inline::Text("speed")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.04")],
                            &[Inline::Text("Speed of the effect.")],
                        ],
                        &[
                            &[Inline::Text("character_set")],
                            &[Inline::Text("String")],
                            &[Inline::Text(
                                "\"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789\"",
                            )],
                            &[Inline::Text("Set of characters for the scramble effect")],
                        ],
                        &[
                            &[Inline::Text("as")],
                            &[Inline::Text("TextScrambleAs")],
                            &[Inline::Text("TextScrambleAs::P")],
                            &[Inline::Text(
                                "The HTML tag to render, defaults to paragraph.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("trigger")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Controls whether the animation should be triggered.",
                            )],
                        ],
                        &[
                            &[Inline::Text("start_on_view")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Waits until the text is in view before the first scramble.",
                            )],
                        ],
                        &[
                            &[Inline::Text("replay_on_hover")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Scrambles again on hover or keyboard focus of the link or button the text sits in.",
                            )],
                        ],
                        &[
                            &[Inline::Text("delay")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("0.0")],
                            &[Inline::Text("Seconds before the scramble starts.")],
                        ],
                        &[
                            &[Inline::Text("stable_width")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Keeps each character at the width of its final letter.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_scramble_complete")],
                            &[Inline::Text("Option<EventHandler<()>>")],
                            &[],
                            &[Inline::Text(
                                "Callback function when the animation completes.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_hover_start")],
                            &[Inline::Text("Option<EventHandler<()>>")],
                            &[],
                            &[Inline::Text(
                                "Called when a mouse or a pen comes over the text.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::List(&[
                &[Inline::Text(
                    "Screen readers hear the final text, never the scrambled characters.",
                )],
                &[
                    Inline::Code("replay_on_hover"),
                    Inline::Text(
                        " listens to the nearest link, button, tab, menu item or label. Plain text outside one does not react to the pointer, and touch does not replay it.",
                    ),
                ],
                &[
                    Inline::Text("With reduced motion, the text never scrambles and "),
                    Inline::Code("on_scramble_complete"),
                    Inline::Text(" is called at once."),
                ],
            ]),
        ],
    },
    DocsPage {
        slug: "text-shimmer",
        title: "Text Shimmer - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "text-shimmer",
                label: "Text Shimmer",
                children: &[Inline::Text("Text Shimmer")],
            },
            Block::Paragraph(&[Inline::Text(
                "Shimmer effect on text. Easily adjust the duration and the spread of the shimmer effect.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-shimmer-basic",
                    label: "Text Shimmer Basic",
                    children: &[Inline::Text("Text Shimmer Basic")],
                },
                Block::Preview(Example {
                    name: "text-shimmer-basic",
                    title: "Text shimmer basic",
                    file: "docs/text_shimmer/text_shimmer_basic.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-shimmer-color",
                    label: "Text Shimmer Color",
                    children: &[Inline::Text("Text Shimmer Color")],
                },
                Block::Paragraph(&[
                    Inline::Text("You can use the "),
                    Inline::Code("[--base-color]"),
                    Inline::Text(" and "),
                    Inline::Code("[--base-gradient-color]"),
                    Inline::Text(" CSS variables to customize the color of the shimmer effect."),
                ]),
                Block::Preview(Example {
                    name: "text-shimmer-color",
                    title: "Text shimmer color",
                    file: "docs/text_shimmer/text_shimmer_color.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-text-shimmer",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/text_shimmer.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "textshimmer",
                label: "TextShimmer",
                children: &[Inline::Text("TextShimmer")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("Signal<String>")],
                            &[],
                            &[Inline::Text("The text the light crosses.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("2.0")],
                            &[Inline::Text("The duration of the shimmer effect.")],
                        ],
                        &[
                            &[Inline::Text("spread")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("2.0")],
                            &[Inline::Text("The spread of the shimmer effect.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The text the light crosses.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for styling the component.",
                            )],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("2.0")],
                            &[Inline::Text("The duration of the shimmer effect.")],
                        ],
                        &[
                            &[Inline::Text("spread")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("2.0")],
                            &[Inline::Text("The spread of the shimmer effect.")],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "text-shimmer-wave",
        title: "Text Shimmer Wave - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "text-shimmer-wave",
                label: "Text Shimmer Wave",
                children: &[Inline::Text("Text Shimmer Wave")],
            },
            Block::Paragraph(&[Inline::Text(
                "Shimmer wave effect on text. Easily adjust the wave effect, spread, duration, and more.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-shimmer-wave-basic",
                    label: "Text Shimmer Wave Basic",
                    children: &[Inline::Text("Text Shimmer Wave Basic")],
                },
                Block::Preview(Example {
                    name: "text-shimmer-wave-basic",
                    title: "Text shimmer wave basic",
                    file: "docs/text_shimmer_wave/text_shimmer_wave_basic.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "text-shimmer-wave-color",
                    label: "Text Shimmer Wave Color",
                    children: &[Inline::Text("Text Shimmer Wave Color")],
                },
                Block::Paragraph(&[
                    Inline::Text("You can use the "),
                    Inline::Code("[--base-color]"),
                    Inline::Text(" and "),
                    Inline::Code("[--base-gradient-color]"),
                    Inline::Text(" CSS variables to customize the color of the shimmer effect."),
                ]),
                Block::Preview(Example {
                    name: "text-shimmer-wave-color",
                    title: "Text shimmer wave color",
                    file: "docs/text_shimmer_wave/text_shimmer_wave_color.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-text-shimmer-wave",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/text_shimmer_wave.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("Signal<String>")],
                            &[],
                            &[Inline::Text("The text the wave runs through.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("The class name to apply to the component.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text("The duration of the wave effect.")],
                        ],
                        &[
                            &[Inline::Text("z_distance")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("10.0")],
                            &[Inline::Text("The distance of the wave effect.")],
                        ],
                        &[
                            &[Inline::Text("x_distance")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("2.0")],
                            &[Inline::Text("The distance of the wave effect.")],
                        ],
                        &[
                            &[Inline::Text("y_distance")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("-2.0")],
                            &[Inline::Text("The distance of the wave effect.")],
                        ],
                        &[
                            &[Inline::Text("spread")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text("The spread of the wave effect.")],
                        ],
                        &[
                            &[Inline::Text("scale_distance")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.1")],
                            &[Inline::Text("The scale distance of the wave effect.")],
                        ],
                        &[
                            &[Inline::Text("rotate_y_distance")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("10.0")],
                            &[Inline::Text("The rotateY distance of the wave effect.")],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Option<Transition>")],
                            &[],
                            &[Inline::Text("The transition of the wave effect.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("String")],
                            &[],
                            &[Inline::Text("The text the wave runs through.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("The class name to apply to the component.")],
                        ],
                        &[
                            &[Inline::Text("duration")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text("The duration of the wave effect.")],
                        ],
                        &[
                            &[Inline::Text("z_distance")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("10.0")],
                            &[Inline::Text("The distance of the wave effect.")],
                        ],
                        &[
                            &[Inline::Text("x_distance")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("2.0")],
                            &[Inline::Text("The distance of the wave effect.")],
                        ],
                        &[
                            &[Inline::Text("y_distance")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("-2.0")],
                            &[Inline::Text("The distance of the wave effect.")],
                        ],
                        &[
                            &[Inline::Text("spread")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.0")],
                            &[Inline::Text("The spread of the wave effect.")],
                        ],
                        &[
                            &[Inline::Text("scale_distance")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("1.1")],
                            &[Inline::Text("The scale distance of the wave effect.")],
                        ],
                        &[
                            &[Inline::Text("rotate_y_distance")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("10.0")],
                            &[Inline::Text("The rotateY distance of the wave effect.")],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Option<Transition>")],
                            &[],
                            &[Inline::Text("The transition of the wave effect.")],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "tilt",
        title: "Tilt - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "tilt",
                label: "Tilt",
                children: &[Inline::Text("Tilt")],
            },
            Block::Paragraph(&[Inline::Text(
                "3D tilt effect that responds to mouse movement, enhancing UI elements with a dynamic depth effect, customizable rotation factors and spring options.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "basic-tilt-card",
                    label: "Basic Tilt Card",
                    children: &[Inline::Text("Basic Tilt Card")],
                },
                Block::Preview(Example {
                    name: "tilt-card-1",
                    title: "Tilt card 1",
                    file: "docs/tilt/tilt_card_1.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "tilt-with-spotlight",
                    label: "Tilt with Spotlight",
                    children: &[Inline::Text("Tilt with Spotlight")],
                },
                Block::Paragraph(&[
                    Inline::Text("Example of the "),
                    Inline::Link {
                        href: "/docs/spotlight",
                        children: &[Inline::Text("Spotlight component")],
                    },
                    Inline::Text(" used with the Tilt component."),
                ]),
                Block::Preview(Example {
                    name: "tilt-spotlight",
                    title: "Tilt spotlight",
                    file: "docs/tilt/tilt_spotlight.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-tilt",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/tilt.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "border-trail",
                label: "Border Trail",
                children: &[Inline::Text("Border Trail")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Additional CSS classes for styling the tilt.")],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Additional CSS classes for styling the tilt.")],
                        ],
                        &[
                            &[Inline::Text("rotation_factor")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("15.0")],
                            &[Inline::Text(
                                "Controls the maximum rotation angle in degrees.",
                            )],
                        ],
                        &[
                            &[Inline::Text("is_revese")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Reverses the tilt effect's rotation direction.",
                            )],
                        ],
                        &[
                            &[Inline::Text("spring_options")],
                            &[Inline::Text("SpringOptions")],
                            &[Inline::Text("SpringOptions::NONE")],
                            &[Inline::Text("Spring options for the tilt effect.")],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Additional CSS classes for styling the tilt.")],
                        ],
                        &[
                            &[Inline::Text("style")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Additional CSS classes for styling the tilt.")],
                        ],
                        &[
                            &[Inline::Text("rotation_factor")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("15.0")],
                            &[Inline::Text(
                                "Controls the maximum rotation angle in degrees.",
                            )],
                        ],
                        &[
                            &[Inline::Text("is_revese")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text(
                                "Reverses the tilt effect's rotation direction.",
                            )],
                        ],
                        &[
                            &[Inline::Text("spring_options")],
                            &[Inline::Text("SpringOptions")],
                            &[Inline::Text("SpringOptions::NONE")],
                            &[Inline::Text("Spring options for the tilt effect.")],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "credits",
                label: "Credits",
                children: &[Inline::Text("Credits")],
            },
            Block::Paragraph(&[
                Inline::Text("Initiated by "),
                Inline::Link {
                    href: "https://github.com/AFPedreros",
                    children: &[Inline::Text("@AFPedreros")],
                },
            ]),
        ],
    },
    DocsPage {
        slug: "timeline-animation",
        title: "Timeline Animation - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "timeline-animation",
                label: "Timeline Animation",
                children: &[Inline::Text("Timeline Animation")],
            },
            Block::Paragraph(&[Inline::Text(
                "A vertical timeline whose line fills as the page scrolls, with entries that settle in once as they arrive.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "release-history",
                    label: "Release history",
                    children: &[Inline::Text("Release history")],
                },
                Block::Preview(Example {
                    name: "timeline-animation-releases",
                    title: "Timeline animation releases",
                    file: "docs/timeline_animation/timeline_animation_releases.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "changelog-with-authors",
                    label: "Changelog with authors",
                    children: &[Inline::Text("Changelog with authors")],
                },
                Block::Preview(Example {
                    name: "timeline-animation-changelog",
                    title: "Timeline animation changelog",
                    file: "docs/timeline_animation/timeline_animation_changelog.rs",
                    class: "",
                    is_replayable: true,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-timeline-animation",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/timeline_animation.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "timelineanimation",
                label: "TimelineAnimation",
                children: &[Inline::Text("TimelineAnimation")],
            },
            Block::Paragraph(&[Inline::Text(
                "The line fills up to the middle of the scrolling area, and each dot takes the primary colour when the line reaches it. Entries rise 8px and fade in over 300ms the first time they enter the view, then stay. With reduced motion, the line is full and every entry is in place from the start.",
            )]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[
                                Inline::Text("The "),
                                Inline::Code("TimelineAnimationItem"),
                                Inline::Text(" elements, in reading order."),
                            ],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the list.")],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<NodeRef<Div>>")],
                            &[],
                            &[Inline::Text(
                                "The scrolling element, when it is not the page. It needs a non-static position.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text("Optional CSS class for the list.")],
                        ],
                        &[
                            &[Inline::Text("container_ref")],
                            &[Inline::Text("Option<ScrollContainer>")],
                            &[],
                            &[Inline::Text(
                                "The scrolling element, when it is not the page. It needs a non-static position.",
                            )],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[
                                Inline::Text("The "),
                                Inline::Code("TimelineAnimationItem"),
                                Inline::Text(" elements, in reading order."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 3,
                id: "timelineanimationitem",
                label: "TimelineAnimationItem",
                children: &[Inline::Text("TimelineAnimationItem")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Children")],
                            &[],
                            &[Inline::Text(
                                "The content of the entry. Its first line sits next to the dot.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text("Classes of the entry, merged over "),
                                Inline::Code("relative ps-8 pb-10"),
                                Inline::Text(". The bottom padding is the gap."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text("Classes of the entry, merged over "),
                                Inline::Code("relative ps-8 pb-10"),
                                Inline::Text(". The bottom padding is the gap."),
                            ],
                        ],
                        &[
                            &[Inline::Text("children")],
                            &[Inline::Text("Element")],
                            &[],
                            &[Inline::Text(
                                "The content of the entry. Its first line sits next to the dot.",
                            )],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "toolbar-dynamic",
        title: "Toolbar Dynamic - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "toolbar-dynamic",
                label: "Toolbar Dynamic",
                children: &[Inline::Text("Toolbar Dynamic")],
            },
            Block::Paragraph(&[Inline::Text(
                "A toolbar that adjusts its width based on what you need to do. It starts small and can expand to offer more tools.",
            )]),
            Block::Preview(Example {
                name: "toolbar-dynamic",
                title: "Toolbar dynamic",
                file: "docs/toolbar_dynamic/toolbar_dynamic.rs",
                class: "",
                is_replayable: false,
            }),
        ],
    },
    DocsPage {
        slug: "toolbar-expandable",
        title: "Toolbar Expandable - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "toolbar-dynamic",
                label: "Toolbar Dynamic",
                children: &[Inline::Text("Toolbar Dynamic")],
            },
            Block::Paragraph(&[Inline::Text(
                "A toolbar that changes its height as needed. It grows to show more content and shrinks to save space, keeping your screen neat.",
            )]),
            Block::Preview(Example {
                name: "toolbar-expandable",
                title: "Toolbar expandable",
                file: "docs/toolbar_expandable/toolbar_expandable.rs",
                class: "",
                is_replayable: false,
            }),
        ],
    },
    DocsPage {
        slug: "transition-panel",
        title: "Transition Panel - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "transition-panel",
                label: "Transition Panel",
                children: &[Inline::Text("Transition Panel")],
            },
            Block::Paragraph(&[Inline::Text(
                "Easy way to switch between different pieces of content with enter and exit animations. It's perfect for enhancing user experience in areas such as onboarding card, settings adjustments, or any interactive content that requires a visual transition between states.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "tabs-with-transition-panel",
                    label: "Tabs with Transition Panel",
                    children: &[Inline::Text("Tabs with Transition Panel")],
                },
                Block::Preview(Example {
                    name: "transition-panel-tabs",
                    title: "Transition panel tabs",
                    file: "docs/transition_panel/transition_panel_tabs.rs",
                    class: "p-20",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "card-with-transition-panel",
                    label: "Card with Transition Panel",
                    children: &[Inline::Text("Card with Transition Panel")],
                },
                Block::Preview(Example {
                    name: "transition-panel-card",
                    title: "Transition panel card",
                    file: "docs/transition_panel/transition_panel_card.rs",
                    class: "p-4",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-transition-panel",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/transition_panel.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("active_index")],
                            &[Inline::Text("Signal<usize>")],
                            &[],
                            &[Inline::Text(
                                "The index of the currently active child element to display.",
                            )],
                        ],
                        &[
                            &[Inline::Text("panel")],
                            &[Inline::Text("Callback<usize, AnyView>")],
                            &[],
                            &[Inline::Text("Draws the panel at a place.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class to apply to the panel container for additional styling.",
                            )],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Signal<Transition>")],
                            &[Inline::Text(
                                "Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0))",
                            )],
                            &[Inline::Text(
                                "The transition settings from motion to control the animation effects.",
                            )],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("Signal<TransitionPanelVariants>")],
                            &[],
                            &[Inline::Text(
                                "Variants for each animation state (enter, center, exit) to customize animations.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("active_index")],
                            &[Inline::Text("usize")],
                            &[],
                            &[Inline::Text(
                                "The index of the currently active child element to display.",
                            )],
                        ],
                        &[
                            &[Inline::Text("panel")],
                            &[Inline::Text("Callback<usize, Element>")],
                            &[],
                            &[Inline::Text("Draws the panel at a place.")],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class to apply to the panel container for additional styling.",
                            )],
                        ],
                        &[
                            &[Inline::Text("transition")],
                            &[Inline::Text("Transition")],
                            &[Inline::Text(
                                "Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0))",
                            )],
                            &[Inline::Text(
                                "The transition settings from motion to control the animation effects.",
                            )],
                        ],
                        &[
                            &[Inline::Text("variants")],
                            &[Inline::Text("TransitionPanelVariants")],
                            &[],
                            &[Inline::Text(
                                "Variants for each animation state (enter, center, exit) to customize animations.",
                            )],
                        ],
                    ],
                }],
            }),
        ],
    },
    DocsPage {
        slug: "word-roll",
        title: "Word Roll - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "word-roll",
                label: "Word Roll",
                children: &[Inline::Text("Word Roll")],
            },
            Block::Paragraph(&[Inline::Text(
                "A short label that becomes its next wording one word at a time. The words that changed leave upward and blur, the new ones rise from below, and the words that stayed do not move.",
            )]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "billing-period-switch",
                    label: "Billing period switch",
                    children: &[Inline::Text("Billing period switch")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Only \"every month\" and \"$144 once a year\" roll; \"Billed\" stays. Switching to yearly rolls up, back to monthly rolls down.",
                )]),
                Block::Preview(Example {
                    name: "word-roll-billing",
                    title: "Word roll billing",
                    file: "docs/word_roll/word_roll_billing.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "seat-stepper",
                    label: "Seat stepper",
                    children: &[Inline::Text("Seat stepper")],
                },
                Block::Paragraph(&[Inline::Text(
                    "The seat count rolls as a word in the direction of the change. Going from 1 to 2 also rolls \"seat\" into \"seats\". The phrase eases to its new width, so the price beside it slides.",
                )]),
                Block::Preview(Example {
                    name: "word-roll-seats",
                    title: "Word roll seats",
                    file: "docs/word_roll/word_roll_seats.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "city-clock",
                    label: "City clock",
                    children: &[Inline::Text("City clock")],
                },
                Block::Paragraph(&[
                    Inline::Text(
                        "Every four seconds the next city and its time roll in; when the minute turns, only the time rolls. ",
                    ),
                    Inline::Code("labels"),
                    Inline::Text(
                        " reserves the widest city, so nothing around the clock moves. Screen readers hear one sentence with every time.",
                    ),
                ]),
                Block::Preview(Example {
                    name: "word-roll-clock",
                    title: "Word roll clock",
                    file: "docs/word_roll/word_roll_clock.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "status-label",
                    label: "Status label",
                    children: &[Inline::Text("Status label")],
                },
                Block::Paragraph(&[Inline::Text(
                    "A status that moves forward rolls up, and one that goes back rolls down.",
                )]),
                Block::Preview(Example {
                    name: "word-roll-status",
                    title: "Word roll status",
                    file: "docs/word_roll/word_roll_status.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-word-roll",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project-it-uses-the-animatedsize-primitive",
                        label: "Copy and paste the following code into your project. It uses the AnimatedSize primitive.",
                        children: &[
                            Inline::Text(
                                "Copy and paste the following code into your project. It uses the ",
                            ),
                            Inline::Code("AnimatedSize"),
                            Inline::Text(" primitive."),
                        ],
                    },
                    Block::Source {
                        file: "core/word_roll.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "wordroll",
                label: "WordRoll",
                children: &[Inline::Text("WordRoll")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text(
                                    "The label to show, split into words on spaces. Use either ",
                                ),
                                Inline::Code("text"),
                                Inline::Text(" or "),
                                Inline::Code("words"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("words")],
                            &[Inline::Text("MaybeProp<Vec<WordRollWord>>")],
                            &[],
                            &[
                                Inline::Text(
                                    "The words as a list. An entry may hold several words that roll together, or ",
                                ),
                                Inline::Code("WordRollWord::node"),
                                Inline::Text(" to place a view in the phrase."),
                            ],
                        ],
                        &[
                            &[Inline::Text("labels")],
                            &[Inline::Text("MaybeProp<Vec<String>>")],
                            &[],
                            &[Inline::Text(
                                "Every label the component can show. The widest one sets the width, so nothing around it moves.",
                            )],
                        ],
                        &[
                            &[Inline::Text("direction")],
                            &[Inline::Text("MaybeProp<WordRollDirection>")],
                            &[],
                            &[
                                Inline::Text("Forces the direction of the roll. "),
                                Inline::Code("Up"),
                                Inline::Text(
                                    " sends the old words up and brings the new ones from below.",
                                ),
                            ],
                        ],
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("MaybeProp<f64>")],
                            &[],
                            &[Inline::Text(
                                "A number the label follows, such as a seat count: when it grows the words roll up, when it shrinks they roll down.",
                            )],
                        ],
                        &[
                            &[Inline::Text("accessible_text")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "The sentence read by screen readers instead of the visible words, for a label that changes on its own.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for the wrapper. The font size, weight and colour are inherited.",
                            )],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("text")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text(
                                    "The label to show, split into words on spaces. Use either ",
                                ),
                                Inline::Code("text"),
                                Inline::Text(" or "),
                                Inline::Code("words"),
                                Inline::Text("."),
                            ],
                        ],
                        &[
                            &[Inline::Text("words")],
                            &[Inline::Text("Option<Vec<WordRollWord>>")],
                            &[],
                            &[
                                Inline::Text(
                                    "The words as a list. An entry may hold several words that roll together, or ",
                                ),
                                Inline::Code("WordRollWord::node"),
                                Inline::Text(" to place a node in the phrase."),
                            ],
                        ],
                        &[
                            &[Inline::Text("labels")],
                            &[Inline::Text("Option<Vec<String>>")],
                            &[],
                            &[Inline::Text(
                                "Every label the component can show. The widest one sets the width, so nothing around it moves.",
                            )],
                        ],
                        &[
                            &[Inline::Text("direction")],
                            &[Inline::Text("Option<WordRollDirection>")],
                            &[],
                            &[
                                Inline::Text("Forces the direction of the roll. "),
                                Inline::Code("Up"),
                                Inline::Text(
                                    " sends the old words up and brings the new ones from below.",
                                ),
                            ],
                        ],
                        &[
                            &[Inline::Text("value")],
                            &[Inline::Text("Option<f64>")],
                            &[],
                            &[Inline::Text(
                                "A number the label follows, such as a seat count: when it grows the words roll up, when it shrinks they roll down.",
                            )],
                        ],
                        &[
                            &[Inline::Text("accessible_text")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "The sentence read by screen readers instead of the visible words, for a label that changes on its own.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "Optional CSS class for the wrapper. The font size, weight and colour are inherited.",
                            )],
                        ],
                    ],
                }],
            }),
            Block::Paragraph(&[
                Inline::Text("Without "),
                Inline::Code("labels"),
                Inline::Text(
                    ", the width eases to the new words, so a longer label pushes what follows it smoothly instead of all at once. With neither ",
                ),
                Inline::Code("direction"),
                Inline::Text(" nor "),
                Inline::Code("value"),
                Inline::Text(", the words roll up."),
            ]),
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Paragraph(&[
                    Inline::Text(
                        "A node word keeps its place while its own content changes and rolls only when its ",
                    ),
                    Inline::Code("key"),
                    Inline::Text(
                        " changes. That is how a figure stays a Motion Number inside a rolling phrase: in ",
                    ),
                    Inline::Code(
                        "vec![WordRollWord::node(\"amount\", \"€150\", || view! { <MotionNumber value=150.0 /> }), \"a\".into(), \"month\".into()]",
                    ),
                    Inline::Text(", a new amount rolls its digits, and switching to "),
                    Inline::Code("vec![\"No\".into(), \"cap\".into()]"),
                    Inline::Text(" rolls the whole phrase."),
                ])],
                dioxus: &[Block::Paragraph(&[
                    Inline::Text(
                        "A node word keeps its place while its own content changes and rolls only when its ",
                    ),
                    Inline::Code("key"),
                    Inline::Text(
                        " changes. That is how a figure stays a Motion Number inside a rolling phrase: in ",
                    ),
                    Inline::Code(
                        "vec![WordRollWord::node(\"amount\", \"€150\", rsx! { MotionNumber { value: 150.0 } }), \"a\".into(), \"month\".into()]",
                    ),
                    Inline::Text(", a new amount rolls its digits, and switching to "),
                    Inline::Code("vec![\"No\".into(), \"cap\".into()]"),
                    Inline::Text(" rolls the whole phrase."),
                ])],
            }),
            Block::Paragraph(&[Inline::Text(
                "Screen readers hear the whole label once, never the rolling copy. Wrap a label that changes on a press in a polite live region to announce it. Under reduced motion the words fade to their new wording without moving.",
            )]),
            Block::Heading {
                level: 3,
                id: "compared-with-motion-number-and-text-roll",
                label: "Compared with Motion Number and Text Roll",
                children: &[Inline::Text("Compared with Motion Number and Text Roll")],
            },
            Block::Paragraph(&[Inline::Text(
                "Motion Number rolls the digits of a figure on a wheel; Word Roll rolls whole words, so use it for the wording around a figure and keep the figure itself in a Motion Number. Text Roll flips every letter of a label on hover, while Word Roll answers a change of the label.",
            )]),
            Block::Heading {
                level: 2,
                id: "credits",
                label: "Credits",
                children: &[Inline::Text("Credits")],
            },
            Block::Paragraph(&[Inline::Text(
                "The roll is inspired by the rotating city clock of the maintainer's portfolio.",
            )]),
        ],
    },
    DocsPage {
        slug: "word-rotate",
        title: "Word Rotate - ndekoui",
        is_ported: ByFlavour {
            leptos: true,
            dioxus: true,
        },
        blocks: &[
            Block::Heading {
                level: 1,
                id: "word-rotate",
                label: "Word Rotate",
                children: &[Inline::Text("Word Rotate")],
            },
            Block::Paragraph(&[Inline::Text(
                "Whole phrases sit on a small drum that turns on a timer. The next phrase turns in from one side with a light blur while the last one turns away, and the words around it slide to the new width instead of jumping.",
            )]),
            Block::Paragraph(&[Inline::Text(
                "It stops turning while the pointer rests on it, while it is off screen and while the tab is hidden, so nobody loses a phrase they were reading.",
            )]),
            Block::Paragraph(&[
                Inline::Text("Two other text pieces change their wording. "),
                Inline::Link {
                    href: "/docs/word-roll",
                    children: &[Inline::Text("Word Roll")],
                },
                Inline::Text(
                    " rolls only the words that changed when your state changes, such as a billing period. ",
                ),
                Inline::Link {
                    href: "/docs/text-loop",
                    children: &[Inline::Text("Text Loop")],
                },
                Inline::Text(
                    " loops any children with variants you write yourself. Word Rotate is the timed one, for whole phrases on marketing pages.",
                ),
            ]),
            Block::Heading {
                level: 2,
                id: "examples",
                label: "Examples",
                children: &[Inline::Text("Examples")],
            },
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "in-a-headline",
                    label: "In a headline",
                    children: &[Inline::Text("In a headline")],
                },
                Block::Paragraph(&[Inline::Text(
                    "The phrase changes width, and the end of the sentence slides with it.",
                )]),
                Block::Preview(Example {
                    name: "word-rotate-headline",
                    title: "Word rotate headline",
                    file: "docs/word_rotate/word_rotate_headline.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "whole-sentences",
                    label: "Whole sentences",
                    children: &[Inline::Text("Whole sentences")],
                },
                Block::Paragraph(&[Inline::Text(
                    "Longer tips turn downward every four seconds. Rest the pointer on a tip to keep it.",
                )]),
                Block::Preview(Example {
                    name: "word-rotate-tips",
                    title: "Word rotate tips",
                    file: "docs/word_rotate/word_rotate_tips.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Section(&[
                Block::Heading {
                    level: 3,
                    id: "with-a-pause-control",
                    label: "With a pause control",
                    children: &[Inline::Text("With a pause control")],
                },
                Block::Paragraph(&[
                    Inline::Text("A line that keeps changing needs a way to stop it. "),
                    Inline::Code("paused"),
                    Inline::Text(" holds the current phrase until it turns false again."),
                ]),
                Block::Preview(Example {
                    name: "word-rotate-pause",
                    title: "Word rotate pause",
                    file: "docs/word_rotate/word_rotate_pause.rs",
                    class: "",
                    is_replayable: false,
                }),
            ]),
            Block::Heading {
                level: 2,
                id: "installation",
                label: "Installation",
                children: &[Inline::Text("Installation")],
            },
            Block::InstallTabs {
                cli: &[Block::Install {
                    item: "motion-word-rotate",
                }],
                manual: &[Block::Steps(&[
                    Block::Step {
                        id: "copy-and-paste-the-following-code-into-your-project",
                        label: "Copy and paste the following code into your project.",
                        children: &[Inline::Text(
                            "Copy and paste the following code into your project.",
                        )],
                    },
                    Block::Source {
                        file: "core/word_rotate.rs",
                    },
                    Block::Step {
                        id: "update-the-import-paths-to-match-your-project-setup",
                        label: "Update the import paths to match your project setup.",
                        children: &[Inline::Text(
                            "Update the import paths to match your project setup.",
                        )],
                    },
                ])],
            },
            Block::Heading {
                level: 2,
                id: "component-api",
                label: "Component API",
                children: &[Inline::Text("Component API")],
            },
            Block::Heading {
                level: 3,
                id: "wordrotate",
                label: "WordRotate",
                children: &[Inline::Text("WordRotate")],
            },
            Block::ByFlavour(ByFlavour {
                leptos: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("words")],
                            &[Inline::Text("Signal<Vec<String>>")],
                            &[],
                            &[Inline::Text(
                                "The phrases, in order. One phrase never turns.",
                            )],
                        ],
                        &[
                            &[Inline::Text("interval")],
                            &[Inline::Text("Signal<f64>")],
                            &[Inline::Text("2.5")],
                            &[Inline::Text("Seconds each phrase stays.")],
                        ],
                        &[
                            &[Inline::Text("direction")],
                            &[Inline::Text("Signal<WordRotateDirection>")],
                            &[],
                            &[Inline::Text("Which way the drum turns.")],
                        ],
                        &[
                            &[Inline::Text("paused")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Holds the current phrase.")],
                        ],
                        &[
                            &[Inline::Text("pause_on_hover")],
                            &[Inline::Text("Signal<bool>")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Holds the current phrase while the pointer rests on it.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_index_change")],
                            &[Inline::Text("Option<Callback<usize>>")],
                            &[],
                            &[Inline::Text("Called with the index of each new phrase.")],
                        ],
                        &[
                            &[Inline::Text("accessible_text")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[Inline::Text(
                                "What screen readers hear in place of the turning phrase.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("MaybeProp<String>")],
                            &[],
                            &[
                                Inline::Text("Classes for the outer "),
                                Inline::Code("span"),
                                Inline::Text("."),
                            ],
                        ],
                    ],
                }],
                dioxus: &[Block::Table {
                    titles: &["Prop", "Type", "Default", "Description"],
                    rows: &[
                        &[
                            &[Inline::Text("words")],
                            &[Inline::Text("Vec<String>")],
                            &[],
                            &[Inline::Text(
                                "The phrases, in order. One phrase never turns.",
                            )],
                        ],
                        &[
                            &[Inline::Text("interval")],
                            &[Inline::Text("f64")],
                            &[Inline::Text("2.5")],
                            &[Inline::Text("Seconds each phrase stays.")],
                        ],
                        &[
                            &[Inline::Text("direction")],
                            &[Inline::Text("WordRotateDirection")],
                            &[],
                            &[Inline::Text("Which way the drum turns.")],
                        ],
                        &[
                            &[Inline::Text("paused")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("false")],
                            &[Inline::Text("Holds the current phrase.")],
                        ],
                        &[
                            &[Inline::Text("pause_on_hover")],
                            &[Inline::Text("bool")],
                            &[Inline::Text("true")],
                            &[Inline::Text(
                                "Holds the current phrase while the pointer rests on it.",
                            )],
                        ],
                        &[
                            &[Inline::Text("on_index_change")],
                            &[Inline::Text("Option<EventHandler<usize>>")],
                            &[],
                            &[Inline::Text("Called with the index of each new phrase.")],
                        ],
                        &[
                            &[Inline::Text("accessible_text")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[Inline::Text(
                                "What screen readers hear in place of the turning phrase.",
                            )],
                        ],
                        &[
                            &[Inline::Text("class")],
                            &[Inline::Text("Option<String>")],
                            &[],
                            &[
                                Inline::Text("Classes for the outer "),
                                Inline::Code("span"),
                                Inline::Text("."),
                            ],
                        ],
                    ],
                }],
            }),
            Block::Heading {
                level: 2,
                id: "accessibility-and-motion",
                label: "Accessibility and motion",
                children: &[Inline::Text("Accessibility and motion")],
            },
            Block::List(&[
                &[
                    Inline::Text("Screen readers hear one stable sentence ("),
                    Inline::Code("accessible_text"),
                    Inline::Text(
                        ") instead of a phrase that changes under them. The turning drum is hidden from them.",
                    ),
                ],
                &[Inline::Text(
                    "The drum turns only while it is on screen and the tab is visible, and holds still under the pointer. For a line that keeps changing on its own, add a pause control as in the third example.",
                )],
                &[
                    Inline::Text(
                        "A phrase turns in over 500ms with a strong ease-out and leaves in 350ms, fading faster than it turns. The width eases with the same spring as ",
                    ),
                    Inline::Code("AnimatedSize"),
                    Inline::Text("."),
                ],
                &[Inline::Text(
                    "With reduced motion, the phrases cross-fade and the width changes at once.",
                )],
            ]),
        ],
    },
];
