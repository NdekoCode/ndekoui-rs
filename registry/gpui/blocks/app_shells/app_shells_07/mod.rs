pub mod city_map;
pub mod data;
pub mod docks;
pub mod model;

use gpui::Role;
use ndekoui_gpui::icons::{MaximizeIcon, MinusIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{SidebarProvider, SidebarTrigger};

use self::city_map::CityMap;
use self::docks::DocksSidebar;
use self::model::City;

fn tools_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .items_center()
        .gap_0p5()
        .rounded_full()
        .p_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

struct MapTools {
    key: Key,
    city: Signal<City>,
}

component!(MapTools);

impl MapTools {
    #[track_caller]
    pub fn new(city: Signal<City>) -> Self {
        Self {
            key: Key::here(),
            city,
        }
    }
}

impl RenderOnce for MapTools {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { city, .. } = self;

        let city = city;
        let camera = city.read().camera;
        div()
            .look(tools_look())
            .role(Role::Group)
            .aria_label("Map view")
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .disabled(camera.is_widest())
                    .aria_label("Zoom out")
                    .on_click({
                        let city = city.clone();
                        move |_| city.write().zoom_out()
                    })
                    .child(MinusIcon::new()),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .disabled(camera.is_closest())
                    .aria_label("Zoom in")
                    .on_click({
                        let city = city.clone();
                        move |_| city.write().zoom_in()
                    })
                    .child(PlusIcon::new()),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Show the whole city")
                    .on_click(move |_| city.write().see_all())
                    .child(MaximizeIcon::new()),
            )
    }
}

pub struct AppShells07 {
    key: Key,
}

component!(AppShells07);
ndekoui_gpui::default_new!(AppShells07);

#[allow(dead_code)]
impl AppShells07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AppShells07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let city = use_signal(window, cx, City::new);
        let message = city.read().spoken.clone();
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .h(vh(100.0))
                    .w_full()
                    .overflow_hidden(),
            )
            .child(
                SidebarProvider::new()
                    .look(Look::new().h_full())
                    .child(CityMap::new(city))
                    .child(DocksSidebar::new(city))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .pointer_events_none()
                                    .relative()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .items_start()
                                    .justify_between()
                                    .gap_2()
                                    .p_2(),
                            )
                            .child(
                                div()
                                    .look(tools_look())
                                    .child(SidebarTrigger::new().label("Toggle the docks")),
                            )
                            .child(MapTools::new(city)),
                    ),
            )
            .child(LiveRegion::new().message(message))
    }
}
