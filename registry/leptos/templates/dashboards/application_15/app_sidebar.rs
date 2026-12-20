use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::icons::IconProps;
use ndekoui_leptos::motion::{TravelGroup, use_travel, use_travel_group};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::company_mark::CompanyMark;

use super::data::{BRAND, NAV, NavItem, SALES_LEAD, SectionId};

const NAV_ROW: &str = "relative flex h-7 w-full min-w-0 cursor-pointer items-center gap-2 rounded-md px-2 text-start text-[13px] font-medium outline-none transition-colors duration-150 hover:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25 [&_svg]:pointer-events-none [&_svg]:relative [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4 [&_svg:not([class*='text-'])]:text-muted-foreground";

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("location");
    }
    None
}

/// The one highlight of the active row. It travels from the old row to the new one.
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

fn nav_row(
    item: &'static NavItem,
    active_id: Signal<SectionId>,
    group: TravelGroup,
    on_navigate: Callback<SectionId>,
) -> impl IntoView {
    let is_active = move || active_id.get() == item.id;
    let indicator = move || is_active().then(|| view! { <ActiveIndicator group=group /> });
    let glyph = (item.icon)(IconProps::builder().build());
    let navigate = move |_: MouseEvent| on_navigate.run(item.id);
    view! {
        <li>
            <button
                type="button"
                aria-current=move || current_of(is_active())
                on:click=navigate
                class=NAV_ROW
            >
                {indicator}
                {glyph}
                <span class="relative min-w-0 flex-1 truncate">{item.label}</span>
            </button>
        </li>
    }
}

/// The brand, the sections of the overview with a highlight that travels to the active one, and
/// the person signed in.
#[component]
pub fn AppSidebar(
    #[prop(into)] active_id: Signal<SectionId>,
    on_navigate: Callback<SectionId>,
) -> impl IntoView {
    let group = use_travel_group();
    let rows = move || {
        NAV.iter()
            .map(|item| nav_row(item, active_id, group, on_navigate))
            .collect_view()
    };
    view! {
        <div class="flex min-h-0 w-full flex-col gap-3">
            <div class="flex h-9 items-center gap-2 px-1.5">
                <CompanyMark seed=BRAND.name class="size-6 rounded-md" />
                <span class="text-[13px] font-semibold">{BRAND.name}</span>
            </div>
            <nav aria-label="Sections of the overview" class="flex-1">
                <ul class="flex flex-col gap-px">{rows}</ul>
            </nav>
            <div class="flex items-center gap-2 px-1.5 py-1">
                <Avatar class="size-7" seed=SALES_LEAD.name />
                <div class="flex min-w-0 flex-col leading-tight">
                    <span class="truncate text-[13px] font-medium">{SALES_LEAD.name}</span>
                    <span class="text-muted-foreground truncate text-xs">{SALES_LEAD.role}</span>
                </div>
            </div>
        </div>
    }
}
