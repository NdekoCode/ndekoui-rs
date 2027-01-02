//! Draws the items without a window and saves them as pictures.
//!
//! `pictures [name..]`, all the items without a name. A shelf name takes all its items.
//! Two variables of the shell change the pictures:
//! - `PICTURES_HEIGHT=2000` shows a long page further down;
//! - `PICTURES_DO="move 40,20; click 512,350; right 512,350; key down; type hello; wheel 512,350,-300; wait 500"`
//!   uses the item before the picture is taken. `50%,350` is the middle of a window of any width.

use std::env;
use std::fs;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use gpui::prelude::*;
use gpui::{
    AnyWindowHandle, HeadlessAppContext, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput, Point,
    ScrollDelta, ScrollEvent, ScrollSource, TouchPhase, point, px, size,
};
use gpui_base::Root;
use ndekoui_gpui::theme::Theme;
use ndekoui_gpui_gallery::assets::SiteFiles;
use ndekoui_gpui_gallery::catalogue::SHELVES;
use ndekoui_gpui_gallery::stage::{Page, Stage};

const FOLDER: &str = "pictures";
const FRAME: Duration = Duration::from_millis(16);
const FRAMES: usize = 40;
const WIDTHS: [f32; 2] = [1024.0, 375.0];
const HEIGHT: f32 = 700.0;

fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle, frames: usize) {
    for _ in 0..frames {
        cx.advance_clock(FRAME);
        cx.update_window(window, |_, window, cx| {
            window.simulate_next_frame(cx);
            window.refresh();
        })
        .expect("a frame");
        cx.run_until_parked();
    }
}

fn numbers(text: &str) -> Vec<f32> {
    let numbers = text.split(',').map(|part| part.trim().parse::<f32>());
    numbers.collect::<Result<_, _>>().expect("numbers")
}

fn place(text: &str) -> Point<Pixels> {
    let numbers = numbers(text);
    point(px(numbers[0]), px(numbers[1]))
}

fn move_to(position: Point<Pixels>, pressed_button: Option<MouseButton>) -> PlatformInput {
    PlatformInput::MouseMove(MouseMoveEvent {
        position,
        pressed_button,
        ..MouseMoveEvent::default()
    })
}

fn press_at(position: Point<Pixels>, button: MouseButton) -> PlatformInput {
    PlatformInput::MouseDown(MouseDownEvent {
        button,
        position,
        click_count: 1,
        ..MouseDownEvent::default()
    })
}

fn release_at(position: Point<Pixels>, button: MouseButton) -> PlatformInput {
    PlatformInput::MouseUp(MouseUpEvent {
        button,
        position,
        click_count: 1,
        ..MouseUpEvent::default()
    })
}

fn wheel_at(text: &str) -> PlatformInput {
    let numbers = numbers(text);
    let delta = point(px(0.0), px(numbers[2]));
    PlatformInput::Scroll(ScrollEvent {
        position: point(px(numbers[0]), px(numbers[1])),
        delta: ScrollDelta::Pixels(delta),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    })
}

/// Presses a key, lets the window draw, then releases it: buttons answer to the release.
fn strike(cx: &mut HeadlessAppContext, window: AnyWindowHandle, name: &str) {
    let key = Keystroke::parse(name.to_string().leak()).expect("a key");
    let pressed = key.clone();
    let is_enter = key.key == "enter";
    cx.update_window(window, |_, window, cx| {
        if is_enter {
            // `dispatch_keystroke` also writes a new line over the selection, which macOS does not.
            let press = PlatformInput::KeyDown(KeyDownEvent {
                keystroke: pressed,
                is_held: false,
                prefer_character_input: false,
            });
            window.dispatch_event(press, cx);
        } else {
            window.dispatch_keystroke(pressed, cx);
        }
    })
    .expect("a window that listens");
    settle(cx, window, 1);
    let release = PlatformInput::KeyUp(KeyUpEvent { keystroke: key });
    cx.update_window(window, |_, window, cx| {
        window.dispatch_event(release, cx);
    })
    .expect("a window that listens");
}

/// Writes the shares of the width of the window, such as `50%`, in pixels.
fn in_pixels(gesture: &str, width: f32) -> String {
    let words = gesture.split_inclusive([' ', ',']);
    let words = words.map(|word| {
        let share = word.trim_end_matches(',').strip_suffix('%');
        let share = share.and_then(|share| share.parse::<f32>().ok());
        match share {
            Some(share) => format!("{},", share / 100.0 * width),
            None => word.to_string(),
        }
    });
    words.collect()
}

/// One gesture of `PICTURES_DO`, then the time for its motion to end.
fn act(cx: &mut HeadlessAppContext, window: AnyWindowHandle, gesture: &str) {
    let (verb, rest) = gesture.split_once(' ').unwrap_or((gesture, ""));
    let mut inputs = Vec::new();
    match verb {
        "move" => inputs.push(move_to(place(rest), None)),
        "press" => inputs.push(press_at(place(rest), MouseButton::Left)),
        "drag" => inputs.push(move_to(place(rest), Some(MouseButton::Left))),
        "release" => inputs.push(release_at(place(rest), MouseButton::Left)),
        "wheel" => inputs.push(wheel_at(rest)),
        "click" => {
            let position = place(rest);
            inputs.push(move_to(position, None));
            inputs.push(press_at(position, MouseButton::Left));
            inputs.push(release_at(position, MouseButton::Left));
        }
        "right" => {
            let position = place(rest);
            inputs.push(move_to(position, None));
            inputs.push(press_at(position, MouseButton::Right));
            inputs.push(release_at(position, MouseButton::Right));
        }
        "key" | "type" | "wait" | "live" => {}
        _ => panic!("no such gesture: {verb}"),
    }
    for input in inputs {
        cx.update_window(window, |_, window, cx| {
            window.dispatch_event(input, cx);
        })
        .expect("a window that listens");
        settle(cx, window, 1);
    }
    if verb == "key" {
        strike(cx, window, rest);
    }
    if verb == "type" {
        for letter in rest.chars() {
            let name = letter.to_string().replace(' ', "space");
            strike(cx, window, &name);
        }
    }
    if verb == "live" {
        // The timers go as fast as the animations, as in a real window.
        let wait = rest.parse::<u64>().expect("milliseconds");
        let started = Instant::now();
        while started.elapsed() < Duration::from_millis(wait) {
            let drawn_at = Instant::now();
            settle(cx, window, 1);
            let left = FRAME.saturating_sub(drawn_at.elapsed());
            thread::sleep(left);
        }
        return;
    }
    if verb == "wait" {
        // The animations read the real time.
        let wait = rest.parse::<u64>().expect("milliseconds");
        let started = Instant::now();
        while started.elapsed() < Duration::from_millis(wait) {
            settle(cx, window, 1);
        }
        return;
    }
    settle(cx, window, FRAMES);
}

fn height_asked() -> f32 {
    let asked = env::var("PICTURES_HEIGHT").ok();
    asked.map_or(HEIGHT, |height| height.parse().expect("a height"))
}

fn shoot(cx: &mut HeadlessAppContext, page: &'static Page, mode: &str, width: f32) {
    let window = cx
        .open_window(size(px(width), px(height_asked())), |window, cx| {
            let stage = cx.new(|_| Stage { page });
            cx.new(|cx| Root::new(stage, window, cx))
        })
        .expect("a window");
    let window = AnyWindowHandle::from(window);
    cx.run_until_parked();
    settle(cx, window, FRAMES);
    let gestures = env::var("PICTURES_DO").unwrap_or_default();
    if !gestures.is_empty() {
        // GPUI tells the focus to an active window only.
        cx.update_window(window, |_, window, _| window.activate_window())
            .expect("a window to activate");
        cx.run_until_parked();
    }
    let gestures = gestures.split(';').map(str::trim);
    for gesture in gestures.filter(|gesture| !gesture.is_empty()) {
        act(cx, window, &in_pixels(gesture, width));
    }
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
        Arc::new(SiteFiles),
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
