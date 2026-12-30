use leptos::html::Div;
use leptos::prelude::*;

use super::offscreen_pause::ViewWatch;
use crate::components::review::parts::use_container_width::use_container_width;

const FRAME_WIDTH: f64 = 1280.0;

const FRAME_HEIGHT: f64 = 800.0;

const NEAR_MARGIN: &str = "600px 0px";

fn still_src_of(src: &str) -> String {
    format!("{src}?still")
}

fn frame_style_of(width: f64) -> String {
    let scale = width / FRAME_WIDTH;
    format!("width: {FRAME_WIDTH}px; height: {FRAME_HEIGHT}px; transform: scale({scale});")
}

fn use_near_screen(region: NodeRef<Div>) -> RwSignal<bool> {
    let is_near_screen = RwSignal::new(false);
    Effect::new(move |_| {
        let Some(element) = region.get() else {
            return;
        };
        let report = move |is_near| is_near_screen.set(is_near);
        let Some(watch) = ViewWatch::new(&element, NEAR_MARGIN, report) else {
            return;
        };
        let _ = StoredValue::new_local(watch);
    });
    is_near_screen
}

#[component]
pub fn ScaledFrame(src: String, title: String) -> impl IntoView {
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
            class="bg-background relative aspect-[16/10] overflow-hidden rounded-[1rem]"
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
