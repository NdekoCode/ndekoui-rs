//! A page drawn at desktop width, at rest, and shrunk to the width of its
//! tile, as `app/_site/scaled-frame.tsx` draws it. The frame loads the
//! gallery again at the page's address, so it waits until its tile comes
//! near the screen.

use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use super::page_events::use_page_events;
use crate::components::review::parts::use_container_width::use_container_width;

const FRAME_WIDTH: f64 = 1280.0;

const FRAME_HEIGHT: f64 = 800.0;

/// Tells once that the element whose id it receives has come within 240px
/// of the window. A page is loaded a little before its tile shows, then
/// kept: scrolling back never loads it twice. It stops watching once it
/// receives `null`, and ends at once when the page has no such element.
const NEAR_SCREEN_WATCH: &str = r#"
const nearMargin = "240px 0px";
const boxId = await dioxus.recv();
const box = document.getElementById(boxId);
if (box !== null) {
  const report = (entries) => {
    const latest = entries.at(-1);
    if (latest.isIntersecting) {
      observer.disconnect();
      dioxus.send(true);
    }
  };
  const observer = new IntersectionObserver(report, { rootMargin: nearMargin });
  observer.observe(box);
  await dioxus.recv();
  observer.disconnect();
}
"#;

/// The address of a bare view that rests on its best picture instead of
/// playing. The script in `index.html` reads it.
fn still_src_of(src: &str) -> String {
    format!("{src}?still")
}

fn frame_style_of(width: f64) -> String {
    let scale = width / FRAME_WIDTH;
    format!("width: {FRAME_WIDTH}px; height: {FRAME_HEIGHT}px; transform: scale({scale});")
}

#[component]
pub fn ScaledFrame(
    /// The address of the page.
    src: String,
    /// What the frame is called.
    title: String,
) -> Element {
    let box_id = use_id();
    let frame_box = use_container_width(0.0);
    let mut is_near_screen = use_signal(|| false);
    let follow_screen = move |is_near: bool| is_near_screen.set(is_near);
    let watch = use_page_events(NEAR_SCREEN_WATCH, follow_screen);
    // Effects run once the box is on the page, where the script finds it.
    let watched_id = box_id.clone();
    use_effect(move || {
        let _ = watch.send(watched_id.clone());
    });
    let width = frame_box.width();
    let is_measured = width > 0.0;
    let is_loaded = is_measured && is_near_screen();
    rsx! {
        div {
            id: "{box_id}",
            "data-ndekoui-width": frame_box.mark(),
            onmounted: move |event| frame_box.on_mounted(event),
            class: "bg-background relative aspect-[16/10] overflow-hidden rounded-lg",
            if is_loaded {
                iframe {
                    src: still_src_of(&src),
                    title,
                    tabindex: "-1",
                    "aria-hidden": "true",
                    class: "pointer-events-none absolute top-0 left-0 origin-top-left border-0",
                    style: frame_style_of(width),
                }
            }
        }
    }
}
