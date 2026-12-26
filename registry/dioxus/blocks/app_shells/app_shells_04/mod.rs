pub mod area_rail;
pub mod data;
pub mod glyphs;
pub mod model;
pub mod records;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::IconProps;

use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{
    Sidebar, SidebarContent, SidebarGroup, SidebarHeader, SidebarInset, SidebarMenu,
    SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem, SidebarProvider,
};

use self::area_rail::{AreaRail, AreaTabs};
use self::data::TEAM;
use self::glyphs::icon_of_view;
use self::model::{Desk, View};
use self::records::RecordsPage;

#[component]
fn ViewItem(view: View, desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let is_active = desk.read().view() == view;
    let count = desk.read().count(view);
    rsx! {
        SidebarMenuItem {
            SidebarMenuButton {
                is_active,
                onclick: move |_| desk.write().open_view(view),
                {icon_of_view(view)(IconProps::default())}
                span { class: "min-w-0 flex-1 truncate", "{view.label()}" }
            }
            if count > 0 {
                SidebarMenuBadge { "{count}" }
            }
        }
    }
}

#[component]
pub fn AppShells04() -> Element {
    let desk = use_signal(Desk::new);
    let area = desk.read().area;
    let message = desk.read().spoken.clone();
    rsx! {
        div { class: "bg-background text-foreground h-dvh w-full overflow-hidden",
            SidebarProvider { class: "h-full",
                AreaRail { desk }
                Sidebar { label: "Views", width: "14rem",
                    SidebarHeader {
                        AreaTabs { desk }
                        div { class: "flex flex-col px-2 pt-1.5",
                            p { class: "text-sm font-semibold", "{area.label()}" }
                            p { class: "text-muted-foreground truncate text-xs", "{area.hint()}" }
                        }
                    }
                    SidebarContent {
                        SidebarGroup {
                            SidebarMenu {
                                for view in area.views().iter().copied() {
                                    ViewItem { key: "{view.label()}", view, desk }
                                }
                            }
                        }
                    }
                    p { class: "text-muted-foreground px-4 py-3 text-xs", "{TEAM}" }
                }
                SidebarInset {
                    RecordsPage { desk }
                }
            }
            LiveRegion { message }
        }
    }
}
