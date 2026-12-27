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

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_interval;
use ndekoui_leptos::icons::{PauseIcon, PlayIcon};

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
fn TopBar(fleet: RwSignal<Fleet>) -> impl IntoView {
    let moving = Memo::new(move |_| fleet.with(Fleet::moving_count));
    let total = Memo::new(move |_| fleet.with(|fleet| fleet.vehicles.len()));
    let is_running = Memo::new(move |_| fleet.with(|fleet| fleet.is_running));
    let run_label = move || run_label_of(is_running.get());
    let glyph = move || {
        if is_running.get() {
            return view! { <PauseIcon /> }.into_any();
        }
        view! { <PlayIcon /> }.into_any()
    };
    view! {
        <header class="flex h-12 shrink-0 items-center gap-3 px-4">
            <CompanyMark seed=SITE_NAME class="size-6 rounded-md" />
            <h1 class="text-sm font-semibold">{SITE_NAME}</h1>
            <p class="text-muted-foreground truncate text-xs tabular-nums">
                {move || moving.get()} " of " {move || total.get()} " moving"
            </p>
            <Badge variant=BadgeVariant::Secondary class="ms-auto hidden @xl:inline-flex">
                "Simulated site"
            </Badge>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=run_label
                on_click=move |_| fleet.update(Fleet::toggle_running)
                class="ms-auto @xl:ms-0"
            >
                {glyph}
            </Button>
        </header>
    }
}

#[component]
fn PanelBody(fleet: RwSignal<Fleet>) -> impl IntoView {
    let panel = Memo::new(move |_| fleet.with(|fleet| fleet.panel));
    move || match panel.get() {
        Panel::Fleet => view! { <FleetList fleet=fleet /> }.into_any(),
        Panel::Missions => view! { <Missions fleet=fleet /> }.into_any(),
        Panel::Alerts => view! { <Alerts fleet=fleet /> }.into_any(),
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
pub fn App13() -> impl IntoView {
    let fleet = RwSignal::new(Fleet::new());
    let is_running = Memo::new(move |_| fleet.with(|fleet| fleet.is_running));
    let panel = Signal::derive(move || fleet.with(Fleet::panel_id).to_string());
    let waiting = Memo::new(move |_| fleet.with(Fleet::waiting_count));
    let unread = Memo::new(move |_| fleet.with(Fleet::unread_count));
    let segments = Signal::derive(move || panel_segments(waiting.get(), unread.get()));
    let selected = Memo::new(move |_| fleet.with(Fleet::selected_view));
    let is_detail_open = Memo::new(move |_| selected.with(Option::is_some));
    let message = Memo::new(move |_| fleet.with(|fleet| fleet.spoken.clone()));

    Effect::new(move |_| {
        if !is_running.get() {
            return;
        }
        let timer = start_interval(move || fleet.update(Fleet::tick), TICK_MS);
        on_cleanup(move || timer.clear());
    });

    let last = StoredValue::new(fleet.with_untracked(place_of));
    let keep = move || {
        let now = fleet.with_untracked(place_of);
        let before = last.get_value();
        last.set_value(now);
        keep_focus(landings_of(before, now));
    };
    let handle_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_escape = key == "Escape";
        let is_walk = matches!(key.as_str(), "ArrowDown" | "ArrowUp");
        if is_escape {
            fleet.update(Fleet::escape);
        }
        if is_escape || is_walk {
            keep();
        }
    };
    let change_panel = Callback::new(move |id: String| {
        fleet.update(|fleet| fleet.show_panel(&id));
    });
    let detail = move || {
        let shown = selected.get();
        shown.map(|vehicle| {
            view! {
                <aside aria-label="Vehicle" class=DETAIL_SIDE>
                    <Detail vehicle=vehicle fleet=fleet />
                </aside>
            }
        })
    };

    view! {
        <div
            tabindex="-1"
            on:click=move |_| keep()
            on:keydown=handle_keys
            class="outline-none bg-sidebar text-foreground @container h-dvh min-h-[40rem] w-full overflow-hidden"
        >
            <div class="flex h-full flex-col">
                <TopBar fleet=fleet />
                <main tabindex="-1" class="outline-none relative flex min-h-0 flex-1 flex-col">
                    <div class=move || cn(&[MAP_SIDE, map_look_of(is_detail_open.get())])>
                        <SiteMap fleet=fleet />
                    </div>
                    <section
                        aria-label="Operations"
                        class=move || cn(&[LIST_SIDE, list_look_of(is_detail_open.get())])
                    >
                        <Segments
                            label="Panel"
                            value=panel
                            segments=segments
                            on_value_change=change_panel
                            class="w-full shrink-0"
                            item_class="flex-1"
                        />
                        <div class="-m-1 min-h-0 flex-1 overflow-y-auto p-1">
                            <PanelBody fleet=fleet />
                        </div>
                    </section>
                    {detail}
                </main>
                <LiveRegion message=message />
            </div>
        </div>
    }
}
