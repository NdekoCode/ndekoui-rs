pub mod call_bar;
pub mod data;
pub mod dom;
pub mod face;
pub mod floor;
pub mod model;
pub mod people;
pub mod room_panel;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, use_cleanup_effect};

use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::call_bar::CallBar;
use self::floor::Floor;
use self::model::{Office, room_of};
use self::people::People;
use self::room_panel::{RoomPanel, close_room};

const TICK_MS: u64 = 1_000;

const PANEL: &str = "bg-card absolute inset-x-0 bottom-0 z-10 h-[70%] rounded-t-2xl shadow-lg transition-[translate,opacity] duration-200 ease-(--ease-out-strong) starting:translate-y-4 starting:opacity-0 motion-reduce:transition-none @5xl:hairline-ring @5xl:ring-border @5xl:static @5xl:z-0 @5xl:my-3 @5xl:mr-3 @5xl:h-auto @5xl:w-80 @5xl:shrink-0 @5xl:rounded-xl @5xl:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn side_look_of(is_people: bool) -> &'static str {
    if is_people {
        return "flex";
    }
    "hidden @3xl:flex"
}

fn floor_look_of(is_people: bool) -> &'static str {
    if is_people {
        return "hidden @3xl:flex";
    }
    "flex"
}

fn panel_look_of(has_picked: bool) -> &'static str {
    if has_picked {
        return "";
    }
    "hidden @5xl:block"
}

fn act_on_key(event: &KeyboardEvent, mut office: Signal<Office>) {
    if event.modifiers().ctrl() || event.modifiers().meta() {
        return;
    }
    let key = event.key().to_string();
    match key.as_str() {
        "m" | "M" => office.write().toggle_mic(),
        "v" | "V" => office.write().toggle_camera(),
        "Escape" => close_room(office),
        _ => {}
    }
}

#[component]
pub fn App15() -> Element {
    let mut office = use_signal(Office::new);
    let mut tab = use_signal(|| "floor".to_string());
    use_cleanup_effect(move || {
        let timer = start_interval(move || office.write().tick(), TICK_MS);
        on_cleanup(move || timer.clear());
    });
    let is_people = tab() == "people";
    let selected = office.read().selected;
    let has_picked = office.read().has_picked;
    let present = office.read().present_text();
    let message = office.read().spoken.clone();
    let choose = move |id: String| {
        tab.set(id);
        office.write().close();
    };
    rsx! {
        div {
            tabindex: "-1",
            onkeydown: move |event: KeyboardEvent| act_on_key(&event, office),
            class: "bg-sidebar text-foreground @container h-dvh min-h-[40rem] w-full overflow-hidden outline-none",
            div { class: "relative flex h-full",
                aside { "aria-label": "People", class: cn(&["w-full shrink-0 flex-col gap-3 px-1 pt-3 @3xl:w-64", side_look_of(is_people)]),
                    div { class: "flex items-center gap-2.5 px-3",
                        CompanyMark { seed: "Lantern Office", class: "size-7 rounded-md" }
                        div { class: "min-w-0",
                            h1 { class: "truncate text-sm font-semibold", "Lantern Office" }
                            p { class: "text-muted-foreground text-xs tabular-nums", "{present}" }
                        }
                    }
                    People { office }
                    div { class: "h-28 shrink-0 @3xl:hidden" }
                }
                main { class: cn(&["min-w-0 flex-1 flex-col pb-28 @3xl:pb-0", floor_look_of(is_people)]),
                    Floor { office }
                    div { class: "hidden @3xl:block",
                        CallBar { office }
                    }
                }
                div { class: "absolute inset-x-0 bottom-0 flex flex-col gap-2 @3xl:hidden",
                    Segments {
                        label: "View",
                        value: tab(),
                        segments: vec![Segment::new("floor", "Floor"), Segment::new("people", "People")],
                        on_value_change: choose,
                        class: "self-center",
                    }
                    CallBar { office }
                }
                if let Some(id) = selected {
                    aside { "aria-label": "Room", class: cn(&[PANEL, panel_look_of(has_picked)]),
                        RoomPanel { room: room_of(id), office }
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
