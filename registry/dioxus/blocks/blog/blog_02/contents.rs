use dioxus::prelude::*;
use ndekoui_dioxus::icons::ChevronDownIcon;
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::spring_of;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};

use super::data::SECTIONS;
use super::heading_id_of;

const LINK: &str = "text-muted-foreground hover:text-foreground block rounded-sm py-1.5 text-[13px] text-pretty transition-[color,scale] duration-150";

const MARKER: &str = "bg-primary absolute inset-y-1.5 -start-px w-0.5 rounded-full";

const TRIGGER: &str = "flex h-11 w-full items-center gap-2 rounded-md text-start";

const TITLE: &str = "min-w-0 truncate text-[13px] font-medium";

const CHEVRON: &str =
    "text-muted-foreground ms-auto size-4 shrink-0 transition-transform duration-200";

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

fn turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    ""
}

fn section_title_of(section_id: &str) -> &'static str {
    let section = SECTIONS.iter().find(|candidate| candidate.id == section_id);
    let Some(section) = section else {
        return SECTIONS[0].title;
    };
    section.title
}

/// `@starting-style` also plays when the page loads, so the title fades in only once it replaced
/// another.
fn title_entrance_of(has_changed: bool) -> &'static str {
    if has_changed {
        return "transition-opacity duration-150 starting:opacity-0";
    }
    ""
}

/// Whether the demonstration presses the contents link of `section_id`.
fn is_link_pressed(pressed: Option<&'static str>, section_id: &str) -> bool {
    let control = pressed.and_then(|control| control.strip_prefix("toc-"));
    control == Some(section_id)
}

fn href_of(base_id: &str, section_id: &str) -> String {
    let heading_id = heading_id_of(base_id, section_id);
    format!("#{heading_id}")
}

#[component]
fn ContentsLink(
    section_id: &'static str,
    title: &'static str,
    href: String,
    is_active: bool,
    is_pressed: bool,
    on_jump: EventHandler<&'static str>,
    #[props(default)] class: &'static str,
) -> Element {
    let active_look = active_look_of(is_active);
    let pressed_look = pressed_quiet_of(is_pressed);
    let classes = cn(&[LINK, active_look, pressed_look, FOCUS_RING, class]);
    let jump = move |event: MouseEvent| {
        event.prevent_default();
        on_jump.call(section_id);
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

/// The line on the rail of the contents, travelling to the section being read, as a `layoutId`
/// does.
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

/// The contents beside the post on wide screens, a marker on the section being read.
#[component]
pub fn TableOfContents(
    active_id: &'static str,
    base_id: String,
    on_jump: EventHandler<&'static str>,
    pressed: Option<&'static str>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let marker = use_travel_group();
    let transition = spring_of(should_reduce_motion());
    rsx! {
        nav { aria_label: "On this page", class: "flex flex-col gap-3",
            p { class: "text-muted-foreground text-xs font-medium", "On this page" }
            ol { class: "hairline-l border-border flex flex-col",
                for section in SECTIONS.iter() {
                    li { key: "{section.id}", class: "relative",
                        if section.id == active_id {
                            Marker { travel: marker, transition }
                        }
                        ContentsLink {
                            section_id: section.id,
                            title: section.title,
                            href: href_of(&base_id, section.id),
                            is_active: section.id == active_id,
                            is_pressed: is_link_pressed(pressed, section.id),
                            on_jump,
                            class: "ps-3",
                        }
                    }
                }
            }
        }
    }
}

/// The contents above the post on narrow screens: the section being read, opening to the list.
#[component]
pub fn OnThisPage(
    active_id: &'static str,
    base_id: String,
    on_jump: EventHandler<&'static str>,
) -> Element {
    let mut is_open = use_signal(|| false);
    let mut is_latched = use_signal(|| false);
    let first_active_id = use_hook(|| active_id);
    let open = is_open();
    let is_first_change = active_id != first_active_id;
    let has_active_changed = is_latched() || is_first_change;
    // The flag stays up once the first section was left, as React's state does.
    let latch = use_reactive((&is_first_change,), move |(is_first_change,)| {
        let was_latched = *is_latched.peek();
        if is_first_change && !was_latched {
            is_latched.set(true);
        }
    });
    use_effect(latch);
    let jump_and_close = move |section_id: &'static str| {
        is_open.set(false);
        on_jump.call(section_id);
    };
    let entrance = title_entrance_of(has_active_changed);
    let title_class = cn(&[TITLE, entrance]);
    let active_title = section_title_of(active_id);
    let turn = turn_of(open);
    let chevron_class = cn(&[CHEVRON, turn]);
    let trigger_class = cn(&[TRIGGER, FOCUS_RING]);
    rsx! {
        Collapsible {
            open,
            on_open_change: move |value: bool| is_open.set(value),
            class: "bg-background hairline-b border-border sticky top-0 z-10 -mx-4 px-4 @3xl:hidden",
            CollapsibleTrigger { class: trigger_class,
                span { class: "text-muted-foreground shrink-0 text-xs", "On this page" }
                // Drawn again for each section, as React's `key`, so the entrance plays on each change.
                for id in [active_id] {
                    span { key: "{id}", class: title_class.clone(), "{active_title}" }
                }
                ChevronDownIcon { class: chevron_class }
            }
            CollapsibleContent { class: "bg-background hairline-b border-border absolute inset-x-0 top-full px-4",
                ol { class: "flex flex-col pb-3",
                    for section in SECTIONS.iter() {
                        li { key: "{section.id}",
                            ContentsLink {
                                section_id: section.id,
                                title: section.title,
                                href: href_of(&base_id, section.id),
                                is_active: section.id == active_id,
                                is_pressed: false,
                                on_jump: jump_and_close,
                            }
                        }
                    }
                }
            }
        }
    }
}
