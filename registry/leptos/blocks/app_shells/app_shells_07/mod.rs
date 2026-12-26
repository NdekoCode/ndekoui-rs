pub mod city_map;
pub mod data;
pub mod docks;
pub mod model;

use leptos::prelude::*;
use ndekoui_leptos::icons::{MaximizeIcon, MinusIcon, PlusIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{SidebarProvider, SidebarTrigger};

use self::city_map::CityMap;
use self::docks::DocksSidebar;
use self::model::City;

const TOOLS: &str = "bg-card hairline-ring ring-border pointer-events-auto flex items-center gap-0.5 rounded-full p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

#[component]
fn MapTools(city: RwSignal<City>) -> impl IntoView {
    let is_widest = Signal::derive(move || city.with(|city| city.camera.is_widest()));
    let is_closest = Signal::derive(move || city.with(|city| city.camera.is_closest()));
    view! {
        <div class=TOOLS role="group" aria-label="Map view">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                disabled=is_widest
                attr:aria-label="Zoom out"
                on_click=move |_| city.update(City::zoom_out)
            >
                <MinusIcon />
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                disabled=is_closest
                attr:aria-label="Zoom in"
                on_click=move |_| city.update(City::zoom_in)
            >
                <PlusIcon />
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Show the whole city"
                on_click=move |_| city.update(City::see_all)
            >
                <MaximizeIcon />
            </Button>
        </div>
    }
}

#[component]
pub fn AppShells07() -> impl IntoView {
    let city = RwSignal::new(City::new());
    let message = Signal::derive(move || city.with(|city| city.spoken.clone()));
    view! {
        <div class="bg-background text-foreground h-dvh w-full overflow-hidden">
            <SidebarProvider class="h-full">
                <CityMap city=city />
                <DocksSidebar city=city />
                <div class="pointer-events-none relative flex min-w-0 flex-1 items-start justify-between gap-2 p-2">
                    <div class=TOOLS>
                        <SidebarTrigger label="Toggle the docks" />
                    </div>
                    <MapTools city=city />
                </div>
            </SidebarProvider>
            <LiveRegion message=message />
        </div>
    }
}
