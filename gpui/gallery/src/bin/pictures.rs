//! Draws the scenes without a window and saves them as pictures.
//!
//! `pictures [name..]`, all the scenes without a name.

use std::env;
use std::fs;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::prelude::*;
use gpui::{AnyElement, AnyWindowHandle, Context, HeadlessAppContext, Window, div, px, size};
use gpui_base::Root;
use ndekoui_gpui::theme::{FONT, Theme, theme};
use ndekoui_gpui_gallery::scenes::SCENES;

const FOLDER: &str = "pictures";
const FRAME: Duration = Duration::from_millis(16);
const FRAMES: usize = 40;
const WIDTHS: [f32; 2] = [1024.0, 375.0];
const HEIGHT: f32 = 700.0;

struct Page {
    draw: fn() -> AnyElement,
}

impl Render for Page {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p_6()
            .bg(theme().background)
            .text_color(theme().foreground)
            .font_family(FONT)
            .child((self.draw)())
    }
}

fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) {
    for _ in 0..FRAMES {
        cx.advance_clock(FRAME);
        cx.update_window(window, |_, window, _| window.refresh())
            .expect("a frame");
        cx.run_until_parked();
    }
}

fn shoot(cx: &mut HeadlessAppContext, name: &str, draw: fn() -> AnyElement, width: f32) {
    let window = cx
        .open_window(size(px(width), px(HEIGHT)), |window, cx| {
            let page = cx.new(|_| Page { draw });
            cx.new(|cx| Root::new(page, window, cx))
        })
        .expect("a window");
    let window = AnyWindowHandle::from(window);
    cx.run_until_parked();
    settle(cx, window);
    let started = Instant::now();
    let picture = cx.capture_screenshot(window).expect("a picture");
    let spent = started.elapsed();
    let path = format!("{FOLDER}/{name}.png");
    picture.save(path).expect("the picture file");
    println!("{name} {spent:?}");
}

fn main() {
    let asked: Vec<String> = env::args().skip(1).collect();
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
        for (name, draw) in SCENES {
            let is_asked = asked.is_empty() || asked.iter().any(|asked| asked == name);
            if !is_asked {
                continue;
            }
            for width in WIDTHS {
                shoot(&mut cx, &format!("{name}-{mode}-{width}"), draw, width);
            }
        }
    }
}
