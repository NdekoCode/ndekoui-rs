//! The page an item is shown on, in a window, in a browser and in the pictures.

use std::borrow::Cow;

use gpui::prelude::*;
use gpui::{AnyElement, App, Context, Pixels, Window, WindowOptions, div, px};
use gpui_base::Root;
use ndekoui_gpui::theme::{FONT, Theme, theme};
use ndekoui_gpui::window_layers;

use crate::catalogue::SHELVES;
use crate::components::core::confetti::ConfettiStage;
use crate::components::ui::sonner::Toaster;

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

pub fn page_named(name: &str) -> Option<&'static Page> {
    let mut pages = SHELVES.iter().flat_map(|(_, pages)| pages.iter());
    pages.find(|page| page.name == name)
}

pub struct Stage {
    pub page: &'static Page,
}

impl Render for Stage {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let item = (self.page.draw)();
        let body = match self.page.frame.max_width() {
            None => div().w_full().min_h_full().child(item),
            Some(width) => {
                let column = div()
                    .flex()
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
        let scroller = div()
            .id("stage")
            .size_full()
            .overflow_y_scroll()
            .child(body);
        div()
            .relative()
            .size_full()
            .bg(theme().card)
            .text_color(theme().foreground)
            .font_family(FONT)
            .child(scroller)
            .child(window_layers())
            .child(Toaster::new())
            .child(ConfettiStage::new())
    }
}

/// What to show: the name of the item, of the theme, and whether it is dark.
pub struct Request {
    pub item: String,
    pub theme: String,
    pub is_dark: bool,
}

impl Request {
    /// Reads `item=button-01&theme=rust&mode=dark`.
    pub fn read(query: &str) -> Self {
        let mut request = Self {
            item: String::new(),
            theme: String::from("rust"),
            is_dark: false,
        };
        for pair in query.trim_start_matches('?').split('&') {
            match pair.split_once('=') {
                Some(("item", value)) => request.item = value.to_string(),
                Some(("theme", value)) => request.theme = value.to_string(),
                Some(("mode", value)) => request.is_dark = value == "dark",
                _ => {}
            }
        }
        request
    }
}

/// Opens the item in a window, or on the page's canvas in a browser.
pub fn open(page: &'static Page, request: &Request, cx: &mut App) {
    let fonts = FONTS.map(Cow::Borrowed).to_vec();
    cx.text_system()
        .add_fonts(fonts)
        .expect("the fonts are read");
    gpui_base::init(cx);
    Theme::apply(cx, Theme::preset(&request.theme, request.is_dark));
    let opened = cx.open_window(WindowOptions::default(), move |window, cx| {
        let view = cx.new(move |_| Stage { page });
        cx.new(|cx| Root::new(view, window, cx))
    });
    opened.detach_and_log_err(cx);
    cx.activate(true);
}
