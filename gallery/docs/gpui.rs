use super::content::{Block, ByFlavour, DocsPage, Inline, NavItem};

pub static GPUI_ITEM: NavItem = NavItem {
    name: "GPUI",
    slug: "gpui",
    is_new: true,
    is_updated: false,
};

const MANIFEST: &str = r#"[dependencies]
gpui = "=0.3.0"
gpui-base = "=1.2.0"
gpui_platform = { version = "=0.3.0", features = ["font-kit", "runtime_shaders", "wayland", "x11"] }"#;

const MAIN: &str = r#"mod components;

use gpui::prelude::*;
use gpui::{App, Context, Window, WindowOptions, div, relative};
use gpui_base::Root;
use ndekoui_gpui::theme::{FONT, Theme, theme};
use ndekoui_gpui::{PublicFiles, window_layers};

use crate::components::ui::button::Button;

struct Home;

impl Render for Home {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme();
        div()
            .size_full()
            .p_6()
            .font_family(FONT)
            .line_height(relative(1.5))
            .bg(theme.background)
            .text_color(theme.foreground)
            .child(Button::new().child("Save"))
            .child(window_layers())
    }
}

fn open(cx: &mut App) {
    gpui_base::init(cx);
    Theme::apply(cx, Theme::preset("rust", false));
    let opened = cx.open_window(WindowOptions::default(), |window, cx| {
        let view = cx.new(|_| Home);
        cx.new(|cx| Root::new(view, window, cx))
    });
    opened.detach_and_log_err(cx);
    cx.activate(true);
}

fn main() {
    let pictures = PublicFiles::new(concat!(env!("CARGO_MANIFEST_DIR"), "/public"));
    gpui_platform::application()
        .with_assets(pictures)
        .run(open);
}"#;

const PAGE: &str = r#"use ndekoui_gpui::html;
use ndekoui_gpui::look::{Look, Looked};
use ndekoui_gpui::state::provide;
use ndekoui_gpui::window_scroll::use_page_scroll;

// In the render of your view, with its `window` and `cx`.
let page = use_page_scroll(window, cx);
let content = provide(page, Footers03::new());
html::tag()
    .scroller(page)
    .look(Look::new().size_full().overflow_y_scroll())
    .child(content)"#;

const LOOK: &str = r#"use gpui::prelude::*;
use ndekoui_gpui::look::Look;
use ndekoui_gpui::theme::theme;

fn wide_pill() -> Look {
    Look::new()
        .rounded_full()
        .px_5()
        .hover(|look| look.bg(theme().accent))
}

Button::new().look(wide_pill()).child("Save")"#;

pub static GPUI: DocsPage = DocsPage {
    slug: "gpui",
    title: "GPUI - ndekoui",
    is_ported: ByFlavour {
        leptos: true,
        dioxus: true,
    },
    blocks: &[
        Block::Heading {
            level: 1,
            id: "gpui",
            label: "GPUI",
            children: &[Inline::Text("GPUI")],
        },
        Block::Paragraph(&[Inline::Text(
            "GPUI draws a native window on the graphics card, with no browser and no CSS. The items keep the names, the texts and the look they have in Leptos and Dioxus, and their code is written for GPUI.",
        )]),
        Block::Steps(&[
            Block::Step {
                id: "add-the-crates",
                label: "Add the crates",
                children: &[Inline::Text("Add the crates")],
            },
            Block::Paragraph(&[
                Inline::Text("In the "),
                Inline::Code("Cargo.toml"),
                Inline::Text(" of your app:"),
            ]),
            Block::Code {
                code: MANIFEST,
                language: "toml",
                class: "",
            },
            Block::Paragraph(&[
                Inline::Code("gpui-base"),
                Inline::Text(
                    " brings the behaviour: focus, keys, typing and layers. Each of its versions fits one version of ",
                ),
                Inline::Code("gpui"),
                Inline::Text(", so keep the "),
                Inline::Code("="),
                Inline::Text(" signs and move the three together."),
            ]),
            Block::Step {
                id: "set-the-project-up",
                label: "Set the project up",
                children: &[Inline::Text("Set the project up")],
            },
            Block::Command {
                line: "ndekoui init",
            },
            Block::Paragraph(&[
                Inline::Text("It tells GPUI from the "),
                Inline::Code("gpui"),
                Inline::Text(" line of your "),
                Inline::Code("Cargo.toml"),
                Inline::Text(", adds "),
                Inline::Code("ndekoui-gpui"),
                Inline::Text(
                    ", the crate the items stand on, and lists the calls your app does not make yet. There is no stylesheet to connect. ",
                ),
                Inline::Link {
                    href: "/docs/installation",
                    children: &[Inline::Text("Installation")],
                },
                Inline::Text(" shows how to get the command."),
            ]),
            Block::Step {
                id: "add-a-component",
                label: "Add a component",
                children: &[Inline::Text("Add a component")],
            },
            Block::Install { item: "button" },
            Block::Step {
                id: "start-the-app",
                label: "Start the app",
                children: &[Inline::Text("Start the app")],
            },
            Block::Paragraph(&[
                Inline::Text("Three calls come before the first item. "),
                Inline::Code("gpui_base::init"),
                Inline::Text(" runs once, when the app starts. "),
                Inline::Code("Theme::apply"),
                Inline::Text(" sets the colours. "),
                Inline::Code("Root"),
                Inline::Text(
                    " wraps the view of each window: without it, Tab does not move the focus and a dialog does not keep it. In that view, the line height is the one the items expect, and ",
                ),
                Inline::Code("window_layers"),
                Inline::Text(" speaks to screen readers. "),
                Inline::Code("PublicFiles"),
                Inline::Text(" reads the pictures that some items bring into "),
                Inline::Code("public"),
                Inline::Text(
                    ". The sample reads them in your project: to send the app to someone else, put that folder in the app and give its new place.",
                ),
            ]),
            Block::Code {
                code: MAIN,
                language: "rust",
                class: "",
            },
        ]),
        Block::Paragraph(&[
            Inline::Text("The "),
            Inline::Link {
                href: "https://github.com/NdekoCode/ndekoui-rs/tree/main/starters/gpui",
                children: &[Inline::Text("gpui starter")],
            },
            Inline::Text(
                " is a whole project set up this way. It also follows the light or dark setting of the system.",
            ),
        ]),
        Block::Heading {
            level: 2,
            id: "a-page-that-scrolls",
            label: "A page that scrolls",
            children: &[Inline::Text("A page that scrolls")],
        },
        Block::Paragraph(&[
            Inline::Text("A GPUI window does not scroll by itself. Make one box the page with "),
            Inline::Code("use_page_scroll"),
            Inline::Text(
                ", and the links to a section, the back to top button and the effects that follow the scroll use it.",
            ),
        ]),
        Block::Code {
            code: PAGE,
            language: "rust",
            class: "",
        },
        Block::Heading {
            level: 2,
            id: "the-theme",
            label: "The theme",
            children: &[Inline::Text("The theme")],
        },
        Block::Paragraph(&[
            Inline::Code("Theme::preset"),
            Inline::Text(" takes the name of a palette, then "),
            Inline::Code("true"),
            Inline::Text(" for dark. The ten palettes of the "),
            Inline::Link {
                href: "/themes",
                children: &[Inline::Text("themes page")],
            },
            Inline::Text(" are there, and "),
            Inline::Code("rust"),
            Inline::Text(" is the default. Call "),
            Inline::Code("Theme::apply"),
            Inline::Text(" again at any time, and every window is drawn with the new colours."),
        ]),
        Block::Paragraph(&[
            Inline::Text("In your own views, "),
            Inline::Code("theme()"),
            Inline::Text(" gives the colours. They have the names of the "),
            Inline::Link {
                href: "/docs/theming",
                children: &[Inline::Text("tokens")],
            },
            Inline::Text(", with an underscore for each dash: "),
            Inline::Code("primary-foreground"),
            Inline::Text(" is "),
            Inline::Code("theme().primary_foreground"),
            Inline::Text("."),
        ]),
        Block::Heading {
            level: 2,
            id: "looks",
            label: "Looks in place of classes",
            children: &[Inline::Text("Looks in place of classes")],
        },
        Block::Paragraph(&[
            Inline::Text("Where an item takes a "),
            Inline::Code("class"),
            Inline::Text(" on the web, it takes a "),
            Inline::Code("Look"),
            Inline::Text(
                " here. It has GPUI's style methods, named much like Tailwind's classes, and what you pass wins over the item's own.",
            ),
        ]),
        Block::Code {
            code: LOOK,
            language: "rust",
            class: "",
        },
        Block::Table {
            titles: &["On the web", "In a look"],
            rows: &[
                &[
                    &[Inline::Code("rounded-full px-5")],
                    &[Inline::Code(".rounded_full().px_5()")],
                ],
                &[
                    &[Inline::Code("hover:bg-accent")],
                    &[Inline::Code(".hover(|look| look.bg(theme().accent))")],
                ],
                &[
                    &[Inline::Code("dark:opacity-80")],
                    &[Inline::Code(".dark(|look| look.opacity(0.8))")],
                ],
                &[
                    &[Inline::Code("md:p-6")],
                    &[Inline::Code(".md(|look| look.p_6())")],
                ],
            ],
        },
        Block::Paragraph(&[
            Inline::Text("The other props are methods with the same names: "),
            Inline::Code("variant"),
            Inline::Text(", "),
            Inline::Code("size"),
            Inline::Text(", "),
            Inline::Code("disabled"),
            Inline::Text(". An item drawn in a loop also takes a "),
            Inline::Code(".key(..)"),
            Inline::Text(", so each row keeps its own state."),
        ]),
        Block::Heading {
            level: 2,
            id: "what-gpui-cannot-draw-yet",
            label: "What GPUI cannot draw yet",
            children: &[Inline::Text("What GPUI cannot draw yet")],
        },
        Block::List(&[
            &[
                Inline::Strong(&[Inline::Text("Blur behind a surface.")]),
                Inline::Text(
                    " GPUI does not blur what is under a panel. A denser veil takes its place.",
                ),
            ],
            &[
                Inline::Strong(&[Inline::Text("Sound and video.")]),
                Inline::Text(" GPUI has no player for either: your app brings its own."),
            ],
            &[
                Inline::Strong(&[Inline::Text("Depth.")]),
                Inline::Text(" A card that tilts on the web narrows and slides here."),
            ],
        ]),
        Block::Heading {
            level: 2,
            id: "on-this-site",
            label: "On this site",
            children: &[Inline::Text("On this site")],
        },
        Block::Paragraph(&[Inline::Text(
            "Choose GPUI in the switch beside the name: GPUI draws the items itself, in your browser, and the code windows open on their GPUI version. The small tiles of the lists and the pages around stay drawn by Leptos or Dioxus.",
        )]),
    ],
};
