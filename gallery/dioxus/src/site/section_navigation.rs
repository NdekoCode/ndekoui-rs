use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::navigation_menu::{
    Align, NavigationMenuItem, NavigationMenuLink, NavigationMenuPopup, NavigationMenuPortal,
    NavigationMenuPositioner, NavigationMenuRoot, NavigationMenuViewport, Sides,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use super::library_card::{LIBRARY_CARD, LibraryCardBody};
use super::navigation::{
    GUIDE_SECTIONS, LIBRARY_KEY, LIBRARY_SECTIONS, is_current_section, is_in_library, lit_key_of,
};
use crate::components::ui::navigation_menu::{
    NavigationMenuContent, NavigationMenuList, NavigationMenuTrigger, OpenChangeReason,
};

const PANEL_TIMING: &str = "--duration: 0.25s; --easing: var(--ease-out-strong);";

const PANEL_GAP: f64 = 10.0;

const PANEL_MARGIN: f64 = 16.0;

const POSITIONER: &str = "z-50 h-(--positioner-height) w-(--positioner-width) max-w-(--available-width) before:absolute before:inset-x-0 before:-top-2.5 before:h-2.5 before:content-['']";

const POPUP: &str = "surface-raised relative h-(--popup-height) w-(--popup-width) origin-(--transform-origin) overflow-hidden rounded-xl transition-[opacity,scale] duration-(--duration) ease-(--easing) outline-none data-ending-style:scale-95 data-ending-style:opacity-0 data-ending-style:duration-100 data-starting-style:scale-95 data-starting-style:opacity-0";

const BAR_LINK: &str = "text-muted-foreground data-active:text-foreground hover:text-foreground focus-visible:ring-ring/25 relative flex h-8 items-center rounded-full px-3 text-[13px] font-medium transition-colors outline-none focus-visible:ring-[3px]";

const BAR_TRIGGER: &str =
    "relative rounded-full hover:bg-transparent data-popup-open:bg-transparent";

const PILL_TRAVEL: Transition = Transition::spring(0.3, 0.0);

fn travel_transition_of(prefers_reduced_motion: bool) -> Transition {
    if prefers_reduced_motion {
        return Transition::Instant;
    }
    PILL_TRAVEL
}

fn trigger_class_of(is_current: bool) -> String {
    let mut ink = "";
    if is_current {
        ink = "text-foreground";
    }
    cn(&[BAR_TRIGGER, ink])
}

#[component]
fn HoverPill(travel: TravelGroup, transition: Transition) -> Element {
    let pill = use_travel(travel, transition);
    rsx! {
        span {
            "data-ndekoui-travel": pill.mark(),
            onmounted: move |event| pill.on_mounted(event),
            "aria-hidden": "true",
            class: "bg-foreground/[0.06] absolute inset-0 rounded-full",
        }
    }
}

#[component]
fn LibraryPanel(path: String) -> Element {
    rsx! {
        ul { class: "grid grid-cols-2 gap-1.5",
            for section in LIBRARY_SECTIONS {
                li { key: "{section.href}",
                    NavigationMenuLink {
                        active: is_current_section(&path, section.href),
                        close_on_click: true,
                        class: LIBRARY_CARD,
                        href: section.href,
                        LibraryCardBody {
                            section,
                            is_current: is_current_section(&path, section.href),
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn LibraryPopup() -> Element {
    rsx! {
        NavigationMenuPortal {
            NavigationMenuPositioner {
                align: Align::Start,
                side_offset: PANEL_GAP,
                collision_padding: Sides::all(PANEL_MARGIN),
                style: PANEL_TIMING,
                class: POSITIONER,
                NavigationMenuPopup { class: POPUP,
                    NavigationMenuViewport { class: "relative h-full w-full overflow-hidden" }
                }
            }
        }
    }
}

#[component]
pub fn SectionNavigation(path: String) -> Element {
    let mut is_library_open = use_signal(|| false);
    let mut hovered = use_signal(|| None::<&'static str>);
    let mut visit = use_signal(|| 0_u32);
    let travel = use_travel_group();
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let transition = travel_transition_of(prefers_reduced_motion());
    let follow_panel = use_callback(move |(open_key, _): (Option<String>, OpenChangeReason)| {
        is_library_open.set(open_key.is_some());
    });
    let mut clear_hover = move || {
        hovered.set(None);
        visit += 1;
    };
    let lit_key = lit_key_of(hovered(), is_library_open());
    let visit_part = visit().to_string();
    let trigger_class = trigger_class_of(is_in_library(&path));
    rsx! {
        NavigationMenuRoot {
            on_value_change: follow_panel,
            class: "-ms-3 hidden md:block",
            "aria-label": "Sections",
            div { onpointerleave: move |_| clear_hover(),
                NavigationMenuList { class: "gap-0",
                    NavigationMenuItem { value: LIBRARY_KEY,
                        div {
                            onpointerenter: move |_| hovered.set(Some(LIBRARY_KEY)),
                            onfocusin: move |_| hovered.set(Some(LIBRARY_KEY)),
                            onfocusout: move |_| clear_hover(),
                            NavigationMenuTrigger { class: trigger_class,
                                if lit_key == Some(LIBRARY_KEY) {
                                    HoverPill { travel: travel.part(&visit_part), transition }
                                }
                                span { class: "relative", "Library" }
                            }
                        }
                        NavigationMenuContent { class: "p-1.5 sm:w-[27rem]",
                            LibraryPanel { path: path.clone() }
                        }
                    }
                    for link in GUIDE_SECTIONS {
                        NavigationMenuItem { key: "{link.href}",
                            div {
                                onpointerenter: move |_| hovered.set(Some(link.href)),
                                onfocusin: move |_| hovered.set(Some(link.href)),
                                onfocusout: move |_| clear_hover(),
                                NavigationMenuLink {
                                    active: is_current_section(&path, link.href),
                                    class: BAR_LINK,
                                    href: link.href,
                                    if lit_key == Some(link.href) {
                                        HoverPill { travel: travel.part(&visit_part), transition }
                                    }
                                    span { class: "relative", {link.label} }
                                }
                            }
                        }
                    }
                }
            }
            LibraryPopup {}
        }
    }
}
