pub mod call_bar;
pub mod data;
pub mod dom;
pub mod face;
pub mod floor;
pub mod model;
pub mod people;
pub mod room_panel;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_interval;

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

fn act_on_key(event: &ev::KeyboardEvent, office: RwSignal<Office>) {
    if event.ctrl_key() || event.meta_key() {
        return;
    }
    let key = event.key();
    match key.as_str() {
        "m" | "M" => office.update(Office::toggle_mic),
        "v" | "V" => office.update(Office::toggle_camera),
        "Escape" => close_room(office),
        _ => {}
    }
}

fn view_segments() -> Vec<Segment> {
    vec![
        Segment::new("floor", "Floor"),
        Segment::new("people", "People"),
    ]
}

#[component]
pub fn App15() -> impl IntoView {
    let office = RwSignal::new(Office::new());
    let tab = RwSignal::new("floor".to_string());
    Effect::new(move |_| {
        let timer = start_interval(move || office.update(Office::tick), TICK_MS);
        on_cleanup(move || timer.clear());
    });
    let is_people = Memo::new(move |_| tab.with(|tab| tab == "people"));
    let selected = Memo::new(move |_| office.with(|office| office.selected));
    let present = move || office.with(Office::present_text);
    let message = Memo::new(move |_| office.with(|office| office.spoken.clone()));
    let choose = move |id: String| {
        tab.set(id);
        office.update(Office::close);
    };
    let has_picked = Memo::new(move |_| office.with(|office| office.has_picked));
    let panel_class = move || cn(&[PANEL, panel_look_of(has_picked.get())]);
    let panel = move || {
        let id = selected.get();
        id.map(|id| {
            view! {
                <aside aria-label="Room" class=panel_class>
                    <RoomPanel room=room_of(id) office=office />
                </aside>
            }
        })
    };
    let side_class = move || {
        cn(&[
            "w-full shrink-0 flex-col gap-3 px-1 pt-3 @3xl:w-64",
            side_look_of(is_people.get()),
        ])
    };
    let floor_class = move || {
        cn(&[
            "min-w-0 flex-1 flex-col pb-28 @3xl:pb-0",
            floor_look_of(is_people.get()),
        ])
    };
    view! {
        <div
            tabindex="-1"
            on:keydown=move |event: ev::KeyboardEvent| act_on_key(&event, office)
            class="bg-sidebar text-foreground @container h-dvh min-h-[40rem] w-full overflow-hidden outline-none"
        >
            <div class="relative flex h-full">
                <aside aria-label="People" class=side_class>
                    <div class="flex items-center gap-2.5 px-3">
                        <CompanyMark seed="Lantern Office" class="size-7 rounded-md" />
                        <div class="min-w-0">
                            <h1 class="truncate text-sm font-semibold">"Lantern Office"</h1>
                            <p class="text-muted-foreground text-xs tabular-nums">{present}</p>
                        </div>
                    </div>
                    <People office=office />
                    <div class="h-28 shrink-0 @3xl:hidden"></div>
                </aside>
                <main class=floor_class>
                    <Floor office=office />
                    <div class="hidden @3xl:block">
                        <CallBar office=office />
                    </div>
                </main>
                <div class="absolute inset-x-0 bottom-0 flex flex-col gap-2 @3xl:hidden">
                    <Segments
                        label="View"
                        value=tab
                        segments=view_segments()
                        on_value_change=choose
                        class="self-center"
                    />
                    <CallBar office=office />
                </div>
                {panel}
            </div>
            <LiveRegion message=message />
        </div>
    }
}
