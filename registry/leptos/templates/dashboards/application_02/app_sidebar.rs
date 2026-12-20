use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::icons::LayoutIcon;
use ndekoui_leptos::motion::{TravelGroup, use_travel_group};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::account_menu::AccountMenu;
use super::data::{NavGroup, NavItem, PageId, Person, Workspace};
use super::search_palette::SearchTrigger;
use super::sidebar_parts::{EntityTile, NavRow};
use super::workspace_switcher::WorkspaceSwitcher;

fn group_label_of(group: &'static NavGroup) -> Option<AnyView> {
    if let Some(team) = group.team {
        let label = view! {
            <p class="text-muted-foreground flex h-6 items-center gap-2 px-2 text-xs font-medium">
                <EntityTile entity=team />
                {team.name}
            </p>
        };
        return Some(label.into_any());
    }
    let text = group.label?;
    let label = view! {
        <p class="text-muted-foreground flex h-6 items-center px-2 text-xs font-medium">{text}</p>
    };
    Some(label.into_any())
}

fn nav_row_of(
    item: &'static NavItem,
    active_page_id: Signal<PageId>,
    indicator: TravelGroup,
    on_navigate: Callback<PageId>,
) -> impl IntoView + use<> {
    let item_id = item.id;
    let is_active = Signal::derive(move || active_page_id.get() == item_id);
    view! {
        <NavRow
            item=item
            is_active=is_active
            indicator=indicator
            count=0usize
            on_select=on_navigate
        />
    }
}

/// The sidebar: the workspace, search, the reports by group, and the account. It hides only
/// where it can be shown again.
#[component]
pub fn AppSidebar(
    workspaces: &'static [Workspace],
    workspace: &'static Workspace,
    on_workspace_change: Callback<&'static str>,
    groups: &'static [NavGroup],
    #[prop(into)] active_page_id: Signal<PageId>,
    person: &'static Person,
    on_navigate: Callback<PageId>,
    on_open_search: Callback<()>,
    #[prop(optional)] on_hide: Option<Callback<()>>,
) -> impl IntoView {
    let indicator = use_travel_group();
    let hide_button = on_hide.map(|on_hide| {
        let hide_sidebar = move |_: MouseEvent| on_hide.run(());
        view! {
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Hide sidebar"
                on_click=hide_sidebar
                class="text-muted-foreground"
            >
                <LayoutIcon />
            </Button>
        }
    });
    let group_of = move |group: &'static NavGroup| {
        let items = group.items.iter();
        let rows = items.map(|item| nav_row_of(item, active_page_id, indicator, on_navigate));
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
                <div class="flex items-center gap-1">
                    <WorkspaceSwitcher
                        workspaces=workspaces
                        current=workspace
                        on_select=on_workspace_change
                    />
                    {hide_button}
                </div>
                <div class="flex items-center">
                    <SearchTrigger on_open=on_open_search />
                </div>
            </div>
            <nav
                aria-label="Main"
                class="-mx-2 flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-2"
            >
                {nav_groups}
            </nav>
            <AccountMenu person=person />
        </div>
    }
}
