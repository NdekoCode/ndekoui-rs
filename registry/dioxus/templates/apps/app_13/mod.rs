pub mod alerts;
pub mod choice_menu;
pub mod data;
pub mod detail;
pub mod dom;
pub mod fleet_list;
pub mod missions;
pub mod model;
pub mod parts;
pub mod route;
pub mod site_map;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::alerts::Alerts;
use self::data::SITE_NAME;
use self::detail::Detail;
use self::dom::keep_focus;
use self::fleet_list::FleetList;
use self::missions::Missions;
use self::model::{Fleet, Panel};
use self::site_map::SiteMap;

const TICK_MS: u64 = 500;

const LIST_SIDE: &str = "bg-card min-h-0 flex-1 flex-col gap-3 rounded-t-xl p-3 @5xl:hairline-ring @5xl:ring-border @5xl:absolute @5xl:inset-y-3 @5xl:start-3 @5xl:w-80 @5xl:rounded-xl @5xl:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const DETAIL_SIDE: &str = "bg-card min-h-0 flex-1 overflow-y-auto rounded-t-xl @5xl:hairline-ring @5xl:ring-border @5xl:absolute @5xl:end-3 @5xl:top-3 @5xl:max-h-[calc(100%-1.5rem)] @5xl:w-72 @5xl:rounded-xl @5xl:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const MAP_SIDE: &str =
    "h-[38%] shrink-0 p-2 @5xl:absolute @5xl:inset-y-3 @5xl:start-[21.5rem] @5xl:h-auto";

fn list_look_of(is_detail_open: bool) -> &'static str {
    if is_detail_open {
        return "hidden @5xl:flex";
    }
    "flex"
}

fn map_look_of(is_detail_open: bool) -> &'static str {
    if is_detail_open {
        return "@5xl:end-[19.5rem]";
    }
    "@5xl:end-3"
}

fn counted(label: &str, count: usize) -> String {
    if count == 0 {
        return label.to_string();
    }
    format!("{label} {count}")
}

fn panel_segments(waiting: usize, unread: usize) -> Vec<Segment> {
    vec![
        Segment::new("fleet", "Fleet"),
        Segment::new("missions", counted("Missions", waiting)),
        Segment::new("alerts", counted("Alerts", unread)),
    ]
}

fn run_label_of(is_running: bool) -> &'static str {
    if is_running {
        return "Pause the simulation";
    }
    "Resume the simulation"
}

#[component]
fn TopBar(fleet: Signal<Fleet>) -> Element {
    let mut fleet = fleet;
    let moving = fleet.read().moving_count();
    let total = fleet.read().vehicles.len();
    let is_running = fleet.read().is_running;
    rsx! {
        header { class: "flex h-12 shrink-0 items-center gap-3 px-4",
            CompanyMark { seed: SITE_NAME, class: "size-6 rounded-md" }
            h1 { class: "text-sm font-semibold", "{SITE_NAME}" }
            p { class: "text-muted-foreground truncate text-xs tabular-nums", "{moving} of {total} moving" }
            Badge { variant: BadgeVariant::Secondary, class: "ms-auto hidden @xl:inline-flex", "Simulated site" }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: run_label_of(is_running),
                onclick: move |_| fleet.write().toggle_running(),
                class: "ms-auto @xl:ms-0",
                if is_running {
                    PauseIcon {}
                } else {
                    PlayIcon {}
                }
            }
        }
    }
}

#[component]
fn PanelBody(fleet: Signal<Fleet>) -> Element {
    let panel = fleet.read().panel;
    match panel {
        Panel::Fleet => rsx! {
            FleetList { fleet }
        },
        Panel::Missions => rsx! {
            Missions { fleet }
        },
        Panel::Alerts => rsx! {
            Alerts { fleet }
        },
    }
}

#[derive(Clone, Copy)]
struct Place {
    vehicle: Option<u32>,
    is_planning: bool,
}

fn place_of(fleet: &Fleet) -> Place {
    Place {
        vehicle: fleet.selected,
        is_planning: fleet.plan.is_some(),
    }
}

fn landings_of(before: Place, now: Place) -> Vec<String> {
    let mut landings = Vec::new();
    if now.is_planning {
        landings.push("[aria-label='Cargo']".to_string());
    }
    if before.is_planning {
        landings.push("[data-plan-open]".to_string());
    }
    if now.vehicle.is_some() {
        landings.push("[aria-label='Close the vehicle']".to_string());
    }
    if let Some(id) = before.vehicle {
        landings.push(format!("[data-vehicle='{id}']"));
    }
    landings
}

#[component]
pub fn App13() -> Element {
    let mut fleet = use_signal(Fleet::new);
    let is_running = use_memo(move || fleet.read().is_running);
    let panel = fleet.read().panel_id();
    let waiting = fleet.read().waiting_count();
    let unread = fleet.read().unread_count();
    let selected = fleet.read().selected_view();
    let is_detail_open = selected.is_some();
    let message = fleet.read().spoken.clone();

    use_cleanup_effect(move || {
        if !is_running() {
            return;
        }
        let timer = start_interval(move || fleet.write().tick(), TICK_MS);
        on_cleanup(move || timer.clear());
    });

    let mut last = use_signal(|| place_of(&fleet.peek()));
    let mut keep = move || {
        let now = place_of(&fleet.peek());
        let before = last.replace(now);
        keep_focus(landings_of(before, now));
    };
    let handle_keys = move |event: KeyboardEvent| {
        let key = event.key();
        let is_escape = key == Key::Escape;
        let is_walk = matches!(key, Key::ArrowDown | Key::ArrowUp);
        if is_escape {
            fleet.write().escape();
        }
        if is_escape || is_walk {
            keep();
        }
    };

    rsx! {
        div {
            tabindex: "-1",
            onclick: move |_| keep(),
            onkeydown: handle_keys,
            class: "outline-none bg-sidebar text-foreground @container h-dvh min-h-[40rem] w-full overflow-hidden",
            div { class: "flex h-full flex-col",
                TopBar { fleet }
                main { tabindex: "-1", class: "outline-none relative flex min-h-0 flex-1 flex-col",
                    div { class: cn(&[MAP_SIDE, map_look_of(is_detail_open)]),
                        SiteMap { fleet }
                    }
                    section {
                        "aria-label": "Operations",
                        class: cn(&[LIST_SIDE, list_look_of(is_detail_open)]),
                        Segments {
                            label: "Panel",
                            value: panel,
                            segments: panel_segments(waiting, unread),
                            on_value_change: move |id: String| fleet.write().show_panel(&id),
                            class: "w-full shrink-0",
                            item_class: "flex-1",
                        }
                        div { class: "-m-1 min-h-0 flex-1 overflow-y-auto p-1",
                            PanelBody { fleet }
                        }
                    }
                    if let Some(vehicle) = selected {
                        aside { "aria-label": "Vehicle", class: DETAIL_SIDE,
                            Detail { vehicle, fleet }
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
