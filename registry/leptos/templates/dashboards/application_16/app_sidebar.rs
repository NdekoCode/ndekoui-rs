use leptos::prelude::*;
use ndekoui_leptos::icons::IconProps;
use ndekoui_leptos::motion::{TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::settle::{Settle, SettleItem};

use super::data::{BRAND, MARKETING_LEAD, NAV_GROUPS, NavGroup, NavItem, SectionId};

const NAV_ROW: &str = "relative flex h-7 w-full min-w-0 cursor-pointer items-center gap-2 rounded-md px-2 text-start text-[13px] font-medium outline-none transition-colors duration-150 hover:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25 [&_svg]:pointer-events-none [&_svg]:relative [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4 [&_svg:not([class*='text-'])]:text-muted-foreground";

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("location");
    }
    None
}

/// The one highlight of the active section. It travels from the old row to the new one.
#[component]
fn ActiveIndicator(group: TravelGroup) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let indicator = use_travel(group, transition);
    view! {
        <span
            aria-hidden="true"
            node_ref=indicator.node()
            class="bg-foreground/[0.07] absolute inset-0 rounded-md"
        ></span>
    }
}

/// One section of the sidebar, highlighted while it is the one on screen.
#[component]
fn NavRow(
    item: &'static NavItem,
    active_id: Signal<SectionId>,
    indicator: TravelGroup,
    on_navigate: Callback<SectionId>,
) -> impl IntoView {
    let is_active = move || active_id.get() == item.id;
    let highlight = move || {
        let is_shown = is_active();
        is_shown.then(|| view! { <ActiveIndicator group=indicator /> })
    };
    let glyph = (item.icon)(IconProps::builder().build());
    let navigate = move |_| on_navigate.run(item.id);
    view! {
        <li>
            <button
                type="button"
                aria-current=move || current_of(is_active())
                on:click=navigate
                class=NAV_ROW
            >
                {highlight}
                {glyph}
                <span class="relative min-w-0 flex-1 truncate">{item.label}</span>
            </button>
        </li>
    }
}

fn group_view(
    group: &'static NavGroup,
    active_id: Signal<SectionId>,
    indicator: TravelGroup,
    on_navigate: Callback<SectionId>,
) -> impl IntoView {
    let rows = move || {
        let items = group.items.iter();
        let views = items.map(|item| {
            view! {
                <NavRow
                    item=item
                    active_id=active_id
                    indicator=indicator
                    on_navigate=on_navigate
                />
            }
        });
        views.collect_view()
    };
    view! {
        <SettleItem class="flex flex-col gap-0.5">
            <p class="text-muted-foreground flex h-6 items-center px-2 text-xs font-medium">
                {group.label}
            </p>
            <nav aria-label=group.label>
                <ul class="flex flex-col gap-px">{rows}</ul>
            </nav>
        </SettleItem>
    }
}

/// The sections of the dashboard under the brand, and the person who reads it at the foot.
#[component]
pub fn AppSidebar(
    #[prop(into)] active_id: Signal<SectionId>,
    #[prop(into)] is_shown: Signal<bool>,
    on_navigate: Callback<SectionId>,
) -> impl IntoView {
    let indicator = use_travel_group();
    let groups = move || {
        let groups = NAV_GROUPS.iter();
        let views = groups.map(|group| group_view(group, active_id, indicator, on_navigate));
        views.collect_view()
    };
    view! {
        <Settle is_shown=is_shown class="flex min-h-0 w-full flex-col gap-4">
            <SettleItem class="flex h-9 items-center gap-2 px-1.5">
                <CompanyMark seed=BRAND.name class="size-6 rounded-md" />
                <span class="text-[13px] font-semibold">{BRAND.name}</span>
            </SettleItem>
            {groups}
            <SettleItem class="mt-auto flex items-center gap-2 px-1.5 py-1">
                <Avatar class="size-7" seed=MARKETING_LEAD.name />
                <div class="flex min-w-0 flex-col leading-tight">
                    <span class="truncate text-[13px] font-medium">{MARKETING_LEAD.name}</span>
                    <span class="text-muted-foreground truncate text-xs">
                        {MARKETING_LEAD.role}
                    </span>
                </div>
            </SettleItem>
        </Settle>
    }
}
