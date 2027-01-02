use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    BookOpenIcon, InfoIcon, PlugIcon, QuoteIcon, RocketIcon, ShieldCheckIcon, UserCheckIcon,
    UserMultipleIcon,
};
use ndekoui_gpui::motion::use_scroll_container;
use ndekoui_gpui::prelude::*;

use super::parts::logo::Logo;
use super::parts::mega_header::MegaHeader;
use super::parts::mega_inks::Ink;
use super::parts::mega_model::{
    HeaderActions, MegaMenuEntry, MenuCard, MenuColumn, MenuLink, MenuPhoto, NavLink,
};
use super::parts::mega_pictures::{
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

struct HomeLink {
    key: Key,
}

component!(HomeLink);

impl HomeLink {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for HomeLink {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        html::anchor()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_2()
                    .focus_visible(|look| {
                        look.outline(px(2.0), theme().ring).outline_offset(px(2.0))
                    }),
            )
            .href("#")
            .aria_label("Home")
            .child(Logo::new())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .text_lg()
                            .line_height(rems(1.75))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child("Acme"),
            )
    }
}

struct Scene {
    key: Key,
    src: &'static str,
    look: Look,
}

component!(Scene);

impl Scene {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            src: "",
            look: Look::new(),
        }
    }

    pub fn src(mut self, src: &'static str) -> Self {
        self.src = src;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Scene {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { src, look, .. } = self;

        let scene_look = cn([
            Look::new()
                .h(rems(28.0))
                .w_full()
                .object_fit(ObjectFit::Cover),
            look,
        ]);
        img(src).look(scene_look).aria_label("")
    }
}

pub struct Navbar21 {
    key: Key,
}

component!(Navbar21);
ndekoui_gpui::default_new!(Navbar21);

#[allow(dead_code)]
impl Navbar21 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Navbar21 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let page = use_scroll_container(window, cx);
        div()
            .look(
                Look::new()
                    .ring(theme().hairline, theme().border)
                    .w_full()
                    .overflow_x_scroll()
                    .rounded(theme().radius_2xl),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().background)
                            .relative()
                            .h(rems(34.0))
                            .overflow_hidden()
                            .rounded(theme().radius_2xl)
                            .var("navbar-window", rems(34.0))
                            .lg(|look| look.min_w(rems(50.0))),
                    )
                    .child(
                        MegaHeader::new(MENUS, LINKS, ACTIONS)
                            .glass(true)
                            .logo(HomeLink::new().into_any_element())
                            .scroller_ref(page),
                    )
                    .child(
                        html::tag()
                            .look(Look::new().h_full().overflow_y_scroll())
                            .scroller(page)
                            .role(Role::Region)
                            .aria_label("Page")
                            .tabindex(0)
                            .child(
                                Scene::new()
                                    .look(Look::new().dark(|look| look.hidden()))
                                    .src("/images/scenes/scene-01.svg"),
                            )
                            .child(
                                Scene::new()
                                    .look(Look::new().hidden().dark(|look| look.block()))
                                    .src("/images/scenes/scene-07.svg"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .mx_auto()
                                            .max_w(rems(36.0))
                                            .flex()
                                            .flex_col()
                                            .gap_y_3()
                                            .px_6()
                                            .py_20()
                                            .text_center(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_xl()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .balance(),
                                            )
                                            .child("Plan the week with your whole team"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_sm()
                                                    .line_height(rems(1.25)),
                                            )
                                            .child(
                                                "Scroll this page: the bar draws in, turns to glass and keeps a single button.",
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .mx_auto()
                                            .grid()
                                            .max_w(rems(48.0))
                                            .gap_3()
                                            .px_6()
                                            .pb_20()
                                            .sm(|look| look.grid_cols(3)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().foreground.opacity(0.05))
                                                    .h_40()
                                                    .rounded(theme().radius_xl),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().foreground.opacity(0.05))
                                                    .h_40()
                                                    .rounded(theme().radius_xl),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().foreground.opacity(0.05))
                                                    .h_40()
                                                    .rounded(theme().radius_xl),
                                            ),
                                    ),
                            ),
                    ),
            )
    }
}
