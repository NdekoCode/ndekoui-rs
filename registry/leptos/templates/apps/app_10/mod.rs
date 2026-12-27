pub mod answers;
pub mod canvas;
pub mod composer;
pub mod data;
pub mod dom;
pub mod format;
pub mod model;
pub mod sidebar;
pub mod thread;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_interval;

use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;

use self::canvas::Canvas;
use self::dom::keep_focus;
use self::model::Studio;
use self::sidebar::Sidebar;
use self::thread::Thread;

const BEAT_MS: u64 = 45;

const CANVAS_SIDE: &str = "bg-card absolute inset-0 z-20 min-w-0 flex-col transition-opacity duration-200 starting:opacity-0 motion-reduce:transition-none @6xl:static @6xl:flex @6xl:flex-1 @6xl:rounded-xl @6xl:shadow-[0_1px_2px_rgb(0_0_0/0.04)] @6xl:hairline-ring @6xl:ring-border";

const THREAD_SIDE: &str = "outline-none bg-background @3xl:hairline-ring @3xl:ring-border flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden @3xl:rounded-xl";

fn thread_look_of(is_canvas_open: bool) -> &'static str {
    if is_canvas_open {
        return "invisible @6xl:visible";
    }
    ""
}

fn canvas_look_of(is_open: bool) -> &'static str {
    if is_open {
        return "flex";
    }
    "hidden"
}

#[derive(Clone, Copy)]
struct Place {
    editing: Option<usize>,
    is_side_open: bool,
    is_canvas_open: bool,
}

fn place_of(studio: &Studio) -> Place {
    Place {
        editing: studio.editing,
        is_side_open: studio.is_side_open,
        is_canvas_open: studio.is_canvas_open,
    }
}

fn landings_of(before: Place, now: Place) -> Vec<String> {
    let mut landings = Vec::new();
    if now.editing.is_some() {
        landings.push("textarea[aria-label='Edit this passage']".to_string());
    }
    if let Some(index) = before.editing {
        landings.push(format!("[data-passage='{index}']"));
    }
    if now.is_side_open {
        landings.push("[data-sheet-close='projects']".to_string());
    }
    if now.is_canvas_open {
        landings.push("[aria-label='Close the canvas']".to_string());
    }
    if before.is_side_open {
        landings.push("[aria-label='Open projects and files']".to_string());
    }
    if before.is_canvas_open {
        landings.push("[aria-label='Open the canvas']".to_string());
    }
    landings
}

#[component]
pub fn App10() -> impl IntoView {
    let studio = RwSignal::new(Studio::new());
    let is_streaming = Memo::new(move |_| studio.with(Studio::is_streaming));
    let is_side_open = Signal::derive(move || studio.with(|studio| studio.is_side_open));
    let is_canvas_open = Memo::new(move |_| studio.with(|studio| studio.is_canvas_open));
    let message = Memo::new(move |_| studio.with(|studio| studio.spoken.clone()));

    Effect::new(move |_| {
        if !is_streaming.get() {
            return;
        }
        let timer = start_interval(move || studio.update(Studio::beat), BEAT_MS);
        on_cleanup(move || timer.clear());
    });

    let last = StoredValue::new(studio.with_untracked(place_of));
    let keep = move || {
        let now = studio.with_untracked(place_of);
        let before = last.get_value();
        last.set_value(now);
        keep_focus(landings_of(before, now));
    };
    let handle_keys = move |event: ev::KeyboardEvent| {
        let is_escape = event.key() == "Escape";
        if !is_escape {
            return;
        }
        // NOTE: the sheet may have closed itself on this key already, which must not also stop the answer behind it.
        let was_side_open = last.with_value(|place| place.is_side_open);
        if was_side_open {
            studio.update(|studio| studio.is_side_open = false);
        } else {
            studio.update(Studio::escape);
        }
        keep();
    };
    let close_side = Callback::new(move |()| studio.update(|studio| studio.is_side_open = false));

    view! {
        <div
            tabindex="-1"
            on:click=move |_| keep()
            on:keydown=handle_keys
            class="outline-none bg-sidebar text-foreground @container h-dvh min-h-[40rem] w-full overflow-hidden"
        >
            <div class="relative flex h-full overflow-hidden">
                <div inert=move || is_side_open.get() class="flex min-w-0 flex-1">
                    <aside
                        aria-label="Projects and files"
                        class="hidden w-60 shrink-0 @3xl:block"
                    >
                        <Sidebar studio=studio />
                    </aside>
                    <div class="flex min-w-0 flex-1 gap-2 @3xl:py-2 @3xl:pe-2">
                        <main
                            tabindex="-1"
                            class=move || cn(&[THREAD_SIDE, thread_look_of(is_canvas_open.get())])
                        >
                            <Thread studio=studio />
                        </main>
                        <section
                            aria-label="Canvas"
                            class=move || cn(&[CANVAS_SIDE, canvas_look_of(is_canvas_open.get())])
                        >
                            <Canvas studio=studio />
                        </section>
                    </div>
                </div>
                <InlineSheet
                    name="projects"
                    label="Projects and files"
                    close_label="Close projects and files"
                    side=InlineSheetSide::Start
                    is_open=is_side_open
                    class="@3xl:hidden"
                    panel_class="bg-sidebar"
                    on_close=close_side
                >
                    <Sidebar studio=studio />
                </InlineSheet>
                <LiveRegion message=message />
            </div>
        </div>
    }
}
