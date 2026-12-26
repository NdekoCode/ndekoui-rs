pub mod city_map;
pub mod data;
pub mod docks;
pub mod model;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MaximizeIcon, MinusIcon, PlusIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{SidebarProvider, SidebarTrigger};

use self::city_map::CityMap;
use self::docks::DocksSidebar;
use self::model::City;

const TOOLS: &str = "bg-card hairline-ring ring-border pointer-events-auto flex items-center gap-0.5 rounded-full p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

#[component]
fn MapTools(city: Signal<City>) -> Element {
    let mut city = city;
    let camera = city.read().camera;
    rsx! {
        div { class: TOOLS, role: "group", aria_label: "Map view",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                disabled: camera.is_widest(),
                aria_label: "Zoom out",
                onclick: move |_| city.write().zoom_out(),
                MinusIcon {}
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                disabled: camera.is_closest(),
                aria_label: "Zoom in",
                onclick: move |_| city.write().zoom_in(),
                PlusIcon {}
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Show the whole city",
                onclick: move |_| city.write().see_all(),
                MaximizeIcon {}
            }
        }
    }
}

#[component]
pub fn AppShells07() -> Element {
    let city = use_signal(City::new);
    let message = city.read().spoken.clone();
    rsx! {
        div { class: "bg-background text-foreground h-dvh w-full overflow-hidden",
            SidebarProvider { class: "h-full",
                CityMap { city }
                DocksSidebar { city }
                div { class: "pointer-events-none relative flex min-w-0 flex-1 items-start justify-between gap-2 p-2",
                    div { class: TOOLS,
                        SidebarTrigger { label: "Toggle the docks" }
                    }
                    MapTools { city }
                }
            }
            LiveRegion { message }
        }
    }
}
