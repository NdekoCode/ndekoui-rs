use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{TravelGroup, use_travel_group};

use super::account_menu::AccountMenu;
use super::data::{NavGroup, NavItem, PageId, Person, Workspace};
use super::sidebar_parts::NavRow;
use super::workspace_switcher::WorkspaceSwitcher;

/// How many things wait on the pages that count them.
#[derive(Clone, Copy, PartialEq)]
pub struct PageCounts {
    pub approvals: usize,
}

fn count_of(counts: PageCounts, page_id: PageId) -> usize {
    if page_id == PageId::Approvals {
        return counts.approvals;
    }
    0
}

fn group_label_of(group: &'static NavGroup) -> Option<impl IntoView + use<>> {
    let label = group.label?;
    let label_view = view! {
        <p class="text-muted-foreground flex h-6 items-center px-2 text-xs font-medium">{label}</p>
    };
    Some(label_view)
}

fn nav_row_of(
    item: &'static NavItem,
    active_page_id: Signal<PageId>,
    counts: Signal<PageCounts>,
    indicator: TravelGroup,
    on_navigate: Callback<PageId>,
) -> impl IntoView + use<> {
    let item_id = item.id;
    let is_active = Signal::derive(move || active_page_id.get() == item_id);
    let count = Signal::derive(move || count_of(counts.get(), item_id));
    view! {
        <NavRow
            item=item
            is_active=is_active
            indicator=indicator
            count=count
            on_select=on_navigate
        />
    }
}

/// The sidebar: the workspace, the pages by group with the count of
/// requests that wait, and the account.
#[component]
pub fn AppSidebar(
    workspaces: &'static [Workspace],
    #[prop(into)] workspace: Signal<&'static Workspace>,
    groups: &'static [NavGroup],
    #[prop(into)] active_page_id: Signal<PageId>,
    #[prop(into)] counts: Signal<PageCounts>,
    person: &'static Person,
    class: &'static str,
    on_workspace_change: Callback<&'static str>,
    on_navigate: Callback<PageId>,
) -> impl IntoView {
    let indicator = use_travel_group();
    let classes = cn(&["flex min-h-0 flex-col gap-3", class]);
    let group_of = move |group: &'static NavGroup| {
        let items = group.items.iter();
        let row_of = move |item| nav_row_of(item, active_page_id, counts, indicator, on_navigate);
        let rows = items.map(row_of);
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
        <div class=classes>
            <WorkspaceSwitcher
                workspaces=workspaces
                current=workspace
                on_select=on_workspace_change
            />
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
