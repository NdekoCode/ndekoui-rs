use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BoxIcon, IconProps};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::tooltip::{Side, Tooltip, TooltipContent, TooltipTrigger};

use super::glyphs::icon_of_area;
use super::model::{AREAS, Area, Desk};

const RAIL: &str = "hairline-r border-border bg-sidebar hidden w-14 shrink-0 flex-col items-center gap-1 py-3 @3xl/sidebar:flex";

const MARK: &str = "bg-primary text-primary-foreground mb-3 flex size-8 items-center justify-center rounded-lg [&_svg]:size-4";

const AREA: &str = "focus-visible:ring-ring/25 flex cursor-pointer items-center justify-center rounded-md outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-[1.125rem]";

const TABS: &str = "bg-foreground/[0.04] grid grid-cols-3 gap-1 rounded-lg p-1 @3xl/sidebar:hidden";

fn look_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground/[0.08] text-foreground";
    }
    "text-muted-foreground hover:bg-foreground/5 hover:text-foreground"
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("true");
    }
    None
}

#[component]
fn RailItem(area: Area, desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let is_active = desk.read().area == area;
    rsx! {
        Tooltip {
            TooltipTrigger {
                plain: true,
                class: cn(&[AREA, "size-10", look_of(is_active)]),
                aria_label: area.label(),
                "aria-current": current_of(is_active),
                onclick: move |_| desk.write().open_area(area),
                {icon_of_area(area)(IconProps::default())}
            }
            TooltipContent { side: Side::Right, "{area.label()}" }
        }
    }
}

#[component]
pub fn AreaRail(desk: Signal<Desk>) -> Element {
    rsx! {
        nav { "aria-label": "Areas", class: RAIL,
            span { "aria-hidden": "true", class: MARK, BoxIcon {} }
            for area in AREAS {
                RailItem { key: "{area.label()}", area, desk }
            }
            Avatar { seed: "Sana Whitlock", class: "mt-auto size-8" }
        }
    }
}

#[component]
pub fn AreaTabs(desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let current = desk.read().area;
    rsx! {
        nav { "aria-label": "Areas", class: TABS,
            for area in AREAS {
                button {
                    key: "{area.label()}",
                    r#type: "button",
                    "aria-current": current_of(area == current),
                    onclick: move |_| desk.write().open_area(area),
                    class: cn(&[AREA, "h-11 flex-col gap-0.5 text-[11px] font-medium", look_of(area == current)]),
                    {icon_of_area(area)(IconProps::default())}
                    "{area.label()}"
                }
            }
        }
    }
}
