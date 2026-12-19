use dioxus::prelude::*;
use ndekoui_dioxus::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsTab as TabsTabPrimitive,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;

use super::data::MEMBERS;

const SPOTLIGHT: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.07] pointer-events-none absolute top-0 left-0 h-(--active-tab-height) w-(--active-tab-width) translate-x-(--active-tab-left) translate-y-(--active-tab-top) rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.06),0_4px_12px_-4px_rgb(0_0_0/0.08)]";

const TAB: &str = "group/person hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex min-w-0 cursor-pointer items-center gap-3 rounded-xl p-2 text-start transition-[background-color,scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px] data-active:hover:bg-transparent @3xl:pe-4";

pub fn tab_id_of(base: &str, member_id: &str) -> String {
    format!("{base}-tab-{member_id}")
}

fn travel_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "transition-none";
    }
    "transition-[translate,width,height] duration-300 ease-(--ease-out-strong)"
}

fn is_member_id(value: &str) -> bool {
    MEMBERS.iter().any(|member| member.id == value)
}

fn tab_label_of(name: &str, role: &str) -> String {
    format!("{name}, {role}")
}

fn tab_class_of(pressed_id: Option<&'static str>, member_id: &'static str) -> String {
    let is_pressed = pressed_id == Some(member_id);
    cn(&[TAB, pressed_quiet_of(is_pressed)])
}

/// The row of people to pick from, with a raised spotlight that travels to
/// the one shown.
#[component]
pub fn PeoplePicker(
    active_id: &'static str,
    pressed_id: Option<&'static str>,
    tab_id_base: String,
    panel_id: String,
    on_pick: EventHandler<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let pick_tab = move |value: String| {
        if !is_member_id(&value) {
            return;
        }
        on_pick.call(value);
    };
    let travel = travel_of(should_reduce_motion());
    let indicator_class = cn(&["-z-10", SPOTLIGHT, travel]);
    rsx! {
        TabsPrimitive { value: "{active_id}", on_value_change: pick_tab,
            TabsListPrimitive {
                activate_on_focus: true,
                aria_label: "Pick a person",
                class: "relative isolate flex flex-wrap gap-1",
                for member in MEMBERS.iter() {
                    TabsTabPrimitive {
                        key: "{member.id}",
                        value: member.id,
                        id: tab_id_of(&tab_id_base, member.id),
                        aria_controls: "{panel_id}",
                        aria_label: tab_label_of(member.name, member.role),
                        class: tab_class_of(pressed_id, member.id),
                        Avatar { seed: member.name, class: "size-10" }
                        span { class: "hidden min-w-0 flex-col @3xl:flex",
                            span { class: "text-muted-foreground group-data-active/person:text-foreground truncate text-[13px] font-medium transition-colors duration-150",
                                "{member.name}"
                            }
                            span { class: "text-muted-foreground hidden truncate text-xs @5xl:block",
                                "{member.role}"
                            }
                        }
                    }
                }
                TabsIndicatorPrimitive { class: indicator_class }
            }
        }
    }
}
