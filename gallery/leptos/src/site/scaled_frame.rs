//! A page drawn at desktop width, at rest, and shrunk to the width of its
//! tile, as `app/_site/scaled-frame.tsx` draws it. The frame loads the
//! gallery again at the page's address, so it waits until its tile comes
//! near the screen.

use leptos::html::Div;
use leptos::prelude::*;

use super::offscreen_pause::ViewWatch;
use crate::components::review::parts::use_container_width::use_container_width;

const FRAME_WIDTH: f64 = 1280.0;

const FRAME_HEIGHT: f64 = 800.0;

/// A page is loaded a little before its tile shows, then kept: scrolling
/// back never loads it twice.
const NEAR_MARGIN: &str = "240px 0px";

/// The address of a bare view that rests on its best picture instead of
/// playing. The script in `index.html` reads it.
fn still_src_of(src: &str) -> String {
    format!("{src}?still")
}

fn frame_style_of(width: f64) -> String {
    let scale = width / FRAME_WIDTH;
    format!("width: {FRAME_WIDTH}px; height: {FRAME_HEIGHT}px; transform: scale({scale});")
}

/// Whether `region` has come near the screen since the page opened.
fn use_near_screen(region: NodeRef<Div>) -> RwSignal<bool> {
    let is_near_screen = RwSignal::new(false);
    Effect::new(move |_| {
        // Once the region has come near, this run drops the last watch and
        // starts none.
        if is_near_screen.get() {
            return;
        }
        let Some(element) = region.get() else {
            return;
        };
        let report = move |is_near| {
            if is_near {
                is_near_screen.set(true);
            }
        };
        let Some(watch) = ViewWatch::new(&element, NEAR_MARGIN, report) else {
            return;
        };
        // Kept until this effect runs again or goes away: the watch is then
        // dropped, which stops it.
        let _ = StoredValue::new_local(watch);
    });
    is_near_screen
}

#[component]
pub fn ScaledFrame(
    /// The address of the page.
    src: String,
    /// What the frame is called.
    title: String,
) -> impl IntoView {
    let frame_box = NodeRef::<Div>::new();
    let width = use_container_width(frame_box, 0.0);
    let is_near_screen = use_near_screen(frame_box);
    let still_src = still_src_of(&src);
    let is_loaded = move || {
        let is_measured = width.get() > 0.0;
        is_measured && is_near_screen.get()
    };
    let frame_style = move || frame_style_of(width.get());
    view! {
        <div
            node_ref=frame_box
            class="bg-background relative aspect-[16/10] overflow-hidden rounded-lg"
        >
            <Show when=is_loaded>
                <iframe
                    src=still_src.clone()
                    title=title.clone()
                    tabindex="-1"
                    aria-hidden="true"
                    class="pointer-events-none absolute top-0 left-0 origin-top-left border-0"
                    style=frame_style
                ></iframe>
            </Show>
        </div>
    }
}
