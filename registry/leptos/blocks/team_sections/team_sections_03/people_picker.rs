use leptos::prelude::*;
use ndekoui_leptos::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsTab as TabsTabPrimitive,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;

use super::data::{MEMBERS, Member};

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

fn tab_of(
    member: &'static Member,
    tab_id_base: StoredValue<String>,
    panel_id: StoredValue<String>,
    pressed_id: Signal<Option<&'static str>>,
) -> impl IntoView {
    let member_id = member.id;
    let id = tab_id_base.with_value(|base| tab_id_of(base, member_id));
    let name = member.name;
    let role = member.role;
    let aria_label = format!("{name}, {role}");
    let class = Signal::derive(move || {
        let is_pressed = pressed_id.get() == Some(member_id);
        cn(&[TAB, pressed_quiet_of(is_pressed)])
    });
    view! {
        <TabsTabPrimitive
            value=member_id
            id=id
            attr:aria-controls=panel_id.get_value()
            attr:aria-label=aria_label
            class=class
        >
            <Avatar seed=member.name class="size-10" />
            <span class="hidden min-w-0 flex-col @3xl:flex">
                <span class="text-muted-foreground group-data-active/person:text-foreground truncate text-[13px] font-medium transition-colors duration-150">
                    {member.name}
                </span>
                <span class="text-muted-foreground hidden truncate text-xs @5xl:block">
                    {member.role}
                </span>
            </span>
        </TabsTabPrimitive>
    }
}

/// The row of people to pick from, with a raised spotlight that travels to
/// the one shown.
#[component]
pub fn PeoplePicker(
    active_id: Signal<&'static str>,
    pressed_id: Signal<Option<&'static str>>,
    tab_id_base: String,
    panel_id: String,
    on_pick: Callback<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let tab_id_base = StoredValue::new(tab_id_base);
    let panel_id = StoredValue::new(panel_id);
    let value = Signal::derive(move || active_id.get().to_string());
    let pick_tab = move |value: String| {
        if !is_member_id(&value) {
            return;
        }
        on_pick.run(value);
    };
    let indicator_class = Signal::derive(move || {
        let travel = travel_of(should_reduce_motion.get());
        cn(&["-z-10", SPOTLIGHT, travel])
    });
    let tabs = move || {
        let tabs = MEMBERS
            .iter()
            .map(|member| tab_of(member, tab_id_base, panel_id, pressed_id));
        tabs.collect_view()
    };
    view! {
        <TabsPrimitive value=value on_value_change=pick_tab>
            <TabsListPrimitive
                activate_on_focus=true
                attr:aria-label="Pick a person"
                class="relative isolate flex flex-wrap gap-1"
            >
                {tabs}
                <TabsIndicatorPrimitive class=indicator_class />
            </TabsListPrimitive>
        </TabsPrimitive>
    }
}
