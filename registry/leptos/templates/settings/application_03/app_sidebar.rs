use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowLeftIcon;
use ndekoui_leptos::motion::{TravelGroup, use_travel_group};

use super::account_menu::AccountMenu;
use super::data::{NavGroup, NavItem, PageId, Person, Workspace};
use super::search_palette::SearchTrigger;
use super::sidebar_parts::{NAV_ROW, NavRow};
use super::workspace_switcher::WorkspaceSwitcher;

fn group_label_of(group: &'static NavGroup) -> Option<impl IntoView + use<>> {
    let label = group.label?;
    let view = view! {
        <p class="text-muted-foreground flex h-6 items-center px-2 text-xs font-medium">{label}</p>
    };
    Some(view)
}

fn nav_row_of(
    item: &'static NavItem,
    active_page_id: Signal<PageId>,
    indicator: TravelGroup,
    on_navigate: Callback<PageId>,
) -> impl IntoView + use<> {
    let item_id = item.id;
    let is_active = Signal::derive(move || active_page_id.get() == item_id);
    view! { <NavRow item=item is_active=is_active indicator=indicator on_select=on_navigate /> }
}

/// The settings rail. Back to app is a plain link, so the template can point it at the app it
/// lives in.
#[component]
pub fn AppSidebar(
    #[prop(into)] workspace: Signal<Workspace>,
    groups: &'static [NavGroup],
    #[prop(into)] active_page_id: Signal<PageId>,
    person: &'static Person,
    #[prop(into)] name: Signal<String>,
    #[prop(into)] role: Signal<String>,
    #[prop(into)] photo: Signal<String>,
    on_navigate: Callback<PageId>,
    on_open_search: Callback<()>,
) -> impl IntoView {
    let indicator = use_travel_group();
    let open_workspace_settings = Callback::new(move |()| on_navigate.run(PageId::Workspace));
    let group_of = move |group: &'static NavGroup| {
        let rows = group
            .items
            .iter()
            .map(|item| nav_row_of(item, active_page_id, indicator, on_navigate));
        let rows = rows.collect_view();
        let label = group_label_of(group);
        view! {
            <div class="flex flex-col gap-0.5">
                {label}
                <ul class="flex flex-col gap-px">{rows}</ul>
            </div>
        }
    };
    let nav_groups = groups.iter().map(group_of);
    let nav_groups = nav_groups.collect_view();
    view! {
        <div class="flex h-full min-h-0 flex-col gap-3">
            <div class="flex flex-col gap-2">
                <WorkspaceSwitcher current=workspace on_open_settings=open_workspace_settings />
                <div class="flex items-center">
                    <SearchTrigger on_open=on_open_search />
                </div>
            </div>
            <nav
                aria-label="Settings"
                class="-mx-2 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-2"
            >
                <a href="#" class=NAV_ROW>
                    <ArrowLeftIcon />
                    <span class="relative min-w-0 flex-1 truncate">"Back to app"</span>
                </a>
                {nav_groups}
            </nav>
            <AccountMenu
                person=person
                name=name
                role=role
                photo=photo
                on_open_settings=on_navigate
            />
        </div>
    }
}
