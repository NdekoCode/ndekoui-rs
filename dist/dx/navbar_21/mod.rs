use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    BookOpenIcon, InfoIcon, PlugIcon, QuoteIcon, RocketIcon, ShieldCheckIcon, UserCheckIcon,
    UserMultipleIcon,
};
use ndekoui_dioxus::motion::use_scroll_container;

use self::parts::logo::Logo;
use self::parts::mega_header::MegaHeader;
use self::parts::mega_inks::Ink;
use self::parts::mega_model::{
    HeaderActions, MegaMenuEntry, MenuCard, MenuColumn, MenuLink, MenuPhoto, NavLink,
};
use self::parts::mega_pictures::{
    assistant_picture, bubble_picture, code_picture, plan_picture, request_picture, status_chip,
    team_chip, tools_picture, topic_chip, widget_picture,
};

const PRODUCT: MegaMenuEntry = MegaMenuEntry {
    label: "Product",
    columns: &[
        MenuColumn {
            card: Some(MenuCard {
                label: "Requests",
                href: "#",
                line: "Clients ask. Your team decides.",
                picture: request_picture,
                ink: Ink::Indigo,
                photo: None,
            }),
            links: &[
                MenuLink {
                    label: "Forms",
                    href: "#",
                    line: None,
                    icon: None,
                },
                MenuLink {
                    label: "Shared inbox",
                    href: "#",
                    line: None,
                    icon: None,
                },
                MenuLink {
                    label: "Automations",
                    href: "#",
                    line: None,
                    icon: None,
                },
            ],
            more: None,
        },
        MenuColumn {
            card: Some(MenuCard {
                label: "Timeline",
                href: "#",
                line: "See what comes next.",
                picture: plan_picture,
                ink: Ink::Amber,
                photo: None,
            }),
            links: &[
                MenuLink {
                    label: "Calendar",
                    href: "#",
                    line: None,
                    icon: None,
                },
                MenuLink {
                    label: "Files and notes",
                    href: "#",
                    line: None,
                    icon: None,
                },
            ],
            more: None,
        },
        MenuColumn {
            card: Some(MenuCard {
                label: "Reports",
                href: "#",
                line: "Know where the time goes.",
                picture: bubble_picture,
                ink: Ink::Rose,
                photo: None,
            }),
            links: &[],
            more: None,
        },
        MenuColumn {
            card: Some(MenuCard {
                label: "Connections",
                href: "#",
                line: "Works with the tools you have.",
                picture: tools_picture,
                ink: Ink::Night,
                photo: None,
            }),
            links: &[MenuLink {
                label: "Webhooks",
                href: "#",
                line: None,
                icon: None,
            }],
            more: Some(NavLink {
                label: "All of the product",
                href: "#",
            }),
        },
    ],
};

const LEARN: MegaMenuEntry = MegaMenuEntry {
    label: "Learn",
    columns: &[
        MenuColumn {
            card: Some(MenuCard {
                label: "Stories",
                href: "#",
                line: "Learn from other teams.",
                picture: team_chip,
                ink: Ink::Tint,
                photo: Some(MenuPhoto {
                    src: "/images/scenes/scene-02.svg",
                    position: None,
                }),
            }),
            links: &[],
            more: None,
        },
        MenuColumn {
            card: Some(MenuCard {
                label: "Forum",
                href: "#",
                line: "What people ask today.",
                picture: topic_chip,
                ink: Ink::Tint,
                photo: Some(MenuPhoto {
                    src: "/images/scenes/scene-03.svg",
                    position: None,
                }),
            }),
            links: &[],
            more: None,
        },
        MenuColumn {
            card: Some(MenuCard {
                label: "First steps",
                href: "#",
                line: "Publish your first page.",
                picture: status_chip,
                ink: Ink::Tint,
                photo: Some(MenuPhoto {
                    src: "/images/scenes/scene-07.svg",
                    position: None,
                }),
            }),
            links: &[],
            more: None,
        },
        MenuColumn {
            card: None,
            links: &[
                MenuLink {
                    label: "Office hours",
                    href: "#",
                    line: Some("Ask a question to the team."),
                    icon: Some(UserCheckIcon),
                },
                MenuLink {
                    label: "Security",
                    href: "#",
                    line: Some("Where your files are kept, and who can open them."),
                    icon: Some(ShieldCheckIcon),
                },
                MenuLink {
                    label: "Forum rules",
                    href: "#",
                    line: Some("What to post, and what to leave out."),
                    icon: Some(UserMultipleIcon),
                },
                MenuLink {
                    label: "About us",
                    href: "#",
                    line: Some("Who we are and how we work."),
                    icon: Some(InfoIcon),
                },
            ],
            more: None,
        },
    ],
};

const BUILD: MegaMenuEntry = MegaMenuEntry {
    label: "Build",
    columns: &[
        MenuColumn {
            card: Some(MenuCard {
                label: "Help button",
                href: "#",
                line: "A chat on your own site, in one line.",
                picture: widget_picture,
                ink: Ink::Tint,
                photo: None,
            }),
            links: &[],
            more: None,
        },
        MenuColumn {
            card: Some(MenuCard {
                label: "API",
                href: "#",
                line: "Your projects, from your own code.",
                picture: code_picture,
                ink: Ink::Tint,
                photo: None,
            }),
            links: &[],
            more: None,
        },
        MenuColumn {
            card: Some(MenuCard {
                label: "Assistant",
                href: "#",
                line: "Ask about your week in plain words.",
                picture: assistant_picture,
                ink: Ink::Tint,
                photo: None,
            }),
            links: &[],
            more: None,
        },
        MenuColumn {
            card: None,
            links: &[
                MenuLink {
                    label: "Documentation",
                    href: "#",
                    line: Some("Every endpoint and every option."),
                    icon: Some(BookOpenIcon),
                },
                MenuLink {
                    label: "Quickstart",
                    href: "#",
                    line: Some("A first project in ten minutes."),
                    icon: Some(RocketIcon),
                },
                MenuLink {
                    label: "Examples",
                    href: "#",
                    line: Some("Small projects to copy and change."),
                    icon: Some(QuoteIcon),
                },
                MenuLink {
                    label: "Plugins",
                    href: "#",
                    line: Some("Add what is missing, or write your own."),
                    icon: Some(PlugIcon),
                },
            ],
            more: None,
        },
    ],
};

const MENUS: &[MegaMenuEntry] = &[PRODUCT, LEARN, BUILD];

const LINKS: &[NavLink] = &[
    NavLink {
        label: "Teams",
        href: "#",
    },
    NavLink {
        label: "Pricing",
        href: "#",
    },
];

const ACTIONS: HeaderActions = HeaderActions {
    secondary: NavLink {
        label: "Sign in",
        href: "#",
    },
    primary: NavLink {
        label: "Sign up",
        href: "#",
    },
    scrolled: NavLink {
        label: "Get started",
        href: "#",
    },
};

#[component]
fn HomeLink() -> Element {
    rsx! {
        a {
            href: "#",
            aria_label: "Home",
            class: "focus-visible:outline-ring flex items-center gap-2 focus-visible:outline-2 focus-visible:outline-offset-2",
            Logo {}
            span { class: "text-foreground text-lg font-semibold", "Acme" }
        }
    }
}

#[component]
fn Scene(src: &'static str, class: &'static str) -> Element {
    let scene_class = cn(&["h-112 w-full object-cover", class]);
    rsx! {
        img { src, alt: "", class: scene_class }
    }
}

#[component]
pub fn Navbar21() -> Element {
    let page = use_scroll_container();
    rsx! {
        div { class: "hairline-ring ring-border w-full overflow-x-auto rounded-2xl",
            div { class: "bg-background relative h-136 overflow-hidden rounded-2xl contain-layout [--navbar-window:34rem] lg:min-w-200",
                MegaHeader {
                    glass: true,
                    logo: rsx! {
                        HomeLink {}
                    },
                    menus: MENUS,
                    links: LINKS,
                    actions: ACTIONS,
                    scroller_ref: page,
                }
                div {
                    "data-ndekoui-scroll": page.mark(),
                    onmounted: move |event| page.on_mounted(event),
                    role: "region",
                    aria_label: "Page",
                    tabindex: "0",
                    class: "h-full overflow-y-auto outline-none",
                    Scene { src: "/images/scenes/scene-01.svg", class: "dark:hidden" }
                    Scene { src: "/images/scenes/scene-07.svg", class: "hidden dark:block" }
                    div { class: "mx-auto max-w-xl space-y-3 px-6 py-20 text-center",
                        p { class: "text-xl font-medium text-balance",
                            "Plan the week with your whole team"
                        }
                        p { class: "text-muted-foreground text-sm text-pretty",
                            "Scroll this page: the bar draws in, turns to glass and keeps a single button."
                        }
                    }
                    div { class: "mx-auto grid max-w-3xl gap-3 px-6 pb-20 sm:grid-cols-3",
                        div { class: "bg-foreground/5 h-40 rounded-xl" }
                        div { class: "bg-foreground/5 h-40 rounded-xl" }
                        div { class: "bg-foreground/5 h-40 rounded-xl" }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
