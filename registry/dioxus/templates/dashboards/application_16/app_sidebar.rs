use dioxus::prelude::*;
use ndekoui_dioxus::icons::IconProps;
use ndekoui_dioxus::motion::{TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::settle::{Settle, SettleItem};

use super::data::{BRAND, MARKETING_LEAD, NAV_GROUPS, SectionId};

const NAV_ROW: &str = "relative flex h-7 w-full min-w-0 cursor-pointer items-center gap-2 rounded-md px-2 text-start text-[13px] font-medium outline-none transition-colors duration-150 hover:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25 [&_svg]:pointer-events-none [&_svg]:relative [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4 [&_svg:not([class*='text-'])]:text-muted-foreground";

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("location");
    }
    None
}

/// The highlight of the active row. It travels from the old row to the new one.
#[component]
fn ActiveIndicator(group: TravelGroup) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = spring_of(should_reduce_motion());
    let indicator = use_travel(group, transition);
    rsx! {
        span {
            "aria-hidden": "true",
            class: "bg-foreground/[0.07] absolute inset-0 rounded-md",
            "data-ndekoui-travel": indicator.mark(),
            onmounted: move |event| indicator.on_mounted(event),
        }
    }
}

/// The sections of the dashboard under the brand, and the person who reads them at the foot.
#[component]
pub fn AppSidebar(
    active_id: SectionId,
    is_shown: bool,
    on_navigate: EventHandler<SectionId>,
) -> Element {
    let indicator = use_travel_group();
    rsx! {
        Settle { is_shown, class: "flex min-h-0 w-full flex-col gap-4",
            SettleItem { class: "flex h-9 items-center gap-2 px-1.5",
                CompanyMark { seed: BRAND.name, class: "size-6 rounded-md" }
                span { class: "text-[13px] font-semibold", "{BRAND.name}" }
            }
            for group in NAV_GROUPS.iter() {
                SettleItem { key: "{group.label}", class: "flex flex-col gap-0.5",
                    p { class: "text-muted-foreground flex h-6 items-center px-2 text-xs font-medium",
                        "{group.label}"
                    }
                    nav { "aria-label": group.label,
                        ul { class: "flex flex-col gap-px",
                            for item in group.items.iter() {
                                li { key: "{item.label}",
                                    button {
                                        r#type: "button",
                                        "aria-current": current_of(item.id == active_id),
                                        onclick: move |_| on_navigate.call(item.id),
                                        class: NAV_ROW,
                                        if item.id == active_id {
                                            ActiveIndicator { group: indicator }
                                        }
                                        {(item.icon)(IconProps::default())}
                                        span { class: "relative min-w-0 flex-1 truncate",
                                            "{item.label}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            SettleItem { class: "mt-auto flex items-center gap-2 px-1.5 py-1",
                Avatar { class: "size-7", seed: MARKETING_LEAD.name }
                div { class: "flex min-w-0 flex-col leading-tight",
                    span { class: "truncate text-[13px] font-medium", "{MARKETING_LEAD.name}" }
                    span { class: "text-muted-foreground truncate text-xs", "{MARKETING_LEAD.role}" }
                }
            }
        }
    }
}
