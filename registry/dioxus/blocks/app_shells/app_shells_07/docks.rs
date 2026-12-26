use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MapPinIcon, SearchIcon, TimerIcon, XIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::sidebar::{
    Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarHeader, SidebarMenu,
    SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem, SidebarVariant,
};

use super::model::{City, Dock, NEEDS, Need, supply_text_of};

fn need_segments() -> Vec<Segment> {
    let needs = NEEDS.iter();
    let segments = needs.map(|need| Segment::new(need.label(), need.label()));
    segments.collect()
}

#[component]
fn DockCard(dock: Dock, city: Signal<City>) -> Element {
    let mut city = city;
    let is_held = city.read().held == Some(dock.id);
    let can_hold = dock.bikes > 0;
    rsx! {
        div { class: "bg-foreground/[0.04] flex flex-col gap-3 rounded-lg p-3",
            div { class: "min-w-0",
                p { class: "truncate text-sm font-medium", "{dock.name}" }
                p { class: "text-muted-foreground truncate text-xs", "{dock.street}" }
                p { class: "mt-1 text-[13px] tabular-nums", "{supply_text_of(&dock)}" }
            }
            if is_held {
                Button {
                    variant: ButtonVariant::Outline,
                    onclick: move |_| city.write().let_go(),
                    "Let the bike go"
                }
            } else {
                Button {
                    disabled: !can_hold,
                    onclick: move |_| city.write().hold(dock.id),
                    "Hold a bike"
                }
            }
        }
    }
}

#[component]
fn HeldNote(dock: Dock, city: Signal<City>) -> Element {
    let mut city = city;
    rsx! {
        div { class: "bg-primary/10 text-primary-ink flex items-center gap-2 rounded-lg py-1.5 pr-1.5 pl-3 text-xs font-medium transition-[opacity,translate] duration-200 starting:translate-y-1 starting:opacity-0 motion-reduce:transition-none",
            TimerIcon { class: "size-4 shrink-0" }
            span { class: "min-w-0 flex-1", "Held at {dock.name} for 10 minutes" }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Let the bike go",
                onclick: move |_| city.write().let_go(),
                XIcon {}
            }
        }
    }
}

#[component]
pub fn DocksSidebar(city: Signal<City>) -> Element {
    let mut city = city;
    let docks = city.read().shown();
    let selected = city.read().selected_dock();
    let held = city.read().held_dock();
    let need = city.read().need;
    let query = city.read().query.clone();
    rsx! {
        Sidebar { variant: SidebarVariant::Floating, label: "Docks", width: "18rem",
            SidebarHeader { class: "p-3",
                p { class: "text-sm font-semibold", "City bikes" }
                div { class: "relative",
                    SearchIcon { class: "text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" }
                    Input {
                        r#type: "search",
                        aria_label: "Search a dock",
                        placeholder: "Search a dock",
                        value: query,
                        on_value_change: move |text: String| city.write().query = text,
                        class: "pl-8",
                    }
                }
                Segments {
                    label: "What you need",
                    value: need.label(),
                    segments: need_segments(),
                    on_value_change: move |label: String| city.write().need = Need::named(&label),
                }
                if let Some(dock) = selected {
                    DockCard { dock, city }
                }
            }
            SidebarContent {
                SidebarGroup {
                    if docks.is_empty() {
                        EmptyState {
                            title: "No dock matches",
                            description: "Try another name, or show all docks.",
                        }
                    }
                    SidebarMenu {
                        for dock in docks {
                            SidebarMenuItem { key: "{dock.id}",
                                SidebarMenuButton {
                                    is_active: city.read().selected == Some(dock.id),
                                    onclick: move |_| city.write().select(dock.id),
                                    MapPinIcon {}
                                    span { class: "min-w-0 flex-1 truncate", "{dock.name}" }
                                }
                                SidebarMenuBadge { "{dock.bikes}" }
                            }
                        }
                    }
                }
            }
            if let Some(dock) = held {
                SidebarFooter {
                    HeldNote { dock, city }
                }
            }
        }
    }
}
