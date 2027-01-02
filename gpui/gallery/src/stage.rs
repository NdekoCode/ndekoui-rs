//! The page an item is shown on, in a window, in a browser and in the pictures.

use std::borrow::Cow;

use gpui::prelude::*;
use gpui::{AnyElement, App, Context, Pixels, Window, WindowOptions, div, px, relative};
use gpui_base::Root;
use ndekoui_gpui::html;
use ndekoui_gpui::look::{Look, Looked};
use ndekoui_gpui::photos::show_photos;
use ndekoui_gpui::state::provide;
use ndekoui_gpui::theme::{FONT, Theme, theme};
use ndekoui_gpui::window_layers;
use ndekoui_gpui::window_scroll::use_page_scroll;

use crate::assets::SiteFiles;
use crate::components::core::confetti::ConfettiStage;
use crate::components::ui::sonner::Toaster;
use crate::palette::theme_asked;
use crate::photos::find_photo;

const FONTS: [&[u8]; 6] = [
    include_bytes!("../fonts/Geist-Regular.ttf"),
    include_bytes!("../fonts/Geist-Medium.ttf"),
    include_bytes!("../fonts/Geist-SemiBold.ttf"),
    include_bytes!("../fonts/Geist-Bold.ttf"),
    include_bytes!("../fonts/GeistMono-Regular.ttf"),
    include_bytes!("../fonts/GeistMono-Medium.ttf"),
];

/// How wide the site lets an item grow.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Frame {
    Compact,
    Wide,
    Full,
    /// A block or a template: the whole page, without a margin.
    Page,
}

impl Frame {
    fn max_width(self) -> Option<Pixels> {
        match self {
            Self::Compact => Some(px(384.0)),
            Self::Wide => Some(px(672.0)),
            Self::Full => Some(px(1024.0)),
            Self::Page => None,
        }
    }
}

pub struct Page {
    pub name: &'static str,
    pub frame: Frame,
    pub draw: fn() -> AnyElement,
}

fn page_named(shelves: &[&'static [Page]], name: &str) -> Option<&'static Page> {
    let mut pages = shelves.iter().flat_map(|pages| pages.iter());
    pages.find(|page| page.name == name)
}

pub struct Stage {
    pub page: &'static Page,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page_scroll = use_page_scroll(window, cx);
        let item = provide(page_scroll, (self.page.draw)());
        let body = match self.page.frame.max_width() {
            None => div().w_full().min_h_full().child(item),
            Some(width) => {
                // As tall as the page: some examples hang at the bottom of what holds them.
                let column = div()
                    .flex()
                    .self_stretch()
                    .items_center()
                    .w_full()
                    .max_w(width)
                    .justify_center()
                    .child(item);
                div()
                    .flex()
                    .w_full()
                    .min_h_full()
                    .items_center()
                    .justify_center()
                    .p_6()
                    .child(column)
            }
        };
        let surface = match self.page.frame {
            Frame::Page => theme().background,
            Frame::Compact | Frame::Wide | Frame::Full => theme().card,
        };
        // A scroll box of the runtime: the links to a section and "Back to top" move it.
        let scroller = html::tag()
            .scroller(page_scroll)
            .look(Look::new().size_full().overflow_y_scroll())
            .child(body);
        // The look tells the colour behind to what fades or is cut on it.
        div()
            .look(
                Look::new()
                    .relative()
                    .size_full()
                    .bg(surface)
                    .text_color(theme().foreground)
                    .font_family(FONT)
                    .line_height(relative(1.5)),
            )
            .child(scroller)
            .child(window_layers())
            .child(Toaster::new())
            .child(ConfettiStage::new())
    }
}

/// What to show: the name of the item, of the theme, and whether it is dark.
pub struct Request {
    pub item: String,
    pub theme: Theme,
}

impl Request {
    /// Reads `item=button-01&theme=rust&mode=dark`.
    pub fn read(query: &str) -> Self {
        let mut item = "";
        let mut preset = "rust";
        let mut is_dark = false;
        for pair in query.trim_start_matches('?').split('&') {
            match pair.split_once('=') {
                Some(("item", value)) => item = value,
                Some(("theme", value)) => preset = value,
                Some(("mode", value)) => is_dark = value == "dark",
                _ => {}
            }
        }
        Self {
            item: item.to_string(),
            theme: theme_asked(query, preset, is_dark),
        }
    }
}

/// Opens the item in a window, or on the page's canvas in a browser.
fn open(page: &'static Page, request: &Request, cx: &mut App) {
    let fonts = FONTS.map(Cow::Borrowed).to_vec();
    cx.text_system()
        .add_fonts(fonts)
        .expect("the fonts are read");
    gpui_base::init(cx);
    Theme::apply(cx, request.theme);
    show_photos(find_photo);
    let opened = cx.open_window(WindowOptions::default(), move |window, cx| {
        let view = cx.new(move |_| Stage { page });
        cx.new(|cx| Root::new(view, window, cx))
    });
    opened.detach_and_log_err(cx);
    cx.activate(true);
}

/// Shows an item of these shelves: the argument of the program, or `?item=<item>` of the page.
pub fn start(shelves: &[&'static [Page]]) {
    let request = asked();
    let Some(page) = page_named(shelves, &request.item) else {
        eprintln!("No item is named {:?}.", request.item);
        return;
    };
    run(move |cx| open(page, &request, cx));
}

#[cfg(not(target_family = "wasm"))]
fn asked() -> Request {
    let query = std::env::args().nth(1).unwrap_or_default();
    Request::read(&query)
}

#[cfg(not(target_family = "wasm"))]
fn run(show: impl FnOnce(&mut App) + 'static) {
    gpui_platform::application()
        .with_assets(SiteFiles)
        .run(show);
}

#[cfg(target_family = "wasm")]
fn asked() -> Request {
    let window = web_sys::window().expect("a page has a window");
    let query = window.location().search().unwrap_or_default();
    Request::read(&query)
}

#[cfg(target_family = "wasm")]
fn run(show: impl FnOnce(&mut App) + 'static) {
    gpui_platform::web_init();
    gpui_platform::single_threaded_web()
        .with_assets(SiteFiles)
        .run(show);
}
