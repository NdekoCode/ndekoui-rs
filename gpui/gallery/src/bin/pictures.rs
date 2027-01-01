//! Draws the items without a window and saves them as pictures.
//!
//! `pictures [name..]`, all the items without a name. A shelf name takes all its items.

use std::env;
use std::fs;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::prelude::*;
use gpui::{AnyWindowHandle, HeadlessAppContext, px, size};
use gpui_base::Root;
use ndekoui_gpui::theme::Theme;
use ndekoui_gpui_gallery::catalogue::SHELVES;
use ndekoui_gpui_gallery::stage::{Page, Stage};

const FOLDER: &str = "pictures";
const FRAME: Duration = Duration::from_millis(16);
const FRAMES: usize = 40;
const WIDTHS: [f32; 2] = [1024.0, 375.0];
const HEIGHT: f32 = 700.0;

fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) {
    for _ in 0..FRAMES {
        cx.advance_clock(FRAME);
        cx.update_window(window, |_, window, _| window.refresh())
            .expect("a frame");
        cx.run_until_parked();
    }
}

fn shoot(cx: &mut HeadlessAppContext, page: &'static Page, mode: &str, width: f32) {
    let window = cx
        .open_window(size(px(width), px(HEIGHT)), |window, cx| {
            let stage = cx.new(|_| Stage { page });
            cx.new(|cx| Root::new(stage, window, cx))
        })
        .expect("a window");
    let window = AnyWindowHandle::from(window);
    cx.run_until_parked();
    settle(cx, window);
    let started = Instant::now();
    let picture = cx.capture_screenshot(window).expect("a picture");
    let spent = started.elapsed();
    let name = page.name;
    let path = format!("{FOLDER}/{name}-{mode}-{width}.png");
    picture.save(path).expect("the picture file");
    println!("{name} {spent:?}");
}

fn pages_asked(asked: &[String]) -> Vec<&'static Page> {
    let mut pages = Vec::new();
    for (shelf, items) in SHELVES {
        let is_shelf_asked = asked.is_empty() || asked.iter().any(|name| name == shelf);
        for page in *items {
            let is_page_asked = asked.iter().any(|name| name == page.name);
            if is_shelf_asked || is_page_asked {
                pages.push(page);
            }
        }
    }
    pages
}

fn main() {
    let asked: Vec<String> = env::args().skip(1).collect();
    let pages = pages_asked(&asked);
    fs::create_dir_all(FOLDER).expect("the pictures folder");
    let platform = gpui_platform::current_platform(true);
    let text_system = platform.text_system();
    let mut cx = HeadlessAppContext::with_platform(
        text_system,
        Arc::new(()),
        gpui_platform::current_headless_renderer,
    );
    cx.update(gpui_base::init);
    for (mode, is_dark) in [("light", false), ("dark", true)] {
        cx.update(|cx| Theme::apply(cx, Theme::preset("rust", is_dark)));
        for page in &pages {
            for width in WIDTHS {
                shoot(&mut cx, page, mode, width);
            }
        }
    }
}
