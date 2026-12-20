use dioxus::prelude::*;
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::spring_of;
use crate::components::lib::recipes::FOCUS_RING;

use super::heading_id_of;
use super::pages::Section;

const LINK: &str = "text-muted-foreground hover:text-foreground block rounded-sm py-1.5 ps-3 text-[13px] transition-colors duration-150";

const MARKER: &str = "bg-primary absolute inset-y-1.5 -start-px w-0.5 rounded-full";

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("location");
    }
    None
}

fn active_look_of(is_active: bool) -> &'static str {
    if is_active {
        return "text-foreground";
    }
    ""
}

fn href_of(base_id: &str, heading_id: &str) -> String {
    let id = heading_id_of(base_id, heading_id);
    format!("#{id}")
}

/// The line on the rail, travelling to the heading being read, as a `layoutId` does.
#[component]
fn Marker(travel: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            class: MARKER,
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
        }
    }
}

#[component]
fn HeadingLink(
    heading_id: &'static str,
    title: &'static str,
    href: String,
    is_active: bool,
    on_jump: EventHandler<&'static str>,
) -> Element {
    let active_look = active_look_of(is_active);
    let classes = cn(&[LINK, active_look, FOCUS_RING]);
    let jump = move |event: MouseEvent| {
        event.prevent_default();
        on_jump.call(heading_id);
    };
    rsx! {
        a {
            href,
            aria_current: current_of(is_active),
            onclick: jump,
            class: classes,
            "{title}"
        }
    }
}

/// The headings of the page beside it, a marker on the one being read; a link scrolls to its
/// heading.
#[component]
pub fn OnThisPage(
    sections: &'static [Section],
    active_id: &'static str,
    base_id: String,
    on_jump: EventHandler<&'static str>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let marker = use_travel_group();
    let transition = spring_of(should_reduce_motion());
    rsx! {
        nav { aria_label: "On this page", class: "flex flex-col gap-3",
            p { class: "text-muted-foreground text-xs font-medium", "On this page" }
            ol { class: "hairline-l border-border flex flex-col",
                for section in sections.iter() {
                    li { key: "{section.id}", class: "relative",
                        if section.id == active_id {
                            Marker { travel: marker, transition }
                        }
                        HeadingLink {
                            heading_id: section.id,
                            title: section.title,
                            href: href_of(&base_id, section.id),
                            is_active: section.id == active_id,
                            on_jump,
                        }
                    }
                }
            }
        }
    }
}
